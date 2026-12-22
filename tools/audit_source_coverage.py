"""Read every source file and audit script/symbol provenance, without Flash execution.

Static reachability is a candidate dependency, never evidence of runtime use.
Uses only Python's standard library and the existing read-only SWF extractor.
"""
from __future__ import annotations
from asset_layout import asset_path

import argparse
import base64
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
import csv
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import struct
import zlib
import xml.etree.ElementTree as ET

from audit_asset_links import GROUPS, references
from swf_extract import Library, color_transform, filters, matrix, placement, rectangle, shape_bitmap_dependencies, tags

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "SFH3_datas"
IDENTIFIER = re.compile(r"\b[A-Za-z_$][\w$]*\b")
FEATURE_REVIEWS = [
    ("slot_machine", "P1", "Source slot-machine timing, pricing and rewards require per-branch comparison with the current native implementation; decorative art alone is insufficient.",
     {"scripts/Menu.as": ["this.slotmachine.Init();", "SlotMachine(this.slotmachine).EnterFrame();"],
      "scripts/SlotMachine.as": ["public function Init()", "if(this.fc == 30)", "if(this.fc == 35)", "if(this.fc == 40)", "if(this.fc == this.endTime)"]},
     ["crates/sfh_app/src/inventory_ui.rs", "crates/sfh_app/src/profile.rs", "crates/sfh_app/src/slot_machine.rs"]),
    ("squad_code", "P1", "Source squad-code encoding, validation and complete opponent import must be compared with the current native implementation.",
     {"scripts/Menu.as": ["SD.readSquadCode(", "System.setClipboard(SD.squadCode)"],
      "scripts/SD.as": ["public static function createSquadCode()", "public static function readSquadCode(", "if(numCode != squadCodeTot)"]},
     ["crates/sfh_app/src/custom_runtime.rs", "crates/sfh_app/src/profile.rs"]),
    ("cutscenes", "P1", "Native cinematic catalog/player added; camera/fade timing, nested animation and exact Flash pixel parity still require reference comparison.",
     {"scripts/Main.as": ["this.startClass(Cutscene,{"],
      "scripts/Cutscene.as": ["this.sp.x +=", "if(this.timer > this.frameTimer)", "this.main.introDone();"]},
     ["crates/sfh_app/src/frontend.rs", "crates/sfh_app/src/main.rs", "crates/sfh_app/src/cinematics.rs", "tools/prepare_cinematics.py"]),
    ("flash_render_features", "P1", "Source filters/blend/morph data require explicit rendering; preserved metadata alone is insufficient.",
     {"scripts/Arena.as": ["this.lights[i].visible = SD.graphLights;"],
      "scripts/Water.as": ['blendMode = "hardlight";', "graphics.beginFill(MatchSettings.useMap.water,0.8);"]},
     ["tools/prepare_assets.py", "tools/swf_extract.py", "crates/sfh_app/src/ambient.rs"]),
    ("corpse_solver", "P2", "Rust ragdoll solver uses source parts/joints but has not been certified equivalent to Box2D.",
     {"scripts/PhysActor.as": ["public function createJoint(", "this.physWorld.m_world.CreateJoint(jointDef);"]},
     ["crates/sfh_app/src/ragdoll.rs"]),
    ("voice_payloads", "P2", "Source voice API exists; no invented voice payload should be substituted for absent mission calls.",
     {"scripts/Hud.as": ["public function setMsg(", "public function setCharMsg("],
      "scripts/SH.as": ["public static function playVoice("]},
     ["crates/sfh_app/src/music.rs"]),
]
DEFINITION_TAGS = {
    2: "shape", 22: "shape", 32: "shape", 83: "shape",
    46: "morphshape", 84: "morphshape", 39: "sprite",
    6: "bitmap", 20: "bitmap", 21: "bitmap", 35: "bitmap", 36: "bitmap", 90: "bitmap",
    10: "font", 48: "font", 75: "font", 91: "font",
    11: "text", 33: "text", 37: "edit_text", 14: "sound",
    7: "button", 34: "button", 87: "binary",
}


def closure(seeds, edges):
    """Cycle-safe closure, including the starting nodes."""
    found, pending = set(), list(seeds)
    while pending:
        current = pending.pop()
        if current in found:
            continue
        found.add(current)
        pending.extend(edges.get(current, ()))
    return found


def symbol_declarations(value, result=None):
    """Only explicit symbol-named fields; ordinary numeric values are not IDs."""
    result = set() if result is None else result
    if isinstance(value, dict):
        for key, child in value.items():
            if (key == "symbol" or key.endswith("_symbol")) and type(child) is int:
                result.add(child)
            symbol_declarations(child, result)
    elif isinstance(value, list):
        for child in value:
            symbol_declarations(child, result)
    return result


