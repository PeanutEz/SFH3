"""Prepare original map, Engineer, weapon and pickup art from read-only Flash export.

python -m pip install --target .tools/python pillow cairosvg
python tools/prepare_assets.py

The converter covers all 13 maps, Engineer skin81 and six firearm variants.
It does not execute arbitrary ActionScript. Known setup/callback selections are
explicit below, and raster differences from Flash remain unverified.
"""
from __future__ import annotations
from asset_layout import asset_path, asset_ref, normalize_references, write_index
import base64
import argparse
import copy
import hashlib
import io
import json
import math
import re
import shutil
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / ".tools" / "python"))
from PIL import Image
import cairosvg
from swf_extract import Library

SOURCE = ROOT / "SFH3_datas"
OUT = ROOT / "assets" / "derived"
NS = "http://www.w3.org/2000/svg"
XLINK = "http://www.w3.org/1999/xlink"
ET.register_namespace("", NS)
ET.register_namespace("xlink", XLINK)
LIB = Library(SOURCE / "scripts" / "_assets" / "assets.swf")
UNSUPPORTED = set()
BODY_PARTS = {"body", "waist", "legup1", "legup2", "leglow1", "leglow2", "foot1", "foot2", "armup1", "armup2", "armlow1", "armlow2", "hand1", "hand2"}


def element(name, **attributes):
    return ET.Element(f"{{{NS}}}{name}", {k.replace("_", "-"): str(v) for k, v in attributes.items()})


def hide_radial_fills(content):
    """Suppress soft radial art while retaining the solid outline and fills."""
    fills = {f"url(#{gradient.get('id')})" for gradient in content.iter(f"{{{NS}}}radialGradient")}
    for node in content.iter():
        if node.get('fill') in fills:
            node.set('fill', 'none')
    return content


@lru_cache(None)
def frames(sid):
    return LIB.frames(sid)


def named_frame(sid, name):
    return next(x["frame"] for x in frames(sid)[1] if x["name"] == name)


def transform_point(matrix, x, y):
    a, b, c, d, tx, ty = matrix
    return a * x + c * y + tx, b * x + d * y + ty


def transformed_bounds(bounds, matrix):
    x0, x1, y0, y1 = bounds
    points = [transform_point(matrix, x, y) for x in (x0, x1) for y in (y0, y1)]
    return min(p[0] for p in points), max(p[0] for p in points), min(p[1] for p in points), max(p[1] for p in points)


@lru_cache(None)
def bounds(sid, frame=1):
    code, payload = LIB.definitions[sid]
    if code != 39:
        if code in (6, 20, 21, 35, 36, 90):
            paths = sorted((SOURCE / "images").glob(f"{sid}.*"))
            if len(paths) == 1:
                with Image.open(paths[0]) as image:
                    return (0, image.width, 0, image.height)
        info = LIB.symbol_info(sid)
        if "bounds" in info:
            return info["bounds"]
        return (0, 0, 0, 0)
    children = frames(sid)[0][frame - 1]
    boxes = [transformed_bounds(bounds(c["symbol"]), c["matrix"]) for c in children if c.get("symbol") in LIB.definitions]
    if not boxes:
        return (0, 0, 0, 0)
    return min(b[0] for b in boxes), max(b[1] for b in boxes), min(b[2] for b in boxes), max(b[3] for b in boxes)


def edit_text_bounds(sid):
    """DefineEditText: the character id, then a bit-packed RECT in twips."""
    bits = "".join(f"{byte:08b}" for byte in LIB.definitions[sid][1][2:20])
    size = int(bits[:5], 2)
    values = []
    for i in range(4):
        field = bits[5 + i * size:5 + (i + 1) * size]
        values.append((int(field, 2) - (int(field[0]) << size)) / 20)
    return tuple(values)


def action_size(matrix):
    """MovieClip.width/height of a NodeAiAction, which AI.as passes to inBox.

    bounds() reports text fields as an empty box at their registration point.
    Here that point lies 64px left of the shape and would double the width.
    """
    boxes = [
        transformed_bounds(edit_text_bounds(c["symbol"]) if LIB.definitions[c["symbol"]][0] == 37 else bounds(c["symbol"]), c["matrix"])
        for c in frames(3020)[0][0]
    ]
    box = min(b[0] for b in boxes), max(b[1] for b in boxes), min(b[2] for b in boxes), max(b[3] for b in boxes)
    box = transformed_bounds(box, matrix)
    return {"width": box[1] - box[0], "height": box[3] - box[2], "bounds": list(box)}


@lru_cache(None)
def timeline_bounds(sid):
    """Bounds used by exported sprite PNGs include all nested timeline frames."""
    if LIB.definitions[sid][0] != 39:
        return bounds(sid)
    boxes = [transformed_bounds(timeline_bounds(c["symbol"]), c["matrix"]) for f in frames(sid)[0] for c in f if c.get("symbol") in LIB.definitions]
    if not boxes:
        return (0, 0, 0, 0)
    return min(b[0] for b in boxes), max(b[1] for b in boxes), min(b[2] for b in boxes), max(b[3] for b in boxes)


def combine_color(parent, child):
    pm, pa = parent["mult"], parent["add"]
    cm, ca = child["mult"], child["add"]
    return {"mult": [p * c for p, c in zip(pm, cm)], "add": [a + p * c for a, p, c in zip(pa, pm, ca)]}


IDENTITY_COLOR = {"mult": [1, 1, 1, 1], "add": [0, 0, 0, 0]}


@lru_cache(maxsize=64)
def transformed_image_data(href, mult, add):
    """Apply SWF's four independent straight-RGBA channel transforms to pixels.

    FFDec embeds bitmap fills in image nodes. Rewriting only SVG fill colors
    misses these pixels (and the PNG-backed static text emitted by UIScene).
    Keep registration, pattern transforms and clipping on the original node.
    """
    if not href.lower().startswith("data:image/") or "," not in href:
        raise ValueError("expected an embedded base64 image")
    header, encoded = href.split(",", 1)
    if not header.lower().endswith(";base64"):
        raise ValueError("expected an embedded base64 image")
    with Image.open(io.BytesIO(base64.b64decode(encoded, validate=True))) as original:
        image = original.convert("RGBA")
    channels = [channel.point([max(0, min(255, round(value*m+a))) for value in range(256)])
                for channel, m, a in zip(image.split(), mult, add)]
    stream = io.BytesIO()
    Image.merge("RGBA", channels).save(stream, format="PNG")
    return "data:image/png;base64," + base64.b64encode(stream.getvalue()).decode("ascii")


