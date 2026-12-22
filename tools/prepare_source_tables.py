"""Extract the data tables the game compiles in from the original scripts.

The original scripts in SFH3_datas stay on the developer's machine and are not
in git. This keeps only the table rows (perks, guns, achievements, heroes,
names, missions) as crates/sfh_app/src/source_tables/*.txt.

    python tools/prepare_source_tables.py          # write the tables
    python tools/prepare_source_tables.py --check  # compare them, write nothing
"""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = ROOT / "SFH3_datas" / "scripts"
TABLES = ROOT / "crates" / "sfh_app" / "src" / "source_tables"
CASES = ('case "', "break;")
# The statements each table keeps, by the text they start with.
STATEMENTS = {
    "MatchSettings": ("heroNames.push(", "evilNames.push("),
    "Stats_Achievements": ("achOrder.push(", "ob.", *CASES),
    "Stats_Classes": ("unitInfo.", "randEquips = ", *CASES),
    "Stats_Guns": ("addItem(",),
    "Stats_Missions": ("addItem(", "maps = [];", "maps.push(", "rewards.push("),
    "Stats_Perks": ("addItem(",),
}


def extract(text: str, starts: tuple[str, ...]) -> str:
    kept = []
    inside = False
    for line in text.splitlines():
        if inside or line.lstrip().startswith(starts):
            kept.append(line.rstrip())
            # A statement may span lines; case labels end with a colon.
            inside = not line.rstrip().endswith((";", ":"))
    return "\n".join(kept) + "\n"


def main() -> int:
    check = sys.argv[1:] == ["--check"]
    stale = []
    for name, starts in STATEMENTS.items():
        table = extract((SCRIPTS / f"{name}.as").read_text("utf-8"), starts)
        path = TABLES / f"{name}.txt"
        if not check:
            path.parent.mkdir(exist_ok=True)
            path.write_text(table, "utf-8", newline="\n")
        elif not path.exists() or path.read_text("utf-8") != table:
            stale.append(path.name)
    if stale:
        print("Out of date:", ", ".join(stale))
    return bool(stale)


if __name__ == "__main__":
    raise SystemExit(main())