def button_symbols(code, data):
    """All button states, rather than just the resting state used for a plate."""
    pos, children = (5 if code == 34 else 2), set()
    while data[pos]:
        flags = data[pos]
        sid = struct.unpack_from("<H", data, pos + 1)[0]
        children.add(sid)
        _, pos = matrix(data, pos + 5)
        if code == 34:
            _, pos = color_transform(data, pos)
        if flags & 16:
            _, pos = filters(data, pos)
        if flags & 32:
            pos += 1
    return children


def file_record(path):
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    return {"path": path.relative_to(SOURCE).as_posix(),
            "bytes": path.stat().st_size, "sha256": digest}


def visual_export_audit(files):
    """Inspect every vector tree and raster header, including embedded fills.

    SVG image data lives outside the SWF placement graph. Matching its exact
    bytes to the exported images supplies those otherwise invisible edges.
    Raster headers establish dimensions/format only, not decoded pixel parity.
    """
    original_images = defaultdict(list)
    for record in files:
        if record["path"].startswith("images/"):
            original_images[record["sha256"]].append(record["path"])
    tags_seen, animation_attributes = Counter(), Counter()
    embedded, external, failures, svg_files, bitmap_edges = [], [], [], [], defaultdict(set)
    for record in files:
        relative = record["path"]
        if Path(relative).suffix.lower() != ".svg":
            continue
        svg_files.append(relative)
        try:
            root = ET.parse(SOURCE / relative).getroot()
        except ET.ParseError as error:
            failures.append({"path": relative, "error": str(error)})
            continue
        for node in root.iter():
            kind = node.tag.rsplit("}", 1)[-1]
            tags_seen[kind] += 1
            if kind.startswith("animate"):
                animation_attributes[node.get("attributeName", "")] += 1
            href = node.get("{http://www.w3.org/1999/xlink}href", node.get("href"))
            if not href or href.startswith("#"):
                continue
            if kind != "image" or not href.lower().startswith("data:image/"):
                external.append({"path": relative, "element": kind, "href": href[:200]})
                continue
            try:
                header, encoded = href.split(",", 1)
                if not header.lower().endswith(";base64"):
                    raise ValueError("image is not base64 encoded")
                data = base64.b64decode(encoded, validate=True)
                digest = hashlib.sha256(data).hexdigest()
                matches = sorted(original_images[digest])
                embedded.append({"path": relative, "mime": header[5:].split(";")[0].lower(),
                                 "bytes": len(data), "sha256": digest,
                                 "width": node.get("width"), "height": node.get("height"),
                                 "matching_original_images": matches})
                bitmap_edges[int(Path(relative).stem)].update(int(Path(match).stem) for match in matches)
            except (ValueError, TypeError) as error:
                failures.append({"path": relative, "error": str(error)})
    formats, dimensions, raster_failures = Counter(), Counter(), []
    sprite_exports = Counter()
    for record in files:
        relative = record["path"]
        suffix = Path(relative).suffix.lower()
        if suffix not in (".png", ".jpg", ".jpeg"):
            continue
        with (SOURCE / relative).open("rb") as stream:
            header = stream.read(24)
        formats[suffix] += 1
        if suffix == ".png":
            if header[:8] != b"\x89PNG\r\n\x1a\n" or header[12:16] != b"IHDR" or len(header) != 24:
                raster_failures.append({"path": relative, "error": "invalid PNG signature/IHDR"})
            else:
                width, height = struct.unpack_from(">II", header, 16)
                dimensions[f"{width}x{height}"] += 1
                if not width or not height:
                    raster_failures.append({"path": relative, "error": "empty PNG dimensions"})
        elif header[:2] != b"\xff\xd8":
            raster_failures.append({"path": relative, "error": "invalid JPEG signature"})
        match = re.match(r"sprites/DefineSprite_(\d+)(?:_|/)", relative)
        if match:
            sprite_exports[int(match[1])] += 1
    return {"svg_files": svg_files, "svg_count": len(svg_files),
            "svg_element_counts": dict(sorted(tags_seen.items())),
            "animation_attribute_counts": dict(sorted(animation_attributes.items())),
            "embedded_images": embedded, "external_references": external,
            "svg_failures": failures, "raster_count": sum(formats.values()),
            "raster_format_counts": dict(sorted(formats.items())),
            "png_dimension_counts": dict(sorted(dimensions.items())),
            "raster_header_failures": raster_failures,
            "sprite_export_frame_counts": dict(sorted(sprite_exports.items())),
            "bitmap_fill_dependencies": {sid: sorted(children) for sid, children in sorted(bitmap_edges.items())},
            "limitations": "Every SVG parsed and embedded image decoded from base64; every raster header inspected. This is structural validation, not full PNG/JPEG pixel decoding or Flash rendering comparison."}