def apply_color(root, transform):
    mult, add = transform["mult"], transform["add"]
    if list(mult) == [1, 1, 1, 1] and list(add) == [0, 0, 0, 0]:
        return
    for node in root.iter():
        if node.tag.rsplit("}", 1)[-1] == "image":
            key = f"{{{XLINK}}}href" if node.get(f"{{{XLINK}}}href") is not None else "href"
            href = node.get(key)
            if href:
                try:
                    node.set(key, transformed_image_data(href, tuple(mult), tuple(add)))
                except (ValueError, OSError) as error:
                    UNSUPPORTED.add(f"bitmap color transform not applied: {error}")
        for key in ("fill", "stroke", "stop-color"):
            color = node.get(key, "")
            if re.fullmatch(r"#[0-9a-fA-F]{6}", color):
                rgb = [int(color[i:i + 2], 16) for i in (1, 3, 5)]
                node.set(key, "#" + "".join(f"{max(0,min(255,round(v*m+a))):02x}" for v, m, a in zip(rgb, mult, add)))
        for key in ("fill-opacity", "stroke-opacity", "stop-opacity"):
            if node.get(key) is not None:
                opacity = float(node.get(key))
                node.set(key, str(max(0, min(1, opacity * mult[3] + add[3] / 255))))
    if mult[3] != 1 or add[3]:
        # Untagged fills have opacity 1. Existing per-fill opacities above were
        # transformed explicitly, so add the default only to drawable leaves.
        for node in root.iter():
            if node.tag.rsplit("}", 1)[-1] in ("path", "rect", "circle", "polygon", "ellipse"):
                if node.get("fill", "none") != "none" and node.get("fill-opacity") is None:
                    node.set("fill-opacity", str(max(0, min(1, mult[3] + add[3] / 255))))


SVG_NUMBER = re.compile(r"[-+]?(?:\d*\.\d+|\d+\.?\d*)(?:[eE][-+]?\d+)?")


def morph_value(start, end, fraction, *, path=False):
    """Interpolate matching FFDec SWF morph endpoints, never SMIL time."""
    if re.fullmatch(r"#[0-9a-fA-F]{6}", start) and re.fullmatch(r"#[0-9a-fA-F]{6}", end):
        return "#" + "".join(f"{math.floor(int(start[i:i+2], 16) * (1-fraction) + int(end[i:i+2], 16) * fraction + .5):02x}" for i in (1, 3, 5))
    numbers = [SVG_NUMBER.findall(value) for value in (start, end)]
    skeletons = [SVG_NUMBER.sub("#", value) for value in (start, end)]
    if path:
        # Different topology cannot safely be paired by numeric position.
        structure = [re.sub(r"[\s,]+", "", value) for value in skeletons]
        valid = structure[0] == structure[1]
    else:
        valid = all(re.fullmatch(r"[\s,#]*", value) for value in skeletons)
    if not valid or not numbers[0] or len(numbers[0]) != len(numbers[1]):
        if start == end:
            return start
        raise ValueError("incompatible morph endpoint structure")
    values = iter(float(a) * (1-fraction) + float(b) * fraction for a, b in zip(*numbers))
    return SVG_NUMBER.sub(lambda _: format(next(values), ".12g"), start)


def svg_transform_matrix(text):
    """Collapse SVG post-multiplied transform lists to one affine matrix."""
    result = [1., 0., 0., 1., 0., 0.]
    def multiply(left, right):
        a, b, c, d, x, y = left
        e, f, g, h, u, v = right
        return [a*e+c*f, b*e+d*f, a*g+c*h, b*g+d*h, a*u+c*v+x, b*u+d*v+y]
    remainder = re.sub(r"([A-Za-z]+)\(([^)]*)\)", "", text)
    if remainder.strip(" ,\t\n"):
        raise ValueError("malformed SVG transform list")
    for kind, arguments in re.findall(r"([A-Za-z]+)\(([^)]*)\)", text):
        values = [float(v) for v in SVG_NUMBER.findall(arguments)]
        if kind == "matrix" and len(values) == 6:
            operation = values
        elif kind == "translate" and len(values) in (1, 2):
            operation = [1, 0, 0, 1, values[0], values[1] if len(values) == 2 else 0]
        elif kind == "scale" and len(values) in (1, 2):
            operation = [values[0], 0, 0, values[-1], 0, 0]
        elif kind == "rotate" and len(values) in (1, 3):
            sine, cosine = math.sin(math.radians(values[0])), math.cos(math.radians(values[0]))
            operation = [cosine, sine, -sine, cosine, 0, 0]
            if len(values) == 3:
                x, y = values[1:]
                operation[4], operation[5] = x-cosine*x+sine*y, y-sine*x-cosine*y
        elif kind in ("skewX", "skewY") and len(values) == 1:
            tangent = math.tan(math.radians(values[0]))
            operation = [1, tangent if kind == "skewY" else 0, tangent if kind == "skewX" else 0, 1, 0, 0]
        else:
            raise ValueError(f"unsupported {kind} transform arguments")
        result = multiply(result, operation)
    return result


