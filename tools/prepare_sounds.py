"""Preserve every original S_* sound and its ActionScript reference sites.

This is an inventory of source links, not evidence that every call site has a
Rust runtime equivalent. Generated MP3s are byte-for-byte source copies.
"""
from asset_layout import asset_path, asset_ref, normalize_references
import hashlib
import json
import re
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "SFH3_datas"
OUT = ROOT / "assets/derived"


def catalog(copy_assets=False):
    definitions = sorted((SOURCE / "scripts").glob("S_*.as"))
    links = {}
    for source in sorted((SOURCE / "scripts").rglob("*.as")):
        if source in definitions:
            continue
        for line_number, line in enumerate(source.read_text(encoding="utf8").splitlines(), 1):
            for identifier in set(re.findall(r"\bS_\w+\b", line)):
                links.setdefault(identifier, []).append({
                    "source": source.relative_to(SOURCE).as_posix(),
                    "line": line_number, "code": line.strip(),
                })
    sounds = []
    for definition in definitions:
        text = definition.read_text(encoding="utf8")
        embedded = re.search(r'\[Embed\(source="/([^"]+)"', text)
        if not embedded:
            continue
        source = SOURCE / "scripts" / embedded[1]
        name = "sound_" + definition.stem + ".mp3"
        if copy_assets:
            shutil.copyfile(source, asset_path(name))
        sounds.append({"id": definition.stem, "path": asset_ref(name),
                       "source": source.relative_to(SOURCE).as_posix(),
                       "definition": definition.relative_to(SOURCE).as_posix(),
                       "sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
                       "references": links.get(definition.stem, [])})
    return {"schema_version": 1, "sounds": sounds,
            "source": "S_*.as Embed declarations and identifier references in scripts/**/*.as",
            "fidelity_notes": ["References include direct calls and table entries; not every reference is a runtime playback event.",
                               "Runtime event mapping is explicit in music.rs; unrepresented scripted events remain unused."]}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    data = catalog(copy_assets=True)
    (asset_path('sounds.json')).write_text(json.dumps(normalize_references(data), indent=2), encoding="utf8")
    print("Original sound classes preserved:", len(data["sounds"]))


if __name__ == "__main__":
    main()
