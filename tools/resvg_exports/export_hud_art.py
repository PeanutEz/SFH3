"""Add prepare_ui.hud_extra_art() (streak arrow, start brush, speech bubble,
bt_select) to ui.json via resvg, replacing any earlier records."""
import sys, types, json
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_ui as u
from asset_layout import normalize_references

pieces = u.hud_extra_art()
path = root / "assets/derived/scripts/ui.json"
data = json.loads(path.read_text(encoding="utf8"))
ids = {piece["id"] for piece in pieces}
screens = [s for s in data["screens"] if s["id"] not in ids]
at = max(i for i, s in enumerate(screens) if s["id"].startswith("hud_flag_")) + 1
screens[at:at] = normalize_references(pieces)
data["screens"] = screens
path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
for piece in pieces:
    print(piece["id"], piece["image"], piece["width"], piece["height"], piece["pivot"])