def freeze_morph(root, ratio, sid):
    """Resolve exported SMIL to a placement's unsigned SWF morph ratio."""
    if not isinstance(ratio, int) or not 0 <= ratio <= 65535:
        raise ValueError(f"Morph ratio must be an integer in 0..65535, got {ratio!r}")
    fraction = ratio / 65535
    for node in list(root.iter()):
        transforms = {}
        for animation in list(node):
            kind = animation.tag.rsplit("}", 1)[-1]
            if kind not in ("animate", "animateTransform"):
                continue
            attribute = animation.get("attributeName", "")
            try:
                if kind == "animateTransform":
                    transform = animation.get("type")
                    if transform not in ("matrix", "translate", "rotate", "scale", "skewX", "skewY"):
                        raise ValueError(f"unsupported transform {transform!r}")
                    value = morph_value(animation.get("from", ""), animation.get("to", ""), fraction)
                    operation = f"{transform}({value})"
                    additive = animation.get("additive", "replace")
                    if additive == "replace":
                        transforms[attribute] = operation
                    elif additive == "sum":
                        transforms[attribute] = transforms.get(attribute, node.get(attribute, "")) + " " + operation
                    else:
                        raise ValueError(f"unsupported additive mode {additive!r}")
                else:
                    values = animation.get("values", "").split(";")
                    if len(values) != 2:
                        raise ValueError("expected exactly two endpoint values")
                    if animation.get("calcMode", "linear") != "linear" or animation.get("keyTimes"):
                        raise ValueError("unsupported animation interpolation mode")
                    node.set(attribute, morph_value(*values, fraction, path=attribute == "d"))
            except ValueError as error:
                # Retain a failed attribute's static value, and explicitly report
                # the degraded branch instead of claiming supported parity.
                UNSUPPORTED.add(f"morph {sid} {attribute}: {error}")
            node.remove(animation)
        for attribute, value in transforms.items():
            try:
                matrix = svg_transform_matrix(value)
                node.set(attribute, "matrix(" + " ".join(format(v, ".12g") for v in matrix) + ")")
            except ValueError as error:
                UNSUPPORTED.add(f"morph {sid} {attribute}: {error}")
    return root


