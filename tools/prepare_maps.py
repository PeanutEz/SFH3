"""Derive every original map, in Stats_Maps order, without executing ActionScript.

python tools/prepare_maps.py [--map MAP] [--no-backgrounds]
Requires the dependencies and sfh_tools rasterizer used by prepare_assets.py.
The source wall and image display lists remain separate: Arena.Init draws wallMC
with the identity matrix and imageMC with its own placement translation.
"""
from __future__ import annotations
from asset_layout import asset_path, asset_ref

import argparse
import hashlib
import json
import math
import re

import prepare_assets as p


def source_settings():
    text = (p.SOURCE / "scripts/Stats_Maps.as").read_text(encoding="utf8")
    order = json.loads(re.search(r"mapOrder\s*=\s*(\[[^;]+\])", text)[1])
    settings = {}
    for match in re.finditer(r'case "([^"]+)":(.*?)(?:break;|\n\s*})', text, re.S):
        settings[match[1]] = dict(re.findall(r'ob\.(\w+)\s*=\s*"([^"]*)"', match[2]))
    assert set(order) <= settings.keys(), "Source settings parser missed a map"
    return order, settings


def node_metadata(arena):
    groups = {key: [] for key in ("spawns", "waypoints", "actions", "pickups", "ctf_flags", "holdpoints", "physics_props")}
    for child in arena:
        name = child.get("name", "")
        sid = child["symbol"]
        common = {"instance_name": name, "source_symbol": sid, "depth": child["depth"], "x": child["matrix"][4], "y": child["matrix"][5]}
        pieces = name.split("_")
        if sid == 3028:
            groups["spawns"].append({**common, "id": pieces[0], "team": int(pieces[1] or 0)})
        elif sid == 3025:
            groups["waypoints"].append({**common, "id": pieces[0], "connectors": list(pieces[1])})
        elif sid == 3020:
            ab = p.transformed_bounds(p.bounds(sid), child["matrix"])
            groups["actions"].append({**common, "action": pieces[0], "connectors": list(pieces[1]), "width": ab[1] - ab[0], "height": ab[3] - ab[2], "bounds": list(ab)})
        elif sid == 3066:
            groups["pickups"].append({**common, "kind": pieces[0], "respawn_seconds": int(pieces[1])})
        elif sid == 3057:
            flag_id, team = name.split("__")
            groups["ctf_flags"].append({**common, "id": flag_id, "team": int(team)})
        elif sid == 3041:
            groups["holdpoints"].append(common)
        elif sid in PHYSICS_SYMBOLS:
            groups["physics_props"].append({**common, "matrix": child["matrix"], "class": PHYSICS_SYMBOLS[sid], "runtime_supported": False})
    groups["holdpoints"].sort(key=lambda node: node["x"])
    for i, node in enumerate(groups["holdpoints"]):
        node.update(id=chr(65 + i), letter=chr(65 + i))
    ids = {node["id"] for node in groups["waypoints"]}
    for node in groups["waypoints"] + groups["actions"]:
        assert set(node["connectors"]) <= ids, node
    for node in groups["spawns"]:
        assert node["id"] in ids, node
    return groups


def embedded_symbol(class_name):
    text = (p.SOURCE / f"scripts/{class_name}.as").read_text(encoding="utf8")
    return int(re.search(r'symbol="symbol(\d+)"', text)[1])


PHYSICS_SYMBOLS = {embedded_symbol(name): name for name in ("NodePhysBox", "NodePhysBox_")}


