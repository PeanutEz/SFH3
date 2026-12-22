"""Arena scenery that Flash keeps live on top of (or below) the baked map image.

Arena.Init copies only imageMC into a static BitmapData. The other display-list
children of symbol3454 stay MovieClips: electricity, swinging lamps, waterfalls,
fire, water surfaces and foreground silhouettes. Each one is exported with its
layer, its placement and every distinct timeline frame.

Layers follow the source depths: `back` is below Arena.imgCont (the map image),
`behind` is between the map image and Arena.midCont (units), `front` is above it.
"""
from __future__ import annotations
from asset_layout import asset_path, asset_ref

import argparse
import json
import math
from pathlib import Path
import re
import tempfile

import prepare_assets as p

# Nodes and containers handled elsewhere, and the invisible corpse-physics boxes.
CONTAINER = 2038
NODES = {3020, 3025, 3028, 3041, 3057, 3066}
MAX_SHEET = 4096
# Volcano's 68 lava frames would need 184 MB of texture; every second one is kept.
HALF_RATE = {3423}


def embedded_symbol(class_name):
    text = (p.SOURCE / f"scripts/{class_name}.as").read_text(encoding="utf8")
    return int(re.search(r'symbol="symbol(\d+)"', text)[1])


SKIPPED = NODES | {CONTAINER} | {embedded_symbol(name) for name in ("NodePhysBox", "NodePhysBox_")}


def random_start_symbols():
    """Clips whose frame 1 script jumps to a random frame, then loop from frame 2."""
    found = set()
    for path in (p.SOURCE / "scripts").glob("MBFZ3*__fla/*.as"):
        text = path.read_text(encoding="utf8")
        if "gotoAndPlay(int(Math.random() * totalFrames) + 1)" in text:
            assert "gotoAndPlay(2)" in text, path
            found.add(int(re.search(r'symbol="symbol(\d+)"', text)[1]))
    return found


def is_clip(sid):
    return p.LIB.definitions[sid][0] == 39 and len(p.frames(sid)[0]) > 1


def srgb_to_linear(value):
    return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4


LINEAR = [srgb_to_linear(i / 255) for i in range(256)]


def linear_to_srgb(value):
    value = max(0.0, min(1.0, value))
    return value * 12.92 if value <= 0.0031308 else 1.055 * value ** (1 / 2.4) - 0.055


def for_linear_blending(image, background):
    """Re-encode translucent pixels so linear blending shows the Flash result.

    Flash mixes sRGB values; Bevy mixes linear light, which makes soft glows far
    too bright. `background` is what the art covers, so the mix is exact there.
    """
    if image.getextrema()[3][0] == 255:
        return image
    out = []
    cache = {}
    for (r, g, b, a), under in zip(image.get_flattened_data(), background.get_flattened_data()):
        if a in (0, 255):
            out.append((r, g, b, a))
            continue
        key = (r >> 1, g >> 1, b >> 1, a, under[0] >> 2, under[1] >> 2, under[2] >> 2)
        pixel = cache.get(key)
        if pixel is None:
            alpha = a / 255
            want, below, top = [], [], []
            for c, u in zip((r, g, b), under):
                want.append(srgb_to_linear((c * alpha + u * (1 - alpha)) / 255))
                below.append(LINEAR[u])
                top.append(LINEAR[c])
            # The channel with the widest gap decides alpha; the rest follow by colour.
            gap = max(range(3), key=lambda i: abs(top[i] - below[i]))
            span = top[gap] - below[gap]
            mixed = (want[gap] - below[gap]) / span if abs(span) > 1e-4 else alpha
            mixed = max(1 / 255, min(1.0, mixed))
            colour = [round(255 * linear_to_srgb((w - u * (1 - mixed)) / mixed)) for w, u in zip(want, below)]
            pixel = cache[key] = (*colour, max(1, round(mixed * 255)))
        out.append(pixel)
    result = p.Image.new("RGBA", image.size)
    result.putdata(out)
    return result


def draw(children, frame, box, density, folder):
    """Rasterise placements cropped to the stage box (left, top, width, height)."""
    left, top, width, height = box
    root = p.element("svg", width=width * density, height=height * density, viewBox=f"{left} {top} {width} {height}")
    scene = p.Scene(svg_filters=True)
    for child in children:
        group = p.element("g", transform="matrix(" + " ".join(map(str, child["matrix"])) + ")")
        group.append(scene.filter_wrapper(child, scene.render(child["symbol"], frame)))
        root.append(group)
    path = Path(folder) / "decor.png"
    p.raster(p.ET.tostring(root), path, resvg=True)
    with p.Image.open(path) as image:
        return image.convert("RGBA")