class Scene:
    def __init__(self, weapon="XM8A1", svg_filters=False, skip_names=(), skin_frame=81, face=1, skin_tone=1, hair=1, rarity=0, include_gun_parts=False):
        self.serial = 0
        self.weapon = weapon
        self.svg_filters = svg_filters
        self.skip_names = set(skip_names)
        self.skin_frame = skin_frame
        self.face = face
        self.skin_tone = skin_tone
        self.hair = hair
        self.rarity = rarity
        self.include_gun_parts = include_gun_parts

    def blur_wrapper(self, child, rendered):
        from source_filters import wrap
        return wrap(self, child, rendered, sys.modules[__name__])

    def filter_wrapper(self, child, rendered):
        matrices = []
        ct = child.get("color_transform")
        if ct:
            m, a = ct["mult"], ct["add"]
            matrices.append([m[0], 0, 0, 0, a[0] / 255, 0, m[1], 0, 0, a[1] / 255, 0, 0, m[2], 0, a[2] / 255, 0, 0, 0, m[3], a[3] / 255])
        for f in child.get("filters", []):
            if f["type"] != 6:
                continue
            values = list(f["matrix"])
            for k in (4, 9, 14, 19):
                values[k] /= 255
            matrices.append(values)
        if not matrices:
            return rendered
        self.serial += 1
        name = f"colorfilter{self.serial}"
        group, defs = element("g"), element("defs")
        filt = element("filter", id=name, x="-10%", y="-10%", width="120%", height="120%", color_interpolation_filters="sRGB")
        for values in matrices:
            filt.append(element("feColorMatrix", type="matrix", values=" ".join(map(str, values))))
        defs.append(filt)
        group.append(defs)
        filtered = element("g", filter=f"url(#{name})")
        filtered.append(rendered)
        group.append(filtered)
        return group

    def leaf(self, sid, color, ratio=0):
        code = LIB.definitions[sid][0]
        if code in (6, 20, 21, 35, 36, 90):
            paths = sorted((SOURCE / "images").glob(f"{sid}.*"))
            if len(paths) != 1:
                UNSUPPORTED.add(f"missing or ambiguous bitmap export {sid}")
                return element("g")
            with Image.open(paths[0]) as image:
                node = element("image", x=0, y=0, width=image.width, height=image.height)
            node.set(f"{{{XLINK}}}href", image_data(paths[0]))
            apply_color(node, color)
            return node
        morph = code in (46, 84)
        path = SOURCE / ("morphshapes" if morph else "shapes") / f"{sid}.svg"
        if not path.exists():
            UNSUPPORTED.add(f"missing shape SVG {sid}")
            return element("g")
        node = ET.parse(path).getroot()
        if morph:
            freeze_morph(node, ratio, sid)
            # FFDec's outer group normalizes the union canvas. Its offset is
            # unrelated to the current ratio's StartBounds; restore raw SWF
            # coordinates before applying any display-list placement matrix.
            children = [child for child in node if child.tag != f"{{{NS}}}defs"]
            normalizer = children[0] if len(children) == 1 else None
            transform = normalizer.get("transform", "") if normalizer is not None else ""
            values = [float(n) for n in SVG_NUMBER.findall(transform)]
            if normalizer is not None and normalizer.tag == f"{{{NS}}}g" and transform.startswith("matrix(") and len(values) == 6 and values[:4] == [1, 0, 0, 1]:
                normalizer.attrib.pop("transform")
            else:
                UNSUPPORTED.add(f"morph {sid} unsupported export normalization {transform!r}")
        self.serial += 1
        prefix = f"s{sid}i{self.serial}_"
        ids = {n.get("id"): prefix + n.get("id") for n in node.iter() if n.get("id")}
        for n in node.iter():
            for key, value in list(n.attrib.items()):
                for old, new in ids.items():
                    value = value.replace(f"url(#{old})", f"url(#{new})")
                    if value == "#" + old:
                        value = "#" + new
                n.set(key, ids.get(value, value) if key == "id" else value)
        apply_color(node, color)
        box = bounds(sid)
        group = element("g") if morph else element("g", transform=f"translate({box[0]} {box[2]})")
        group.extend(list(node))
        return group

    def render(self, sid, frame=1, *, color=None, skin=False, root_mode=None, clip_hidden=False, ancestry=(), ratio=0):
        color = color or IDENTITY_COLOR
        code, _ = LIB.definitions[sid]
        if code != 39:
            return self.leaf(sid, color, ratio) if code in (46, 84) else self.leaf(sid, color)
        all_frames = frames(sid)[0]
        children = all_frames[min(frame, len(all_frames)) - 1]
        group = element("g")
        clips = []
        for child in children:
            name = child.get("name", "")
            if name in self.skip_names:
                continue
            csid = child.get("symbol")
            if csid not in LIB.definitions:
                continue
            if skin and (name.startswith("reg") or name == "box"):
                continue
            if root_mode == "body" and name in {"arm1", "arm2", "head", "headhold", "arm1hold", "rope"}:
                continue
            if skin and name == "gun" and ancestry and ancestry[-1] in {"body", "legup1", "legup2"}:
                continue
            if skin and name == "part" and not self.include_gun_parts:
                continue
            if clip_hidden and name == "clip" and sid == 844:
                continue
            selected = 1
            if skin:
                if name in BODY_PARTS or name in {"head", "headhold"}:
                    selected = self.skin_frame
                elif name in {"face", "skin", "hair"}:
                    selected = {"face":self.face,"skin":self.skin_tone,"hair":self.hair}[name]
                elif name in {"gun", "gun2", "clip", "part"}:
                    try:
                        selected = named_frame(csid, self.weapon)
                        # ItemBox/Stats_Classes select real gun/clip/part
                        # timeline frames for the first four rarities. Broken
                        # and Prototype use the base frame plus a color
                        # transform, which callers apply to the whole gun.
                        if 0 <= self.rarity <= 3:
                            selected += self.rarity
                    except (StopIteration, ValueError):
                        selected = 1
            child_color = IDENTITY_COLOR if self.svg_filters else combine_color(color, child.get("color_transform", IDENTITY_COLOR))
            if child.get("visible") is False:
                continue
            if child.get("extension_hex"):
                UNSUPPORTED.add(f"placement extension preserved but not applied: symbol {sid}, depth {child['depth']}")
            identity_filter = [1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0]
            if not self.svg_filters and any(f['type'] == 6 and f.get("matrix") != identity_filter for f in child.get("filters", [])):
                UNSUPPORTED.add(f"nonidentity filter preserved but not applied: symbol {sid}, depth {child['depth']}")
            if child.get("blend_mode", 1) not in (0, 1, 2, 13):
                UNSUPPORTED.add(f"blend mode {child['blend_mode']} preserved but not applied: symbol {sid}, depth {child['depth']}")
            rendered = self.render(csid, selected, color=child_color, skin=skin, clip_hidden=clip_hidden, ancestry=ancestry + (name,), ratio=child.get("ratio", 0))
            if self.svg_filters:
                rendered = self.filter_wrapper(child, rendered)
            rendered = self.blur_wrapper(child, rendered)
            a, b, c, d, tx, ty = child["matrix"]
            wrapper = element("g", transform=f"matrix({a} {b} {c} {d} {tx} {ty})")
            wrapper.append(rendered)
            clips = [(end, key) for end, key in clips if end >= child["depth"]]
            if child.get("clip_depth"):
                self.serial += 1
                key = f"displayclip{self.serial}"
                defs = element("defs")
                # resvg intentionally rejects groups inside SVG1 clipPath.
                # Alpha masks preserve nested SWF group transforms and shape
                # coverage without flattening away their registration.
                x0, x1, y0, y1 = bounds(sid, frame)
                clip = element("mask", id=key, mask_type="alpha", maskUnits="userSpaceOnUse", x=x0-10, y=y0-10, width=x1-x0+20, height=y1-y0+20)
                clip.append(wrapper)
                defs.append(clip)
                group.append(defs)
                clips.append((child["clip_depth"], key))
                continue
            for _, key in clips:
                clipped = element("g", mask=f"url(#{key})")
                clipped.append(wrapper)
                wrapper = clipped
            if child.get("blend_mode") == 13:
                # SWF ERASE removes the source alpha from preceding siblings.
                # An SVG luminance mask keeps soft eraser coverage as well as
                # arbitrary affine transforms; alpha must not become a fill.
                self.serial += 1
                key = f"erasemask{self.serial}"
                x0, x1, y0, y1 = bounds(sid, frame)
                defs = element("defs")
                erase = element("mask", id=key, maskUnits="userSpaceOnUse", x=x0-10, y=y0-10, width=x1-x0+20, height=y1-y0+20)
                erase.append(element("rect", x=x0-10, y=y0-10, width=x1-x0+20, height=y1-y0+20, fill="white"))
                erase.append(self.filter_wrapper({"color_transform": {"mult": [0, 0, 0, 1], "add": [0, 0, 0, 0]}}, wrapper))
                defs.append(erase)
                outer = element("g")
                outer.append(defs)
                masked = element("g", mask=f"url(#{key})")
                masked.append(group)
                outer.append(masked)
                group = outer
                continue
            group.append(wrapper)
        return group


def svg_canvas(width, height, content, offset=(0, 0)):
    root = element("svg", width=width, height=height, viewBox=f"0 0 {width} {height}")
    wrapper = element("g", transform=f"translate({offset[0]} {offset[1]})")
    wrapper.append(content)
    root.append(wrapper)
    return ET.tostring(root)


def raster_seamless(svg, path):
    """Draw at 8x without per-shape anti-aliasing, then average.

    Anti-aliased neighbours each cover only part of a shared edge pixel, which
    leaves see-through seams (skin colour showing between two hair colours).
    """
    helper = ROOT / "target" / "debug" / "sfh_tools.exe"
    if not helper.exists():
        raise RuntimeError("Build the SVG renderer first: cargo build -p sfh_tools")
    with tempfile.TemporaryDirectory() as folder:
        svg_path = Path(folder) / "part.svg"
        svg_path.write_bytes(svg)
        subprocess.run([str(helper), "rasterize", str(svg_path), str(path), "--seamless"], check=True, capture_output=True)


