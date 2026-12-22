"""Title plate without its looping heroes, plus the hero frame sheets, through resvg.

Re-renders the `title` screen (Logo_Splash symbol232 frame 13; UIScene skips
the hero children) and prepare_ui.title_actor_art(), then registers them in
ui.json exactly as prepare_ui.main() does and refreshes the index.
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

scene = u.UIScene("title")
u.plate_raster(scene.render(232, u.TITLE_FRAME), "ui_title.png")
pieces = u.title_actor_art()
path = root / "assets/derived/scripts/ui.json"
data = json.loads(path.read_text(encoding="utf8"))
ids = {piece["id"] for piece in pieces}
screens = [s for s in data["screens"] if s["id"] not in ids]
title = next(s for s in screens if s["id"] == "title")
title["nodes"] = p.normalize_references(scene.nodes(232, u.TITLE_FRAME))
# prepare_ui.main() appends these right after store_timeline_art().
at = max(i for i, s in enumerate(screens) if s["id"].startswith("store_keeper_")) + 1
screens[at:at] = p.normalize_references(pieces)
data["screens"] = screens
path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
write_index()
for svg in (root / "assets/derived/shapes").glob("ui_title*.svg"):
    svg.unlink()
print(len(pieces), "title actor sheets")