def crop_box(bounds, size):
    left, top = max(0, math.floor(bounds[0]) - 1), max(0, math.floor(bounds[2]) - 1)
    right, bottom = min(size[0], math.ceil(bounds[1]) + 1), min(size[1], math.ceil(bounds[3]) + 1)
    return (left, top, right - left, bottom - top) if right > left and bottom > top else None


def under(plate, boxes, density):
    """Mean map picture below every placement that shares one sheet."""
    result = None
    for index, (left, top, width, height) in enumerate(boxes):
        part = plate.crop((left, top, left + width, top + height))
        result = part if result is None else p.Image.blend(result, part.resize(result.size), 1 / (index + 1))
    return result.resize((result.width * density, result.height * density))


def tight(cells):
    """Union of the visible pixels of all cells."""
    boxes = [cell.getbbox() for cell in cells if cell.getbbox()]
    return (min(b[0] for b in boxes), min(b[1] for b in boxes), max(b[2] for b in boxes), max(b[3] for b in boxes)) if boxes else None


def clip_record(name, children, plate, folder, random_start):
    """One sheet for placements that differ only by translation."""
    first = children[0]
    sid = first["symbol"]
    timeline = p.frames(sid)[0]
    seen, sequence = {}, []
    for index in range(len(timeline)):
        frame = timeline[index - index % 2 if sid in HALF_RATE else index]
        sequence.append(seen.setdefault(json.dumps(frame, sort_keys=True, default=str), len(seen)))
    unique = [sequence.index(cell) + 1 for cell in range(len(seen))]
    bounds = p.transformed_bounds(p.timeline_bounds(sid), first["matrix"])
    whole = (math.floor(bounds[0]) - 1, math.floor(bounds[2]) - 1)
    size = (math.ceil(bounds[1]) + 1 - whole[0], math.ceil(bounds[3]) + 1 - whole[1])
    if len(children) == 1:
        box = crop_box(bounds, plate.size)
        whole, size = box[:2], box[2:]
    density = 2 if size[0] * size[1] * len(unique) * 4 <= 8_000_000 and size[0] * 2 <= MAX_SHEET else 1
    cells = [draw([first], frame, (*whole, *size), density, folder) for frame in unique]
    # Masked clips report much larger bounds than what they show.
    left, top, right, bottom = tight(cells)
    left, top = left // density, top // density
    right, bottom = math.ceil(right / density), math.ceil(bottom / density)
    cells = [cell.crop((left * density, top * density, right * density, bottom * density)) for cell in cells]
    origin, size = (whole[0] + left, whole[1] + top), (right - left, bottom - top)
    places = [[round(origin[i] + child["matrix"][4 + i] - first["matrix"][4 + i], 2) for i in (0, 1)] for child in children]
    background = under(plate, [(round(x), round(y), *size) for x, y in places], density)
    cells = [for_linear_blending(cell, background) for cell in cells]
    cw, ch = size[0] * density, size[1] * density
    columns = max(1, min(len(cells), MAX_SHEET // cw))
    rows = math.ceil(len(cells) / columns)
    assert rows * ch <= 2 * MAX_SHEET, (name, columns, rows, cw, ch)
    sheet = p.Image.new("RGBA", (columns * cw, rows * ch))
    for index, cell in enumerate(cells):
        sheet.paste(cell, (index % columns * cw, index // columns * ch))
    sheet.save(asset_path(name + ".png"))
    print("  ", name, "x", len(places), "cells", len(cells), sheet.size, flush=True)
    return {"image": asset_ref(name + ".png"), "width": size[0], "height": size[1], "density": density,
            "columns": columns, "rows": rows, "sequence": sequence, "fps": 30,
            "loop_from": 1 if sid in random_start else 0, "random_start": sid in random_start,
            "places": places, "source_symbol": sid}


def static_record(name, children, plate, folder):
    boxes = [p.transformed_bounds(p.bounds(c["symbol"]), c["matrix"]) for c in children]
    box = crop_box((min(b[0] for b in boxes), max(b[1] for b in boxes), min(b[2] for b in boxes), max(b[3] for b in boxes)), plate.size)
    if box is None:
        return None
    image = draw(children, 1, box, 1, folder)
    visible = image.getbbox()
    if visible is None:
        return None
    image = image.crop(visible)
    origin = (box[0] + visible[0], box[1] + visible[1])
    image = for_linear_blending(image, under(plate, [(*origin, *image.size)], 1))
    image.save(asset_path(name + ".png"))
    print("  ", name, "static", len(children), image.size, flush=True)
    return {"image": asset_ref(name + ".png"), "width": image.width, "height": image.height, "density": 1,
            "columns": 1, "rows": 1, "sequence": [0], "fps": 30, "loop_from": 0, "random_start": False,
            "places": [list(origin)], "source_symbol": children[0]["symbol"]}


def backdrop(manifest):
    """Map picture over the mean sky colour, as the reference for translucency."""
    visual = p.Image.open(p.ROOT / "assets" / manifest["visual"]).convert("RGBA")
    colour = (0, 0, 0)
    for layer in manifest["backgrounds"]:
        with p.Image.open(p.ROOT / "assets" / layer["image"]) as image:
            red, green, blue, alpha = image.convert("RGBA").resize((1, 1), p.Image.Resampling.BOX).getpixel((0, 0))
        colour = tuple(round(old + (new - old) * alpha / 255) for old, new in zip(colour, (red, green, blue)))
    plate = p.Image.new("RGBA", visual.size, (*colour, 255))
    plate.alpha_composite(visual)
    return plate.convert("RGB")


def key(child):
    return json.dumps([child["symbol"], child["matrix"][:4], child.get("color_transform")])


def map_decor(map_id, folder, random_start):
    manifest = json.loads(asset_path(f"{map_id}.json").read_text(encoding="utf8"))
    arena = p.frames(3454)[0][p.named_frame(3454, map_id) - 1]
    depth = {c.get("name"): c["depth"] for c in arena if c.get("name") in ("imgCont", "midCont")}
    plate = backdrop(manifest)
    layers = {"back": [], "behind": [], "front": []}
    skipped = []
    for child in sorted(arena, key=lambda c: c["depth"]):
        if child.get("name") in ("wallMC", "imageMC") or child["symbol"] in SKIPPED:
            continue
        if p.LIB.definitions[child["symbol"]][0] == 11:
            skipped.append(child["symbol"])  # Static text left on the authoring stage.
            continue
        layers["back" if child["depth"] < depth["imgCont"] else "behind" if child["depth"] < depth["midCont"] else "front"].append(child)
    records = []
    for layer, children in layers.items():
        groups = []
        for child in children:
            # Equal clips share a sheet (drawn at the first one's depth); neighbouring static shapes become one picture.
            kind = key(child) if is_clip(child["symbol"]) else "static"
            same = next((g for g in groups if g[0] == kind and kind != "static"), None)
            if same:
                same[1].append(child)
            elif groups and groups[-1][0] == kind:
                groups[-1][1].append(child)
            else:
                groups.append((kind, [child]))
        for index, (kind, members) in enumerate(groups, 1):
            name = f"map_decor_{map_id}_{layer}_{index}"
            record = static_record(name, members, plate, folder) if kind == "static" else clip_record(name, members, plate, folder, random_start)
            if record:
                records.append({"layer": layer, **record})
    return {"id": map_id, "decor": records, **({"skipped_text_symbols": skipped} if skipped else {})}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--map", action="append", dest="maps")
    args = parser.parse_args()
    path = asset_path("map_decor.json")
    order = [m["id"] for m in json.loads(asset_path("maps.json").read_text(encoding="utf8"))["maps"]]
    done = {m["id"]: m for m in json.loads(path.read_text(encoding="utf8"))["maps"]} if path.exists() else {}
    random_start = random_start_symbols()
    with tempfile.TemporaryDirectory() as folder:
        for map_id in args.maps or order:
            print("Decor", map_id, flush=True)
            done[map_id] = map_decor(map_id, folder, random_start)
    p.dump(path, {"schema_version": 1, "source": "Arena symbol3454 display list (Arena.as Init)",
                  "maps": [done[m] for m in order if m in done],
                  "fidelity_notes": ["Placements, layers, colour transforms and timeline frames come from the source display list.",
                                     "Translucent pixels are re-encoded for linear blending against the static map below them; moving units behind a front layer are approximate."]})


if __name__ == "__main__":
    main()