def raster(svg, path, resvg=False):
    if resvg or b'feGaussianBlur' in svg:
        helper = ROOT / "target" / "debug" / "sfh_tools.exe"
        if not helper.exists():
            raise RuntimeError("Build the SVG filter renderer first: cargo build -p sfh_tools")
        path = Path(path)
        svg_path = (asset_path(path.with_suffix(".svg").name)
                    if path.resolve().is_relative_to(OUT.resolve())
                    else path.with_suffix(".svg"))
        svg_path.write_bytes(svg)
        subprocess.run([str(helper), "rasterize", str(svg_path), str(path)], check=True, capture_output=True)
    else:
        cairosvg.svg2png(bytestring=svg, write_to=str(path))


def svg_to_png(*, bytestring, output_width=None, output_height=None):
    """PNG bytes of a vector drawing, optionally scaled to an output size."""
    root = ET.fromstring(bytestring)
    if output_width is not None: root.set('width', str(output_width))
    if output_height is not None: root.set('height', str(output_height))
    work = ROOT / 'target' / 'filter-temp'
    work.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=work) as temp:
        output = Path(temp) / 'render.png'
        raster_seamless(ET.tostring(root), output)
        return output.read_bytes()


def dump(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(normalize_references(value), indent=2, ensure_ascii=False) + "\n", encoding="utf8")


def image_data(path):
    mime = "image/jpeg" if path.suffix.lower() in (".jpg", ".jpeg") else "image/png"
    return f"data:{mime};base64," + base64.b64encode(path.read_bytes()).decode()


def prepare_factory():
    arena = frames(3454)[0][named_frame(3454, "factory") - 1]
    wall = next(c for c in arena if c.get("name") == "wallMC")
    wall_children = frames(wall["symbol"])[0][0]
    box = next(c for c in wall_children if c.get("name") == "box")
    box_bounds = transformed_bounds(bounds(box["symbol"]), box["matrix"])
    width, height = int(box_bounds[1] - box_bounds[0]), int(box_bounds[3] - box_bounds[2])
    image = next(c for c in arena if c.get("name") == "imageMC")
    image_path = next((SOURCE / "sprites").glob(f"DefineSprite_{image['symbol']}_*/1.png"))
    image_bounds = timeline_bounds(image["symbol"])
    source_png = Image.open(image_path)
    # Supplied sprite export adds two transparent pixels on each side of the
    # all-timeline bounds. Verify this before registering a supplied PNG.
    expected_size = (math.ceil(image_bounds[1] - image_bounds[0]) + 4, math.ceil(image_bounds[3] - image_bounds[2]) + 4)
    assert source_png.size == expected_size, (source_png.size, expected_size)
    png_origin = [image_bounds[0] - 2, image_bounds[2] - 2]
    print("Factory", width, height, "image bounds", image_bounds, "source PNG", source_png.size, flush=True)
    visual = element("g")
    image_node = element("image", x=png_origin[0] + image["matrix"][4], y=png_origin[1] + image["matrix"][5], width=source_png.width, height=source_png.height)
    image_node.set(f"{{{XLINK}}}href", image_data(image_path))
    visual.append(image_node)
    visual_svg = svg_canvas(width, height, visual)
    (asset_path('factory_visual.svg')).write_bytes(visual_svg)
    raster(visual_svg, asset_path('factory_visual.png'))

    # wallMC consists of an image tinted black at alpha .25, clipped by shape
    # 3126, overlaid by the original color-coded shape 3127 and transparent box.
    mask = element("g")
    defs = element("defs")
    clip = element("clipPath", id="factory_wall_image_clip")
    clip.append(Scene().leaf(3126, IDENTITY_COLOR))
    defs.append(clip)
    mask.append(defs)
    source_alpha = source_png.convert("RGBA").getchannel("A").point(lambda a: round(a * 0.25))
    black = Image.new("RGBA", source_png.size, (0, 0, 0, 0))
    black.putalpha(source_alpha)
    black_path = asset_path('factory_wall_underlay.png')
    black.save(black_path)
    underlay = copy.deepcopy(image_node)
    underlay.set(f"{{{XLINK}}}href", image_data(black_path))
    clipped = element("g", clip_path="url(#factory_wall_image_clip)")
    clipped.append(underlay)
    mask.append(clipped)
    mask.append(Scene().leaf(3127, IDENTITY_COLOR))
    mask_svg = svg_canvas(width, height, mask)
    (asset_path('factory_mask.svg')).write_bytes(mask_svg)
    raster(mask_svg, asset_path('factory_mask.png'))

    spawns, waypoints, actions, pickups = [], [], [], []
    for child in arena:
        name = child.get("name", "")
        common = {"instance_name": name, "source_symbol": child["symbol"], "depth": child["depth"], "x": child["matrix"][4], "y": child["matrix"][5]}
        pieces = name.split("_")
        if child["symbol"] == 3028:
            spawns.append({**common, "id": pieces[0], "team": int(pieces[1] or 0)})
        elif child["symbol"] == 3025:
            waypoints.append({**common, "id": pieces[0], "connectors": list(pieces[1])})
        elif child["symbol"] == 3020:
            actions.append({**common, "action": pieces[0], "connectors": list(pieces[1]), **action_size(child["matrix"])})
        elif child["symbol"] == 3066:
            pickups.append({**common, "kind": pieces[0], "respawn_seconds": int(pieces[1])})
    ids = {p["id"] for p in waypoints}
    for wp in waypoints:
        assert set(wp["connectors"]) <= ids, wp
    manifest = {
        "schema_version": 1, "id": "factory", "width": width, "height": height,
        "origin": [0, 0], "visual": asset_ref('factory_visual.png'), "mask": asset_ref('factory_mask.png'),
        "spawns": spawns, "waypoints": waypoints, "actions": actions, "pickups": pickups,
        "source": {"symbol": 3454, "frame": 3, "wall_symbol": 3128, "visual_symbol": 3118, "image_bounds": list(image_bounds), "png_origin": png_origin, "png_export_padding": 2, "image_matrix": image["matrix"], "box_bounds": list(box_bounds)},
        "fidelity_notes": ["Visual uses original exported image_factory_205 PNG registered by all-timeline SWF bounds and inferred two-pixel export padding (dimensions verified).", "RGBA collision is losslessly stored; vector edges rasterized by CairoSVG, not validated against Flash BitmapData.draw.", "Original color-coded wall geometry is retained; do not replace with alpha-only collision."],
    }
    dump(asset_path('factory.json'), manifest)
    dump(asset_path('factory_displaylist.json'), {"arena": arena, "wall": wall_children})
    return manifest


