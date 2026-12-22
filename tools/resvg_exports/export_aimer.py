"""Export Aimer (symbol3722) children: circle and line art, with placements."""
import sys, types, json
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_ui as u
from asset_layout import asset_path

children = p.frames(3722)[0][0]
info = []
for child in children:
    name = child.get("name")
    sid = child.get("id") or child.get("symbol") or child.get("character")
    info.append({k: v for k, v in child.items() if k in ("name", "id", "symbol", "character", "matrix", "depth")})
print(json.dumps(info, indent=1)[:3000])
done = set()
for child in children:
    name = child.get("name")
    sid = child.get("id") or child.get("symbol") or child.get("character")
    if name not in ("circle", "line1") or sid in done:
        continue
    done.add(sid)
    scene = u.UIScene("aimer")
    content = scene.render(sid, 1)
    group = p.element('g', transform='translate(64 64)')
    group.append(content)
    svg = p.element('svg', width=512, height=512, viewBox='0 0 128 128')
    svg.append(group)
    target = asset_path(f"ui_aimer_{name}.png")
    p.raster(p.ET.tostring(svg), target)
    print(name, sid, target)
