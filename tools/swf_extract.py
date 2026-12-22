"""Minimal, read-only SWF display-list extractor for the supplied asset library."""
from __future__ import annotations
import copy
import json
import struct
import zlib
from pathlib import Path


class Bits:
    def __init__(self, data, offset=0):
        self.data, self.bit = data, offset * 8

    def u(self, count):
        value = 0
        for _ in range(count):
            value = (value << 1) | ((self.data[self.bit // 8] >> (7 - self.bit % 8)) & 1)
            self.bit += 1
        return value

    def s(self, count):
        value = self.u(count)
        return value - (1 << count) if count and value & (1 << (count - 1)) else value

    def align(self):
        self.bit = ((self.bit + 7) // 8) * 8

    @property
    def offset(self):
        return (self.bit + 7) // 8


def rectangle(data, offset=0):
    bits = Bits(data, offset)
    n = bits.u(5)
    return [bits.s(n) / 20 for _ in range(4)], bits.offset


def matrix(data, offset=0):
    bits = Bits(data, offset)
    a = d = 1.0
    b = c = 0.0
    if bits.u(1):
        n = bits.u(5)
        a, d = bits.s(n) / 65536, bits.s(n) / 65536
    if bits.u(1):
        n = bits.u(5)
        b, c = bits.s(n) / 65536, bits.s(n) / 65536
    n = bits.u(5)
    tx, ty = bits.s(n) / 20, bits.s(n) / 20
    return [a, b, c, d, tx, ty], bits.offset


def color_transform(data, offset=0, alpha=True):
    bits = Bits(data, offset)
    has_add, has_mult, n = bits.u(1), bits.u(1), bits.u(4)
    count = 4 if alpha else 3
    mult = [bits.s(n) / 256 for _ in range(count)] if has_mult else [1] * count
    add = [bits.s(n) for _ in range(count)] if has_add else [0] * count
    return {"mult": mult, "add": add}, bits.offset


def tags(data, offset=0):
    while offset + 2 <= len(data):
        head = struct.unpack_from("<H", data, offset)[0]
        offset += 2
        code, size = head >> 6, head & 63
        if size == 63:
            size = struct.unpack_from("<I", data, offset)[0]
            offset += 4
        if offset + size > len(data):
            raise ValueError("Truncated SWF tag")
        yield code, data[offset:offset + size]
        offset += size
        if code == 0:
            break


def string(data, offset):
    end = data.index(0, offset)
    return data[offset:end].decode("utf8"), end + 1


def shape_bitmap_dependencies(code, data, *, include_unavailable=False):
    """Read bitmap-fill IDs, including StateNewStyles and Shape4 line fills.

    SVG embeds can re-encode JPEGs or unpremultiply lossless pixels, so matching
    embedded file hashes alone cannot recover the complete SWF dependency graph.
    Geometry is consumed to locate style changes; it is not reinterpreted.
    """
    if code not in (2, 22, 32, 83):
        raise ValueError(f"Tag {code} is not a regular shape")
    _, pos = rectangle(data, 2)
    if code == 83:
        _, pos = rectangle(data, pos)
        pos += 1
    found = set()
    color_size = 4 if code in (32, 83) else 3

    def fill(pos):
        kind = data[pos]
        pos += 1
        if kind == 0:
            return pos + color_size
        if kind in (16, 18, 19):
            _, pos = matrix(data, pos)
            count = data[pos] & 15
            return pos + 1 + count*(1+color_size) + (2 if kind == 19 else 0)
        if kind in (64, 65, 66, 67):
            bitmap = struct.unpack_from("<H", data, pos)[0]
            # 0xffff is the unavailable-bitmap sentinel, not a character ID.
            if bitmap != 65535 or include_unavailable:
                found.add(bitmap)
            return matrix(data, pos+2)[1]
        raise ValueError(f"Unsupported shape fill type {kind}")

    def count(pos):
        size = data[pos]
        pos += 1
        if size == 255:
            size = struct.unpack_from("<H", data, pos)[0]
            pos += 2
        return size, pos

    def styles(pos):
        size, pos = count(pos)
        for _ in range(size):
            pos = fill(pos)
        size, pos = count(pos)
        for _ in range(size):
            pos += 2  # Line width in twips.
            if code == 83:
                flags = Bits(data, pos)
                flags.u(2)  # StartCapStyle.
                joint = flags.u(2)
                has_fill = flags.u(1)
                flags.u(11)
                pos = flags.offset + (2 if joint == 2 else 0)
                pos = fill(pos) if has_fill else pos+4
            else:
                pos += color_size
        return pos

    bits = Bits(data, styles(pos))
    fill_bits, line_bits = bits.u(4), bits.u(4)
    while True:
        if bits.u(1):
            straight, size = bits.u(1), bits.u(4)+2
            if straight:
                if bits.u(1):
                    bits.u(2*size)
                else:
                    bits.u(1)
                    bits.u(size)
            else:
                bits.u(4*size)
            continue
        flags = bits.u(5)
        if not flags:
            return found
        if flags & 1:
            bits.u(2*bits.u(5))
        if flags & 2:
            bits.u(fill_bits)
        if flags & 4:
            bits.u(fill_bits)
        if flags & 8:
            bits.u(line_bits)
        if flags & 16:
            bits = Bits(data, styles(bits.offset))
            fill_bits, line_bits = bits.u(4), bits.u(4)


def filters(data, offset):
    count = data[offset]
    offset += 1
    result = []
    for _ in range(count):
        kind = data[offset]
        offset += 1
        start = offset
        if kind == 6:
            values = list(struct.unpack_from("<20f", data, offset))
            offset += 80
            result.append({"type": kind, "matrix": values})
            continue
        fixed_sizes = {0: 23, 1: 9, 2: 15, 3: 27}
        if kind in fixed_sizes:
            offset += fixed_sizes[kind]
        elif kind in (4, 7):
            offset += 1 + 5 * data[offset] + 19
        elif kind == 5:
            offset += 15 + 4 * data[offset] * data[offset + 1]
        else:
            raise ValueError(f"Unknown SWF filter {kind}")
        raw = data[start:offset]
        decoded = {"type": kind, "raw_hex": raw.hex()}
        # Preserve the bytes while exposing all parameters used by the source
        # corpus. Decoding a filter is not evidence that a renderer applies it.
        def fixed(pos):
            return struct.unpack_from("<i", raw, pos)[0] / 65536
        if kind == 1:
            decoded.update(blur_x=fixed(0), blur_y=fixed(4), passes=raw[8] >> 3)
        elif kind in (0, 2, 3):
            blur_offset = 8 if kind == 3 else 4
            decoded.update(blur_x=fixed(blur_offset), blur_y=fixed(blur_offset+4))
            decoded["color_rgba" if kind != 3 else "shadow_rgba"] = list(raw[:4])
            if kind == 3:
                decoded["highlight_rgba"] = list(raw[4:8])
            strength_offset = blur_offset + 8
            if kind != 2:
                decoded.update(angle_radians=fixed(strength_offset), distance=fixed(strength_offset+4))
                strength_offset += 8
            flags = raw[-1]
            decoded.update(strength=struct.unpack_from("<H", raw, strength_offset)[0] / 256,
                           inner=bool(flags & 128), knockout=bool(flags & 64),
                           composite_source=bool(flags & 32), passes=flags & (15 if kind == 3 else 31))
            if kind == 3:
                decoded["on_top"] = bool(flags & 16)
        result.append(decoded)
    return result, offset


def placement(code, data):
    f1 = data[0]
    f2 = data[1] if code == 70 else 0
    offset = 2 if code == 70 else 1
    depth = struct.unpack_from("<H", data, offset)[0]
    offset += 2
    out = {"depth": depth, "move": bool(f1 & 1)}
    if code == 70 and (f2 & 8 or (f2 & 16 and f1 & 2)):
        out["class_name"], offset = string(data, offset)
    if f1 & 2:
        out["symbol"] = struct.unpack_from("<H", data, offset)[0]
        offset += 2
    if f1 & 4:
        out["matrix"], offset = matrix(data, offset)
    if f1 & 8:
        out["color_transform"], offset = color_transform(data, offset)
    if f1 & 16:
        out["ratio"] = struct.unpack_from("<H", data, offset)[0]
        offset += 2
    if f1 & 32:
        out["name"], offset = string(data, offset)
    if f1 & 64:
        out["clip_depth"] = struct.unpack_from("<H", data, offset)[0]
        offset += 2
    if code == 70:
        if f2 & 1:
            out["filters"], offset = filters(data, offset)
        if f2 & 2:
            out["blend_mode"] = data[offset]
            offset += 1
        if f2 & 4:
            out["cache_as_bitmap"] = data[offset]
            offset += 1
        if f2 & 32:
            out["visible"] = bool(data[offset])
            offset += 1
        if f2 & 64:
            out["opaque_background_rgba"] = list(data[offset:offset + 4])
            offset += 4
    # Preserve unsupported tail so that filter/clip-action data is not silently lost.
    if offset < len(data):
        out["extension_flags"] = f2
        out["extension_hex"] = data[offset:].hex()
    return out


class Library:
    def __init__(self, path):
        raw = Path(path).read_bytes()
        data = zlib.decompress(raw[8:]) if raw[:3] == b"CWS" else raw[8:]
        if raw[:3] not in (b"FWS", b"CWS"):
            raise ValueError("Unsupported SWF compression")
        self.stage, offset = rectangle(data)
        rate, self.root_frames = struct.unpack_from("<HH", data, offset)
        self.fps = rate / 256
        self.definitions = {}
        self.exports = {}
        for code, payload in tags(data, offset + 4):
            if code in (2, 22, 32, 83, 39, 46, 84, 11, 33, 37, 21, 35, 36, 20, 6, 90, 87, 7, 34):
                sid = struct.unpack_from("<H", payload)[0]
                self.definitions[sid] = (code, payload)
            if code == 56:
                count = struct.unpack_from("<H", payload)[0]
                pos = 2
                for _ in range(count):
                    sid = struct.unpack_from("<H", payload, pos)[0]
                    name, pos = string(payload, pos + 2)
                    self.exports[sid] = name

    def frames(self, sid):
        code, payload = self.definitions[sid]
        if code != 39:
            raise ValueError(f"{sid} is not DefineSprite")
        display, result, labels = {}, [], []
        for code, data in tags(payload, 4):
            if code in (26, 70):
                item = placement(code, data)
                depth = item["depth"]
                if item["move"] and depth in display:
                    display[depth].update(item)
                else:
                    display[depth] = {"matrix": [1, 0, 0, 1, 0, 0], **item}
            elif code == 28:
                display.pop(struct.unpack_from("<H", data)[0], None)
            elif code == 43:
                name, _ = string(data, 0)
                labels.append({"frame": len(result) + 1, "name": name})
            elif code == 1:
                result.append(copy.deepcopy([display[k] for k in sorted(display)]))
        return result, labels

    def symbol_info(self, sid):
        code, payload = self.definitions[sid]
        out = {"symbol": sid, "tag": code, "export": self.exports.get(sid)}
        if code in (2, 22, 32, 83):
            out["bounds"], _ = rectangle(payload, 2)
        if code in (46, 84):
            # Morph export canvases span both endpoint RECTs, not StartBounds.
            start, offset = rectangle(payload, 2)
            end, _ = rectangle(payload, offset)
            out["start_bounds"], out["end_bounds"] = start, end
            out["bounds"] = [min(start[0], end[0]), max(start[1], end[1]),
                             min(start[2], end[2]), max(start[3], end[3])]
        if code == 39:
            frames, labels = self.frames(sid)
            out.update(frame_count=len(frames), labels=labels)
        return out


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument("swf")
    parser.add_argument("--symbol", type=int, default=3454)
    parser.add_argument("--frame", type=int, default=3)
    args = parser.parse_args()
    lib = Library(args.swf)
    frames, labels = lib.frames(args.symbol)
    print(json.dumps({"symbol": lib.symbol_info(args.symbol), "display": frames[args.frame - 1]}, indent=2))
