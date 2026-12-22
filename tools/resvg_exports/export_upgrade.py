"""Workshop upgradedisplay (symbol2762) success 2-42 / fail 44-87 frames."""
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

frame = p.named_frame(2913, "workshop")
placement = next(c for c in p.frames(2913)[0][frame - 1] if c.get("name") == "upgradedisplay")
m = placement["matrix"]
print(m, p.frames(2762)[1], len(p.frames(2762)[0]))
for f in list(range(2, 43)) + list(range(44, 88)):
    content = u.UIScene("upgradedisplay").render(2762, f)
    g = p.element('g', transform=f'matrix({m[0]} {m[1]} {m[2]} {m[3]} {m[4]} {m[5]})')
    g.append(content)
    svg = p.element('svg', width=800, height=600, viewBox='0 0 800 600')
    svg.append(g)
    p.raster(p.ET.tostring(svg), asset_path(f"ui_upgrade_{f}.png"))
    asset_path(f"ui_upgrade_{f}.svg").unlink(missing_ok=True)