def lexical_sites(text, names):
    """Literal source references, including comments; not semantic execution."""
    sites = []
    for number, line in enumerate(text.splitlines(), 1):
        hits = sorted(set(IDENTIFIER.findall(line)) & names)
        if hits:
            sites.append({"line": number, "names": hits, "code": line.strip()})
    return sites


def script_kind(relative, text):
    if relative.startswith("scripts/Box2D/"):
        return "box2d_dependency"
    if relative.startswith(("scripts/fl/", "scripts/com/")):
        return "ui_or_external_dependency"
    if relative.startswith("scripts/MBFZ3_"):
        return "generated_timeline_script"
    if re.search(r"class\s+[SM]_\w+\s+extends\s+Sound\b", text):
        return "embedded_audio_wrapper"
    if Path(relative).name.startswith("Stats_"):
        return "game_data_and_rules"
    if len(re.findall(r"\bfunction\s+", text)) <= 1 and "[Embed(" in text:
        return "embedded_display_wrapper"
    return "game_or_display_logic"


def build_report():
    paths = sorted(p for p in SOURCE.rglob("*") if p.is_file())
    with ThreadPoolExecutor(max_workers=8) as pool:
        files = list(pool.map(file_record, paths))
    manifest_digest = hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()
    inventory = {}
    for folder in sorted({f["path"].split("/")[0] for f in files}):
        entries = [f for f in files if f["path"].split("/")[0] == folder]
        inventory[folder] = {"files": len(entries), "bytes": sum(f["bytes"] for f in entries),
                             "extensions": dict(sorted(Counter(Path(f["path"]).suffix for f in entries).items()))}
    visual_exports = visual_export_audit(files)

    texts = {p.relative_to(SOURCE).as_posix(): p.read_text(encoding="utf-8-sig")
             for p in paths if p.suffix == ".as"}
    classes = {}
    for path, text in texts.items():
        found = re.search(r"\b(?:class|interface)\s+(\w+)", text)
        if found:
            classes[path] = found[1]
    class_names = set(classes.values())
    converter_texts = {p.relative_to(ROOT).as_posix(): p.read_text(encoding="utf8")
                       for p in (ROOT / "tools").glob("prepare_*.py")}
    consumer_map = defaultdict(set)
    for _, _, source, consumers, _ in GROUPS:
        for name in source:
            consumer_map["scripts/" + name].update("crates/sfh_app/src/" + x for x in consumers)
    # Reviewed logical equivalents supplement catalog provenance (there is no AS interpreter).
    for path in ["Unit.as", "Movement.as", "AI.as", "Status.as", "Score.as", "Bullet.as"]:
        consumer_map["scripts/" + path].add("crates/sfh_core/src/lib.rs")
    for path in texts:
        if Path(path).name.startswith("Bullet_"):
            consumer_map[path].update(["crates/sfh_core/src/lib.rs", "crates/sfh_core/src/rays.rs"])
    for name in ["Killstreak.as", "Killstreak_Turret.as", "Sentry.as", "Turret.as", "Tesla.as"]:
        consumer_map["scripts/" + name].add("crates/sfh_core/src/abilities.rs")
    consumer_map["scripts/SD.as"].add("crates/sfh_app/src/profile.rs")
    consumer_map["scripts/Hud.as"].add("crates/sfh_app/src/killfeed.rs")
    consumer_map["scripts/Score.as"].add("crates/sfh_app/src/killfeed.rs")
    scripts = []
    embedded_by_id = defaultdict(list)
    for path, text in sorted(texts.items()):
        name = classes.get(path, Path(path).stem)
        embedded = [int(s) for s in re.findall(r'symbol\s*=\s*"symbol(\d+)"', text)]
        for sid in embedded:
            embedded_by_id[sid].append(path)
        converter_sites = []
        for converter, body in converter_texts.items():
            for site in lexical_sites(body, {name}):
                converter_sites.append({"path": converter, **site})
            # File names containing punctuation are not identifier tokens.
            if not any(s["path"] == converter for s in converter_sites):
                for line, code in enumerate(body.splitlines(), 1):
                    if Path(path).name in code:
                        converter_sites.append({"path": converter, "line": line,
                                                "names": [Path(path).name], "code": code.strip()})
        functions = [{"name": m[1], "line": text.count("\n", 0, m.start()) + 1}
                     for m in re.finditer(r"\bfunction\s+(?:(?:get|set)\s+)?(\w+)\s*\(", text)]
        scripts.append({"path": path, "class": name, "category": script_kind(path, text),
                        "lines": len(text.splitlines()), "methods": functions,
                        "embedded_symbols": embedded,
                        "source_class_lexical_references": sorted((set(IDENTIFIER.findall(text)) & class_names) - {name}),
                        "converter_literal_evidence": converter_sites,
                        "reviewed_group_runtime_candidates": sorted(consumer_map[path]),
                        "semantic_review": "Automated lexical inventory; group-level runtime candidates need per-branch review, not full script parity."})

    swf_path = SOURCE / "scripts/_assets/assets.swf"
    raw = swf_path.read_bytes()
    data = zlib.decompress(raw[8:]) if raw[:3] == b"CWS" else raw[8:]
    _, pos = rectangle(data)
    library = Library(swf_path)
    definitions, edges, placements = {}, defaultdict(set), []
    for code, payload in tags(data, pos + 4):
        if code not in DEFINITION_TAGS:
            continue
        sid = struct.unpack_from("<H", payload)[0]
        definitions[sid] = {"id": sid, "tag": code, "kind": DEFINITION_TAGS[code]}
        if code in (2, 22, 32, 83):
            bitmaps = shape_bitmap_dependencies(code, payload, include_unavailable=True)
            definitions[sid]["bitmap_fill_symbols"] = sorted(bitmaps - {65535})
            definitions[sid]["has_unavailable_bitmap_fill"] = 65535 in bitmaps
            edges[sid].update(bitmaps - {65535})
        if code in (7, 34):
            edges[sid].update(button_symbols(code, payload))
        if code != 39:
            continue
        frame, depth_symbols = 1, {}
        for child_code, child in tags(payload, 4):
            if child_code == 1:
                frame += 1
            if child_code in (26, 70):
                item = placement(child_code, child)
                if "symbol" in item:
                    edges[sid].add(item["symbol"])
                    depth_symbols[item["depth"]] = item["symbol"]
                if item["depth"] in depth_symbols:
                    item["resolved_symbol"] = depth_symbols[item["depth"]]
                if any(key in item for key in ("ratio", "filters", "blend_mode", "extension_hex")):
                    placements.append({"parent_symbol": sid, "frame": frame, **item})
            elif child_code == 28:
                depth_symbols.pop(struct.unpack_from("<H", child)[0], None)
    for parent, children in visual_exports["bitmap_fill_dependencies"].items():
        edges[parent].update(children)
    with (SOURCE / "symbolClass/symbols.csv").open(encoding="utf-8-sig") as stream:
        symbol_classes = {int(row[0]): row[1] for row in csv.reader(stream, delimiter=";")}

    catalog_groups, declared_by, reachable_by = [], defaultdict(set), defaultdict(set)
    for ident, roots, source_names, consumers, status in GROUPS:
        resources, missing = references(roots)
        direct = set()
        for relative in resources:
            path = ROOT / "assets" / relative
            if path.suffix == ".json" and path.is_file():
                direct.update(symbol_declarations(json.loads(path.read_text(encoding="utf8"))))
        reachable = closure(direct, edges)
        for sid in direct:
            declared_by[sid].add(ident)
        for sid in reachable:
            reachable_by[sid].add(ident)
        catalog_groups.append({"id": ident, "root_catalogs": roots,
                               "declared_source_symbols": sorted(direct),
                               "potential_all_frame_dependencies": sorted(reachable),
                               "missing_declared_resources": missing,
                               "reviewed_source": ["scripts/" + name for name in source_names],
                               "reviewed_consumers": ["crates/sfh_app/src/" + name for name in consumers],
                               "limitations": status})
    source_files_by_symbol = defaultdict(list)
    for record in files:
        path = Path(record["path"])
        if path.parts[0] in ("shapes", "morphshapes", "images", "texts") and path.stem.isdecimal():
            source_files_by_symbol[int(path.stem)].append(record["path"])
    parents = defaultdict(set)
    for parent, children in edges.items():
        for child in children:
            parents[child].add(parent)
    symbols = []
    for sid, definition in sorted(definitions.items()):
        symbols.append({**definition, "class": symbol_classes.get(sid),
                        "embedded_by_scripts": sorted(embedded_by_id[sid]),
                        "source_files": sorted(source_files_by_symbol[sid]),
                        "child_symbols_all_frames": sorted(edges[sid]),
                        "parent_symbols_all_frames": sorted(parents[sid]),
                        "catalog_declarations": sorted(declared_by[sid]),
                        "potential_catalog_ancestry": sorted(reachable_by[sid])})
    morphs = [s for s in symbols if s["kind"] == "morphshape"]
    unknown_edges = sorted({child for children in edges.values() for child in children} - definitions.keys())
    source_baseline = asset_path('source-integrity.json')
    baseline = json.loads(source_baseline.read_text(encoding="utf8")) if source_baseline.is_file() else None
    current_hashes = {f["path"]: (f["bytes"], f["sha256"]) for f in files}
    baseline_matches = None if baseline is None else current_hashes == {
        f["path"]: (f["size"], f["sha256"]) for f in baseline["files"]}
    feature_reviews = []
    for ident, priority, finding, needles, consumers in FEATURE_REVIEWS:
        evidence = []
        for path, queries in needles.items():
            for number, code in enumerate(texts[path].splitlines(), 1):
                if any(query in code for query in queries):
                    evidence.append({"path": path, "line": number, "code": code.strip()})
        feature_reviews.append({"id": ident, "priority": priority, "reviewed_finding": finding,
                                "source_evidence": evidence, "candidate_implementation_files": consumers})
    return {
        "schema_version": 1, "generated_at_utc": datetime.now(timezone.utc).isoformat(),
        "source_root": "SFH3_datas", "source_file_count": len(files),
        "source_byte_count": sum(f["bytes"] for f in files), "inventory_sha256": manifest_digest,
        "source_integrity_baseline_matches": baseline_matches,
        "method": ["Read and SHA256 hash every supplied file.",
                   "Read every .as as UTF-8 and enumerate class/method/lexical references.",
                   "Decode every sprite PlaceObject2/3 tag and all button states, preserving source morph ratios/filter/blend metadata.",
                   "Traverse declared symbol fields in catalog JSON, then recursively traverse all source timeline frames.",
                   "No ActionScript execution, original Flash comparison, runtime-load tracing or proof of semantic parity."],
        "inventory": inventory, "files": files, "script_count": len(scripts),
        "script_categories": dict(sorted(Counter(s["category"] for s in scripts).items())),
        "scripts": scripts, "catalog_groups": catalog_groups,
        "visual_export_audit": visual_exports,
        "reviewed_feature_gaps": feature_reviews,
        "swf": {"path": "scripts/_assets/assets.swf", "fps": library.fps,
                "symbol_count": len(symbols), "kind_counts": dict(sorted(Counter(s["kind"] for s in symbols).items())),
                "bitmap_fill_shape_count": sum(bool(s.get("bitmap_fill_symbols")) for s in symbols),
                "bitmap_fill_symbol_count": len({bitmap for s in symbols for bitmap in s.get("bitmap_fill_symbols", [])}),
                "symbols": symbols, "placements_with_render_features": placements,
                "filter_type_tag_counts": dict(sorted(Counter(f["type"] for p in placements for f in p.get("filters", [])).items())),
                "blend_mode_tag_counts": dict(sorted(Counter(p["blend_mode"] for p in placements if "blend_mode" in p).items())),
                "unresolved_sprite_placement_ids": unknown_edges},
        "morphshape_audit": {"symbols": morphs,
                             "source_export_count": inventory.get("morphshapes", {}).get("files", 0),
                             "source_ratio_placement_count": sum("ratio" in p for p in placements),
                             "status": "Converter gap fixed in this task: Scene.leaf loads morphshapes/ for SWF46/84, freeze_morph resolves source ratio, UIScene propagates placement ratio, and SWF bounds include both endpoints. See tools/tests/test_morph_shapes.py. Regenerated effects/UI/map art can include these shapes; moving map scenery still uses a static pose, not a general runtime morph interpreter."},
        "interpretation": "Catalog ancestry is potential all-frame dependency, NOT converted coverage or runtime usage. A missing runtime feature can still have every shape inside Menu's declared symbol graph. Unmapped script does NOT imply missing behavior: dependencies, generated wrappers and alternate implementations need review.",
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", type=Path, default=ROOT / "artifacts/source-coverage.json")
    args = parser.parse_args()
    report = build_report()
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf8")
    print(json.dumps({"report": str(args.report), "files": report["source_file_count"],
                      "scripts": report["script_count"], "symbols": report["swf"]["symbol_count"],
                      "morphshapes": len(report["morphshape_audit"]["symbols"]),
                      "source_unchanged": report["source_integrity_baseline_matches"],
                      "unresolved_timeline_symbols": report["swf"]["unresolved_sprite_placement_ids"]}))


if __name__ == "__main__":
    main()