def source_image(sid):
    """Use supplied PNG only when its registration can be checked mechanically.

    Flash exports use either tight ceil(bounds) or two-pixel padded exports.
    A mismatch deliberately falls back to original vectors, never a guessed crop.
    """
    box = p.timeline_bounds(sid)
    paths = list((p.SOURCE / "sprites").glob(f"DefineSprite_{sid}_*/1.png"))
    if len(paths) != 1:
        return None
    with p.Image.open(paths[0]) as image:
        for padding in (0, 2):
            expected = (math.ceil(box[1] - box[0]) + padding * 2, math.ceil(box[3] - box[2]) + padding * 2)
            if image.size == expected:
                node = p.element("image", x=box[0] - padding, y=box[2] - padding, width=image.width, height=image.height)
                node.set(f"{{{p.XLINK}}}href", p.image_data(paths[0]))
                return node, {"renderer": "registered original sprite PNG", "png_export_padding": padding, "png_origin": [box[0] - padding, box[2] - padding], "image_bounds": list(box)}
    return None


class MapScene(p.Scene):
    """Reuse verified original map rasters inside tinted collision underlays.

    This retains exported text, additive highlights and filters inside the
    source art, while the surrounding collision color geometry stays vector.
    """
    def render(self, sid, frame=1, **kwargs):
        if sid in MAP_IMAGE_SYMBOLS and frame == 1:
            registered = source_image(sid)
            if registered:
                return registered[0]
        return super().render(sid, frame, **kwargs)


MAP_IMAGE_SYMBOLS = {child["symbol"] for frame in p.frames(3454)[0] for child in frame if child.get("name") == "imageMC"}


def prepare_map(map_id, settings):
    frame = p.named_frame(3454, map_id)
    arena = p.frames(3454)[0][frame - 1]
    wall = next(c for c in arena if c.get("name") == "wallMC")
    image = next(c for c in arena if c.get("name") == "imageMC")
    wall_children = p.frames(wall["symbol"])[0][0]
    box = next(c for c in wall_children if c.get("name") == "box")
    box_bounds = p.transformed_bounds(p.bounds(box["symbol"]), box["matrix"])
    width, height = int(box_bounds[1] - box_bounds[0]), int(box_bounds[3] - box_bounds[2])
    assert width > 0 and height > 0
    if map_id == "factory":
        manifest = p.prepare_factory()
    else:
        registered = source_image(image["symbol"])
        if registered:
            content, registration = registered
        else:
            content = MapScene(svg_filters=True).render(image["symbol"])
            registration = {"renderer": "original shape vectors via resvg", "image_bounds": list(p.timeline_bounds(image["symbol"])), "reason": "Supplied PNG registration could not be verified from timeline bounds"}
        visual = p.element("g", transform="matrix(" + " ".join(map(str, image["matrix"])) + ")")
        visual.append(content)
        p.raster(p.svg_canvas(width, height, visual), asset_path(f'{map_id}_visual.png'), resvg=True)
        # BitmapData.draw(wallMC) ignores the wallMC placement in Arena; nested
        # placement matrices, clip-depth ranges and all RGBA colors are retained.
        mask = MapScene(svg_filters=True, skip_names=("box",)).render(wall["symbol"])
        p.raster(p.svg_canvas(width, height, mask), asset_path(f'{map_id}_mask.png'), resvg=True)
        manifest = {"schema_version": 1, "id": map_id, "width": width, "height": height, "origin": [0, 0], "visual": asset_ref(f'{map_id}_visual.png'), "mask": asset_ref(f'{map_id}_mask.png'), "source": {"symbol": 3454, "frame": frame, "wall_symbol": wall["symbol"], "visual_symbol": image["symbol"], "image_matrix": image["matrix"], "wall_matrix": wall["matrix"], "box_bounds": list(box_bounds), **registration}, "fidelity_notes": ["Collision preserves source RGBA geometry, nested placement matrices and clip-depth ranges; edges rasterized by resvg, not compared against Flash BitmapData.draw.", "First timeline pose is used for animated scenery; ActionScript, particles, lights and dynamic physics are not emulated by the asset converter."]}
    manifest.update(node_metadata(arena))
    manifest["name"] = settings["name"]
    manifest["source_settings"] = settings
    manifest["backgrounds"] = []
    manifest["runtime_limitations"] = ["The map picture is static as in Arena.Init; live scenery is in map_decor.json. Original lighting remains incomplete. Source ambient particles run separately from the static map converter."]
    if manifest["physics_props"]:
        manifest["runtime_limitations"].append("Original physics prop nodes are recorded; their dynamic physics is not included in the static collision mask.")
    p.dump(asset_path(f'{map_id}_displaylist.json'), {"arena": arena, "wall": wall_children})
    print("Map", map_id, width, height, len(manifest["spawns"]), "spawns", flush=True)
    return manifest


