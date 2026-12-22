"""Render Menu frame `tips` with the project UI converter, rasterized by resvg."""
import sys, types, json
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_ui as u
labels = {l["name"]: l["frame"] for l in p.frames(2913)[1]}
print("labels", sorted(labels))
frame = labels["tips"]
scene = u.UIScene("tips")
content = scene.render(2913, frame)
u.plate_raster(content, "ui_tips.png")
nodes = scene.nodes(2913, frame)
print(json.dumps({"frame": frame, "nodes": [{k: v for k, v in n.items() if k != "children"} for n in nodes]}, indent=1)[:6000])