def prepare_backgrounds(factory):
    backgrounds = []
    for sid, label, layer in [(3466, "factory", "sky"), (3514, "factory2", "far"), (3514, "factory1", "near")]:
        frame = named_frame(sid, label)
        box = bounds(sid, frame)
        origin = [math.floor(box[0]), math.floor(box[2])]
        width, height = math.ceil(box[1]) - origin[0], math.ceil(box[3]) - origin[1]
        content = Scene(svg_filters=True).render(sid, frame)
        path = f"factory_bg_{layer}.png"
        svg = svg_canvas(width, height, content, offset=(-origin[0], -origin[1]))
        (asset_path(f'factory_bg_{layer}.svg')).write_bytes(svg)
        raster(svg, asset_path(path), resvg=True)
        metadata = {"image": asset_ref(f'{path}'), "layer": layer, "width": width, "height": height, "origin": origin, "source_symbol": sid, "source_frame": frame, "source_label": label}
        usebox = next((c for c in frames(sid)[0][frame - 1] if c.get("name") == "usebox"), None)
        if usebox:
            ub = transformed_bounds(bounds(usebox["symbol"]), usebox["matrix"])
            metadata["usebox_width"], metadata["usebox_height"] = ub[1] - ub[0], ub[3] - ub[2]
        backgrounds.append(metadata)
        print("Background", label, width, height, flush=True)
    factory["backgrounds"] = backgrounds
    dump(asset_path('factory.json'), factory)


def render_image(sid, frame, filename, *, size=(128, 128), pivot=(32, 64), mode=None, skin=True, clip_hidden=False):
    content = Scene().render(sid, frame, skin=skin, root_mode=mode, clip_hidden=clip_hidden)
    svg = svg_canvas(*size, content, offset=pivot)
    raster(svg, asset_path(filename))
    return Image.open(asset_path(filename)).convert("RGBA")


