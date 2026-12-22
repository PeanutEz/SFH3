"""PostGame.levelup (symbol2102, 30 frames) on the 800x600 stage."""
import sys, types
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_ui as u
from asset_layout import asset_path

placement = next(c for c in p.frames(2106)[0][0] if c.get("name") == "levelup")
m = placement["matrix"]
frames = len(p.frames(2102)[0])
for frame in range(1, frames + 1):
    content = u.UIScene("levelup").render(2102, frame)
    g = p.element('g', transform=f'matrix({m[0]} {m[1]} {m[2]} {m[3]} {m[4]} {m[5]})')
    g.append(content)
    svg = p.element('svg', width=800, height=600, viewBox='0 0 800 600')
    svg.append(g)
    p.raster(p.ET.tostring(svg), asset_path(f"ui_levelup_{frame}.png"))
    asset_path(f"ui_levelup_{frame}.svg").unlink(missing_ok=True)
print(frames)
