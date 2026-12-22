"""Mission briefing card art (box_mission symbol2675) through resvg.

Renders prepare_ui.mission_card_art(): ItemContainer reward frames (symbol2345,
including class2 "New Class" / class3 "Unique Hero" per class with their source
glow) and the mc_mode icons with their source drop shadow. Registers the
pieces in ui.json exactly as prepare_ui.main() does, then refreshes the index.
"""
import sys, types, json
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_ui as u
from asset_layout import write_index

pieces = u.mission_card_art()
path = root / "assets/derived/scripts/ui.json"
data = json.loads(path.read_text(encoding="utf8"))
ids = {piece["id"] for piece in pieces}
screens = [s for s in data["screens"] if s["id"] not in ids]
# prepare_ui.main() appends these right after class_large_art().
at = max(i for i, s in enumerate(screens) if s["id"].startswith("class_large_")) + 1
screens[at:at] = p.normalize_references(pieces)
data["screens"] = screens
path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
write_index()
print(len(pieces), "mission card pieces")