def prepare_character():
    source_frames, labels = frames(1970)
    ranges = {x["name"]: (x["frame"], labels[i + 1]["frame"] - 1 if i + 1 < len(labels) else len(source_frames)) for i, x in enumerate(labels)}
    mapping = {"idle": "idle", "run": "run1", "runback": "runback1", "jump": "jump", "fall": "fallloop", "crouch": "duckloop", "crouchrun": "duckrun", "duckrunback": "duckrunback", "land": "land", "spawn": "spawn", "climbsmall": "climbsmall", "climbbig": "climbbig", "landhard": "landhard"}
    total = sum(end - start + 1 for start, end in [ranges[name] for name in mapping.values()])
    columns, cell, pivot = 16, 256, (128, 192)
    atlas = Image.new("RGBA", (columns * cell, math.ceil(total / columns) * cell))
    metadata, animations = [], {}
    index = 0
    for name, source_label in mapping.items():
        start, end = ranges[source_label]
        indices = []
        for frame in range(start, end + 1):
            # Body keeps original depth/matrices, but head/arms are separate
            # textures anchored to the animated holders, avoiding spare previews.
            content = Scene().render(1970, frame, skin=True, root_mode="body")
            png = svg_to_png(bytestring=svg_canvas(cell, cell, content, offset=pivot))
            import io
            image = Image.open(io.BytesIO(png)).convert("RGBA")
            atlas.alpha_composite(image, ((index % columns) * cell, (index // columns) * cell))
            parts = {c.get("name"): c for c in source_frames[frame - 1]}
            head = parts.get("headhold", parts.get("head"))
            arm = parts.get("arm1hold", parts.get("arm1"))
            metadata.append({"index": index, "source_frame": frame, "head": head["matrix"][4:6], "shoulder": arm["matrix"][4:6]})
            indices.append(index)
            index += 1
        animations[name] = {"frames": indices, "fps": 30, "source_label": source_label, "source_start": start, "source_end": end, "loop": name not in {"jump", "land", "spawn"}}
        print("Character", name, start, end, flush=True)
    atlas.save(asset_path('character_atlas.png'))
    render_image(1923, 81, "head.png", pivot=(64, 64))
    render_image(1965, named_frame(1965, "rifle"), "arm_front.png")
    render_image(928, named_frame(928, "rifle"), "arm_back.png")
    render_image(844, named_frame(844, "XM8A1"), "gun_xm8a1.png", size=(128, 64), pivot=(32, 32))
    shutil.copyfile(asset_path('gun_xm8a1.png'), asset_path('weapon.png'))
    dump(asset_path('weapon.json'), {"image": asset_ref('weapon.png'), "width": 128, "height": 64, "pivot": [32, 32], "muzzle": [76, 28], "source_symbol": 844, "source_frame": 12, "embedded_in_front_arm": True})

    # Front/back reload and shoot timelines use original arm poses and callback
    # frame ranges. Clip visibility at source frames 323/337 is applied here.
    arm_clips = {"idle": [311], "fire": list(range(312, 315)), "reload": list(range(315, 357))}
    arm_total = sum(map(len, arm_clips.values()))
    arm_columns, arm_cell = 16, 128
    front = Image.new("RGBA", (arm_columns * arm_cell, math.ceil(arm_total / arm_columns) * arm_cell))
    back = Image.new("RGBA", front.size)
    arm_metadata, arm_index = {}, 0
    for name, indices in arm_clips.items():
        out_indices = []
        for frame in indices:
            for sid, destination in [(1965, front), (928, back)]:
                content = Scene().render(sid, frame, skin=True, clip_hidden=323 <= frame < 337)
                import io
                png = svg_to_png(bytestring=svg_canvas(arm_cell, arm_cell, content, offset=(32, 64)))
                destination.alpha_composite(Image.open(io.BytesIO(png)).convert("RGBA"), ((arm_index % arm_columns) * arm_cell, (arm_index // arm_columns) * arm_cell))
            out_indices.append(arm_index)
            arm_index += 1
        arm_metadata[name] = {"frames": out_indices, "fps": 30, "source_frames": indices, "loop": name == "idle"}
    front.save(asset_path('arm_front_atlas.png'))
    back.save(asset_path('arm_back_atlas.png'))
    secondary_clips = {"idle": [1], "fire": list(range(2, 8)), "reload": list(range(8, 37))}
    secondary_total = sum(map(len, secondary_clips.values()))
    secondary_front = Image.new("RGBA", (16 * 128, math.ceil(secondary_total / 16) * 128))
    secondary_back = Image.new("RGBA", secondary_front.size)
    secondary_animations, secondary_index = {}, 0
    for name, source_indices in secondary_clips.items():
        atlas_indices = []
        for source_frame in source_indices:
            for sid, destination in [(1965, secondary_front), (928, secondary_back)]:
                content = Scene(weapon="P99").render(sid, source_frame, skin=True, clip_hidden=13 <= source_frame < 26)
                import io
                png = svg_to_png(bytestring=svg_canvas(128, 128, content, offset=(32, 64)))
                destination.alpha_composite(Image.open(io.BytesIO(png)).convert("RGBA"), ((secondary_index % 16) * 128, (secondary_index // 16) * 128))
            atlas_indices.append(secondary_index)
            secondary_index += 1
        secondary_animations[name] = {"frames": atlas_indices, "fps": 30, "source_frames": source_indices, "loop": name == "idle"}
    secondary_front.save(asset_path('secondary_front_arm_atlas.png'))
    secondary_back.save(asset_path('secondary_back_arm_atlas.png'))
    for filename, atlas_image in [("secondary_front_arm.png", secondary_front), ("secondary_back_arm.png", secondary_back)]:
        atlas_image.crop((0, 0, 128, 128)).save(asset_path(filename))
    manifest = {
        "schema_version": 1, "atlas": asset_ref('character_atlas.png'), "cell_width": cell, "cell_height": cell,
        "columns": columns, "rows": atlas.height // cell, "pivot": list(pivot), "animations": animations,
        "frames": metadata, "body_excludes": ["head", "arm1", "arm2", "headhold", "arm1hold", "rope"],
        "head": {"texture": asset_ref('head.png'), "width": 128, "height": 128, "pivot": [64, 64]},
        "front_arm": {"texture": asset_ref('arm_front.png'), "atlas": asset_ref('arm_front_atlas.png'), "width": 128, "height": 128, "cell_width": 128, "cell_height": 128, "columns": 16, "rows": front.height // 128, "pivot": [32, 64]},
        "back_arm": {"texture": asset_ref('arm_back.png'), "atlas": asset_ref('arm_back_atlas.png'), "width": 128, "height": 128, "cell_width": 128, "cell_height": 128, "columns": 16, "rows": back.height // 128, "pivot": [32, 64]},
        "gun": {"texture": asset_ref('gun_xm8a1.png'), "id": "XM8A1", "pivot": [32, 32], "embedded_in_front_arm": True},
        "arm_animations": arm_metadata,
        "secondary_front_arm": {"texture": asset_ref('secondary_front_arm.png'), "atlas": asset_ref('secondary_front_arm_atlas.png'), "width": 128, "height": 128, "cell_width": 128, "cell_height": 128, "columns": 16, "rows": secondary_front.height // 128, "pivot": [32, 64]},
        "secondary_back_arm": {"texture": asset_ref('secondary_back_arm.png'), "atlas": asset_ref('secondary_back_arm_atlas.png'), "width": 128, "height": 128, "cell_width": 128, "cell_height": 128, "columns": 16, "rows": secondary_back.height // 128, "pivot": [32, 64]},
        "secondary_arm_animations": secondary_animations,
        "arm_events": [{"source_frame": 314, "event": "doneShoot"}, {"source_frame": 315, "event": "reloadSound"}, {"source_frame": 316, "event": "checkFastReload"}, {"source_frame": 323, "event": "hideGunClip"}, {"source_frame": 337, "event": "showGunClip"}, {"source_frame": 356, "event": "doneReload"}],
        "source": {"unit_symbol": 1970, "head_symbol": 1923, "front_arm_symbol": 1965, "back_arm_symbol": 928, "body_frame": 81, "head_frame": 81, "color": 1, "face": 1, "skin": 1, "hair": 1, "gun_frame": 12, "rarity": 0},
        "fidelity_notes": ["Original vector shapes rendered with original SWF part placements and Engineer skin81.", "Runtime must place head/arms at animated head/shoulder anchors; body atlas excludes spare holders.", "CairoSVG rasterization has not been pixel-compared against original Flash runtime.", "Selected skin/loadout only; holstered secondary, spawn rope and full costume combinations are not included."],
    }
    for alias, target in {"run1": "run", "runback1": "runback", "duck": "crouch", "duckloop": "crouch", "duckrun": "crouchrun", "fallloop": "fall"}.items():
        manifest["animations"][alias] = copy.deepcopy(animations[target])
    dump(asset_path('character.json'), manifest)
    # Preview is original assembled parts for inspection, not a runtime fixture.
    preview = atlas.crop((0, 0, 256, 256))
    anchors = metadata[0]
    for texture, anchor, pp in [("arm_back.png", anchors["shoulder"], (32, 64)), ("head.png", anchors["head"], (64, 64)), ("arm_front.png", anchors["shoulder"], (32, 64))]:
        im = Image.open(asset_path(texture)).convert("RGBA")
        preview.alpha_composite(im, (round(pivot[0] + anchor[0] - pp[0]), round(pivot[1] + anchor[1] - pp[1])))
    preview.save(asset_path('character_preview.png'))
    return manifest


def prepare_support():
    sounds = {}
    for cls, name in [("S_XM8", "fire.mp3"), ("S_RifleReload", "reload.mp3"), ("S_Click", "click.mp3"), ("M_Menu", "menu.mp3"), ("S_Die1", "death.mp3"), ("S_P99", "secondary_shot.mp3"), ("S_PistolReload", "secondary_reload.mp3")]:
        text = (SOURCE / "scripts" / f"{cls}.as").read_text()
        source = re.search(r'\[Embed\(source="/([^\"]+)"', text)[1]
        shutil.copyfile(SOURCE / "scripts" / source, asset_path(name))
        sounds[cls] = asset_ref(name)
    font = SOURCE / "fonts" / "2061_QTypeSquare-Bold.ttf"
    shutil.copyfile(font, asset_path('QTypeSquare-Bold.ttf'))
    shutil.copyfile(asset_path('fire.mp3'), asset_path('shot.mp3'))
    shutil.copyfile(asset_path('menu.mp3'), asset_path('music.mp3'))
    shutil.copyfile(font, asset_path('font.ttf'))
    shutil.copyfile(asset_path('secondary_shot.mp3'), asset_path('pistol_fire.mp3'))
    shutil.copyfile(asset_path('secondary_reload.mp3'), asset_path('pistol_reload.mp3'))
    dump(asset_path('support.json'), {"sounds": sounds, "font": asset_ref('QTypeSquare-Bold.ttf')})


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--force',action='store_true',help='Regenerate even when all source/output hashes match')
    parser.add_argument('--record-cache',action='store_true',help='Hash an already generated complete asset tree')
    parser.add_argument('--verify-only',action='store_true',help='Verify generated source assets without rendering')
    options=parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    import asset_cache
    inputs=asset_cache.input_digest()
    if options.record_cache:
        write_index()
        print('Recorded asset cache:',asset_cache.record(inputs),'outputs');return
    if options.verify_only:
        subprocess.run([sys.executable,str(ROOT/'tools/validate_assets.py')],check=True);return
    if not options.force and asset_cache.valid(inputs):
        print('Original asset cache verified; no regeneration needed.');return
    factory = prepare_factory()
    prepare_backgrounds(factory)
    character = prepare_character()
    prepare_support()
    subprocess.run([sys.executable, str(ROOT / "tools/prepare_sounds.py")], check=True)
    report = {"schema_version": 1, "source_swf_sha256": hashlib.sha256((SOURCE / "scripts" / "_assets" / "assets.swf").read_bytes()).hexdigest(), "factory_dimensions": [factory["width"], factory["height"]], "character_frames": len(character["frames"]), "supported_background_effects": ["SWF ColorMatrix (type6), sRGB, all20 coefficients and offsets", "nested ColorTransform", "cacheAsBitmap retained as metadata; no appearance change"], "background_renderer": "resvg (sfh_tools)", "character_mask_renderer": "CairoSVG", "unsupported_placement_effects": sorted(UNSUPPORTED), "status": "Source-derived playable-slice assets; full Flash runtime fidelity remains unverified."}
    dump(asset_path('conversion-report.json'), report)
    # Keep separate content readers usable independently while this command
    # remains the complete reproducible asset preparation entry point.
    for script in ("prepare_maps.py", "prepare_radar.py", "prepare_missions.py", "prepare_catalog_weapons.py", "prepare_class_weapons.py", "prepare_pickups.py", "prepare_characters.py", "prepare_ui.py", "prepare_ui_panels.py", "prepare_slots.py", "prepare_cinematics.py", "prepare_effects.py", "prepare_music.py", "prepare_objectives.py", "prepare_perks.py", "prepare_map_runtime.py", "prepare_map_particles.py", "prepare_map_decor.py", "prepare_heads.py", "prepare_weapon_variants.py", "prepare_menu_actors.py", "prepare_gameplay_actors.py", "prepare_ragdolls.py", "prepare_reference_poses.py"):
        subprocess.run([sys.executable, str(ROOT / "tools" / script)], check=True)
    subprocess.run([sys.executable,str(ROOT/'tools/prepare_commerce.py')],check=True)
    subprocess.run([sys.executable,str(ROOT/'tools/prepare_itembox.py')],check=True)
    subprocess.run([sys.executable,str(ROOT/'tools/prepare_match_feedback.py')],check=True)
    subprocess.run([sys.executable,str(ROOT/'tools/prepare_hud_feedback.py')],check=True)
    subprocess.run([sys.executable,str(ROOT/'tools/prepare_characters.py'),'--alternate'],check=True)
    subprocess.run([sys.executable,str(ROOT/'tools/prepare_class_weapons.py'),'--id','eng_color3','--frame','83','--skin-tone','2'],check=True)
    subprocess.run([sys.executable,str(ROOT/'tools/prepare_characters.py'),'--frame','83','--id','eng_color3','--face','3','--skin','2','--hair','13'],check=True)
    catalog = json.loads((asset_path('maps.json')).read_text(encoding="utf8"))
    report["maps"] = [{"id": entry["id"], "manifest": entry["manifest"]} for entry in catalog["maps"]]
    report["map_placement_effects"] = {
        entry["id"]: manifest["unsupported_placement_effects"]
        for entry in catalog["maps"]
        for manifest in [json.loads((ROOT / "assets" / entry["manifest"]).read_text(encoding="utf8"))]
        if manifest.get("unsupported_placement_effects")
    }
    report["mission_records"] = 60
    report["weapon_variants"] = len(json.loads((asset_path('weapons.json')).read_text())["weapons"])
    report["character_classes"] = 8
    report["character_costumes"] = 16
    report["ui_screens"] = len(json.loads((asset_path('ui.json')).read_text())["screens"])
    report["campaign_nodes"] = len(json.loads((asset_path('ui.json')).read_text(encoding="utf8"))["campaign"]["nodes"])
    menu_actors = json.loads((asset_path('menu_actors.json')).read_text(encoding="utf8"))
    report["menu_actor_source_symbol"] = menu_actors["source_symbol"]
    report["menu_actor_body_parts"] = len(menu_actors["body_parts"])
    report["menu_actor_poses"] = len(menu_actors["poses"])
    report["rarity_presentations"] = len(json.loads((asset_path('weapon_variants.json')).read_text(encoding="utf8"))["variants"])
    report["pickup_variants"] = 6
    report["status"] = "Original source-derived static content; dynamic physics, scripted challenges and Flash runtime parity remain unverified."
    dump(asset_path('conversion-report.json'), report)
    write_index()
    asset_cache.record(inputs)
    print(json.dumps(report, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