def prepare_backgrounds(manifest):
    settings = manifest["source_settings"]
    for sid, key, layer in ((3466, "sky", "sky"), (3514, "bg2", "far"), (3514, "bg1", "near")):
        label = settings[key]
        if not label:
            continue
        frame = p.named_frame(sid, label)
        box = p.bounds(sid, frame)
        origin = [math.floor(box[0]), math.floor(box[2])]
        width, height = math.ceil(box[1]) - origin[0], math.ceil(box[3]) - origin[1]
        assert width > 0 and height > 0
        name = f"{manifest['id']}_bg_{layer}.png"
        content = p.Scene(svg_filters=True).render(sid, frame)
        p.raster(p.svg_canvas(width, height, content, offset=(-origin[0], -origin[1])), asset_path(name), resvg=True)
        metadata = {"image": asset_ref(f'{name}'), "layer": layer, "width": width, "height": height, "origin": origin, "source_symbol": sid, "source_frame": frame, "source_label": label}
        usebox = next((c for c in p.frames(sid)[0][frame - 1] if c.get("name") == "usebox"), None)
        if usebox:
            ub = p.transformed_bounds(p.bounds(usebox["symbol"]), usebox["matrix"])
            metadata["usebox_width"], metadata["usebox_height"] = ub[1] - ub[0], ub[3] - ub[2]
        manifest["backgrounds"].append(metadata)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--map", action="append", dest="maps")
    parser.add_argument("--no-backgrounds", action="store_true")
    args = parser.parse_args()
    order, settings = source_settings()
    selected = args.maps or order
    assert set(selected) <= set(order)
    p.OUT.mkdir(parents=True, exist_ok=True)
    all_effects = set()
    for map_id in selected:
        p.UNSUPPORTED.clear()
        manifest = prepare_map(map_id, settings[map_id])
        if not args.no_backgrounds:
            prepare_backgrounds(manifest)
        manifest["unsupported_placement_effects"] = sorted(p.UNSUPPORTED)
        all_effects.update(p.UNSUPPORTED)
        p.dump(asset_path(f'{map_id}.json'), manifest)
    catalog = {"schema_version": 1, "default_map": "factory", "source": "Stats_Maps.mapOrder / Arena symbol3454", "source_swf_sha256": hashlib.sha256((p.SOURCE / "scripts/_assets/assets.swf").read_bytes()).hexdigest(), "source_hashes": {name: hashlib.sha256((p.SOURCE / name).read_bytes()).hexdigest() for name in ("scripts/_assets/assets.swf", "scripts/Stats_Maps.as", "scripts/Arena.as")}, "maps": [], "unavailable": []}
    for map_id in order:
        path = asset_path(f'{map_id}.json')
        if path.exists():
            manifest = json.loads(path.read_text(encoding="utf8"))
            catalog["maps"].append({"id": map_id, "name": settings[map_id]["name"], "manifest": asset_ref(f'{map_id}.json'), "available": True, "width": manifest["width"], "height": manifest["height"], "source_frame": manifest["source"]["frame"], "manifest_sha256": hashlib.sha256(path.read_bytes()).hexdigest(), "mask_sha256": hashlib.sha256((p.ROOT / "assets" / manifest["mask"]).read_bytes()).hexdigest(), "runtime_limitations": manifest.get("runtime_limitations", [])})
        else:
            catalog["unavailable"].append({"id": map_id, "reason": "Not converted in this run"})
    p.dump(asset_path('maps.json'), catalog)
    print("Catalog:", len(catalog["maps"]), "maps; unsupported effects:", len(all_effects), flush=True)


if __name__ == "__main__":
    main()
