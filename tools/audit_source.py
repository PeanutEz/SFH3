"""Read-only inventory of the supplied Flash export; writes docs/data only.

Run from repository root: python tools/audit_source.py
No third-party packages or Flash execution are required.
"""

import csv
import hashlib
import json
import re
import struct
import zlib
from collections import Counter
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "SFH3_datas"
OUTPUT = ROOT / "docs" / "data" / "source-inventory.json"


def tags(data, offset=0):
    while offset + 2 <= len(data):
        header = struct.unpack_from("<H", data, offset)[0]
        offset += 2
        code, size = header >> 6, header & 63
        if size == 63:
            size = struct.unpack_from("<I", data, offset)[0]
            offset += 4
        if offset + size > len(data):
            raise ValueError("Truncated SWF tag")
        yield code, data[offset : offset + size]
        offset += size
        if code == 0:
            break


def rect(data):
    bit = 5
    width = data[0] >> 3
    values = []
    for _ in range(4):
        value = 0
        for _ in range(width):
            value = (value << 1) | ((data[bit // 8] >> (7 - bit % 8)) & 1)
            bit += 1
        if value & (1 << (width - 1)):
            value -= 1 << width
        values.append(value)
    return values, (bit + 7) // 8


def png_size(path):
    with path.open("rb") as stream:
        header = stream.read(24)
    if header[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"Invalid PNG: {path}")
    return struct.unpack_from(">II", header, 16)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    files = sorted(p for p in SOURCE.rglob("*") if p.is_file())
    directories = {}
    for folder in sorted(p for p in SOURCE.iterdir() if p.is_dir()):
        entries = [p for p in files if p.relative_to(SOURCE).parts[0] == folder.name]
        directories[folder.name] = {
            "files": len(entries),
            "bytes": sum(p.stat().st_size for p in entries),
            "extensions": dict(sorted(Counter(p.suffix for p in entries).items())),
        }

    with (SOURCE / "symbolClass" / "symbols.csv").open(encoding="utf-8-sig") as stream:
        symbols = {int(row[0]): row[1] for row in csv.reader(stream, delimiter=";")}
    swf_path = SOURCE / "scripts" / "_assets" / "assets.swf"
    compressed = swf_path.read_bytes()
    signature = compressed[:3].decode("ascii")
    if signature == "FWS":
        data = compressed[8:]
    elif signature == "CWS":
        data = zlib.decompress(compressed[8:])
    else:
        raise ValueError(f"Unsupported SWF signature: {signature}")
    bounds, pos = rect(data)
    fps, root_frames = struct.unpack_from("<HH", data, pos)
    top_tags = list(tags(data, pos + 4))
    top_counts = Counter(code for code, _ in top_tags)
    all_counts = Counter(top_counts)
    sprite_folders = {}
    png_by_folder = {}
    for path in files:
        relative = path.relative_to(SOURCE)
        if relative.parts[0] != "sprites" or path.suffix != ".png":
            continue
        folder = path.parent
        sid = int(folder.name.split("_")[1])
        sprite_folders.setdefault(sid, set()).add(folder)
        png_by_folder.setdefault(folder, []).append(path)
    sprites = []
    for code, payload in top_tags:
        if code != 39:
            continue
        sid, frame_count = struct.unpack_from("<HH", payload)
        frame = 1
        labels = []
        nested = Counter()
        for child_code, child_payload in tags(payload, 4):
            nested[child_code] += 1
            if child_code == 43:
                labels.append({"frame": frame, "name": child_payload.split(b"\0")[0].decode("utf-8")})
            if child_code == 1:
                frame += 1
        all_counts.update(nested)
        folders = sorted(sprite_folders.get(sid, set()))
        pngs = sorted(p for folder in folders for p in png_by_folder[folder])
        sizes = Counter(png_size(p) for p in pngs)
        sprites.append({
            "id": sid,
            "class": symbols.get(sid),
            "swf_frames": frame_count,
            "labels": labels,
            "tag_counts": dict(sorted(nested.items())),
            "png_directories": [p.relative_to(SOURCE).as_posix() for p in folders],
            "png_frames": len(pngs),
            "png_frame_numbers": sorted(int(p.stem) for p in pngs if p.stem.isdecimal()),
            "png_non_numeric_filenames": [p.name for p in pngs if not p.stem.isdecimal()],
            "png_sizes": [{"width": w, "height": h, "frames": n} for (w, h), n in sorted(sizes.items())],
        })

    embedded = []
    for path in sorted((SOURCE / "scripts").rglob("*.as")):
        content = path.read_text(encoding="utf-8-sig")
        for match in re.finditer(r'\[Embed\(source="([^"]+)"(?:, symbol="([^"]+)")?\)\]', content):
            embedded.append({"script": path.relative_to(SOURCE).as_posix(), "source": match[1], "symbol": match[2]})

    sound_duplicates = []
    sound_mismatches = []
    sound_source = SOURCE / "sounds"
    for path in sorted((SOURCE / "scripts" / "_assets").glob("*.mp3")):
        counterpart = sound_source / path.name
        if counterpart.exists() and sha(path) == sha(counterpart):
            sound_duplicates.append(path.name)
        else:
            sound_mismatches.append(path.name)

    output = {
        "schema_version": 1,
        "source_root": "SFH3_datas",
        "audit_date": "2026-10-29",
        "total_files": len(files),
        "total_bytes": sum(p.stat().st_size for p in files),
        "directories": directories,
        "symbol_classes": [{"id": k, "class": v} for k, v in sorted(symbols.items())],
        "as_embed_references": embedded,
        "swf": {
            "path": swf_path.relative_to(SOURCE).as_posix(),
            "sha256": sha(swf_path),
            "bytes": len(compressed),
            "signature": signature,
            "version": compressed[3],
            "declared_bytes": struct.unpack_from("<I", compressed, 4)[0],
            "frame_rate": fps / 256,
            "root_frames": root_frames,
            "rect_twips": bounds,
            "top_tag_counts": dict(sorted(top_counts.items())),
            "all_tag_counts_including_sprite_timelines": dict(sorted(all_counts.items())),
            "action_tag_counts": {str(k): all_counts[k] for k in (12, 59, 72, 82)},
            "sprites": sorted(sprites, key=lambda s: s["id"]),
            "raster_frame_count_mismatches": [
                {"id": s["id"], "class": s["class"], "swf_frames": s["swf_frames"], "png_frames": s["png_frames"]}
                for s in sorted(sprites, key=lambda s: s["id"])
                if s["swf_frames"] != s["png_frames"]
            ],
        },
        "duplicated_mp3_files_by_name_and_sha256": sound_duplicates,
        "mp3_counterpart_mismatches": sound_mismatches,
        "scope": "Inventory and SWF tag/label inspection only; no display-list evaluation, ActionScript execution, conversion or game validation.",
    }
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"output": str(OUTPUT), "files": len(files), "bytes": output["total_bytes"], "symbols": len(symbols), "sprites": len(sprites), "png_frames": sum(s["png_frames"] for s in sprites), "sound_duplicates": len(sound_duplicates), "sound_mismatches": sound_mismatches, "actions": output["swf"]["action_tag_counts"]}, ensure_ascii=False))


if __name__ == "__main__":
    main()
