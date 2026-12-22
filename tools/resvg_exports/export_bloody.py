"""Render Hud.bloodyscreen (symbol 3574) frames 1 and 2 with resvg."""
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

for frame in (1, 2):
    scene = u.UIScene("hud_bloodyscreen")
    content = scene.render(3574, frame)
    group = p.element('g', transform='translate(400 300)')
    group.append(content)
    root_svg = p.element('svg', width=1600, height=1200, viewBox='0 0 800 600')
    root_svg.append(group)
    target = asset_path(f"ui_hud_bloodyscreen_{frame}.png")
    p.raster(p.ET.tostring(root_svg), target)
    svg = target.with_suffix(".svg")
    print(target, svg.exists())
