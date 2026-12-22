"""Add the Hud "START" art (prepare_hud_feedback.start_art) to hud_feedback.json via resvg."""
import json, sys, types
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_hud_feedback as h
from asset_layout import asset_path
path = asset_path("hud_feedback.json")
data = json.loads(path.read_text(encoding="utf8"))
data["start"] = h.start_art()
p.dump(path, data)
print(len(data["start"]["frames"]), "start frames")
