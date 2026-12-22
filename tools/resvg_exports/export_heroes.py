"""Re-render Heroes plates without the newskill arrow; export the arrow."""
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

frame = p.named_frame(2913, "heroes")
for name in ("heroes", "early_heroes"):
    scene = u.UIScene(name)
    u.plate_raster(scene.render(2913, frame), f"ui_{name.lower()}.png")
    print(name)
# NewSkill (symbol2071) on a 32x32 canvas centred on its registration.
content = u.UIScene("newskill").render(2071, 1)
g = p.element('g', transform='translate(16 16)')
g.append(content)
svg = p.element('svg', width=128, height=128, viewBox='0 0 32 32')
svg.append(g)
p.raster(p.ET.tostring(svg), asset_path("ui_newskill.png"))
