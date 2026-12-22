"""Medals page: plate without ach cards, card frames 1/2 and icon frames."""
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

labels = {l["name"]: l["frame"] for l in p.frames(2913)[1]}
scene = u.UIScene("medals")
u.plate_raster(scene.render(2913, labels["medals"]), "ui_medals.png")

card_children = p.frames(2855)[0][0]
print(json.dumps([{k: c.get(k) for k in ("name", "symbol", "matrix", "color_transform")} for c in card_children], indent=0)[:2500])
icon = next(c for c in card_children if c.get("name") == "icon")
# Card canvas covers local x -28..234, y -50..60 at 2x density.
W, H, OX, OY = 262, 110, 28, 50


def write(content, name):
    group = p.element('g', transform=f'translate({OX} {OY})')
    group.append(content)
    svg = p.element('svg', width=W * 2, height=H * 2, viewBox=f'0 0 {W} {H}')
    svg.append(group)
    p.raster(p.ET.tostring(svg), asset_path(name))


for frame in (1, 2):
    write(u.UIScene("medal_card").render(2855, frame), f"ui_medal_card_{frame}.png")

icon_labels = p.frames(2849)[1]
mapping = {}
m = icon["matrix"]
import re
sys.path.insert(0, str(root / ".tools" / "python"))
from PIL import Image


def svg_for(content):
    g = p.element('g', transform=f'matrix({m[0]} {m[1]} {m[2]} {m[3]} {m[4]} {m[5]})')
    g.append(content)
    group = p.element('g', transform=f'translate({OX} {OY})')
    group.append(g)
    svg = p.element('svg', width=W * 2, height=H * 2, viewBox=f'0 0 {W} {H}')
    svg.append(group)
    return p.ET.tostring(svg)


# resvg drops these nested clipPaths; the clip hex equals the white base hex
# (symbol 2824), so render unclipped and mask with that hex's alpha.
mask_path = asset_path("ui_medal_icon_mask.png")
p.raster(svg_for(u.UIScene("medal_icon").render(2824, 1)), mask_path)
mask = Image.open(mask_path).convert("RGBA").getchannel("A")
for label in icon_labels:
    content = u.UIScene("medal_icon").render(2849, label["frame"])
    raw = re.sub(rb' clip-path="url\(#uiclip\d+\)"', b"", svg_for(content))
    name = f"ui_medal_icon_{label['name']}.png"
    target = asset_path(name)
    p.raster(raw, target)
    im = Image.open(target).convert("RGBA")
    alpha = Image.composite(im.getchannel("A"), Image.new("L", im.size, 0), mask)
    im.putalpha(alpha)
    im.save(target)
    mapping[label["name"]] = name
mask_path.unlink()
print(json.dumps(mapping)[:300])
