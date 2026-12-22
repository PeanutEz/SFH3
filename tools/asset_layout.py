"""Source-like layout for converted assets; never writes to SFH3_datas.

Run `python tools/asset_layout.py` to migrate an existing flat output tree.
Run with --check to verify classification and every declared asset reference.
"""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "derived"
CATEGORIES = ("fonts", "frames", "images", "morphshapes", "movies", "scripts",
              "shapes", "sounds", "sprites", "symbolClass", "texts")
INDEX = PurePosixPath("symbolClass/asset-layout.json")
SCREEN_IDS = set("heroes heroesinv workshopinv inventory missions store workshop deploy "
                 "options optionstut medals tips credits title hud pause end postgame custom "
                 "custom_code deploy_picker early_missions early_heroes early_deploy "
                 "early_deploy_picker recruit_modal new_class_modal".split())


def relative_path(name):
    """Return a canonical relative POSIX path, accepting old or organized names."""
    text = str(name).replace("\\", "/")
    if text.startswith("derived/"):
        text = text[len("derived/"):]
    path = PurePosixPath(text)
    if path.is_absolute() or not path.parts or ".." in path.parts or ":" in text:
        raise ValueError(f"Unsafe asset name: {name}")
    if len(path.parts) > 1:
        if path.parts[0] not in CATEGORIES:
            raise ValueError(f"Unknown asset category: {name}")
        return path
    filename = path.name
    suffix = path.suffix.lower()
    category = {".json": "scripts", ".svg": "shapes", ".ttf": "fonts",
                ".otf": "fonts", ".mp3": "sounds", ".wav": "sounds",
                ".txt": "texts", ".md": "texts", ".csv": "symbolClass",
                ".swf": "movies", ".jpg": "images", ".jpeg": "images"}.get(suffix)
    if suffix == ".png":
        stem = path.stem
        if (stem.startswith("ui_") and stem[3:] in SCREEN_IDS
                or stem.startswith(("ui_menu_tutorial_", "ui_hud_tut"))):
            category = "frames"
        elif ("_atlas" in stem or "_arm" in stem
              or stem == "head" or stem.startswith(("head_", "character_", "menu_actors_",
                  "gameplay_actors_", "effect_", "objective_", "ragdoll_", "cinematic_credit_",
                  "ui_store_keeper_", "ui_hud_flag_", "ui_slot_machine_", "ui_slot_reel_"))
              or stem.startswith("weapon_variants_") and stem.endswith(("_native", "_holster"))):
            category = "sprites"
        else:
            category = "images"
    if category is None:
        raise ValueError(f"Unsupported asset type: {name}")
    return PurePosixPath(category) / filename


def asset_ref(name):
    return "derived/" + relative_path(name).as_posix()


def asset_path(name):
    path = OUT / relative_path(name)
    path.parent.mkdir(parents=True, exist_ok=True)
    return path


def normalize_references(value):
    """Rewrite only asset-root-relative references; preserve source provenance."""
    if isinstance(value, dict):
        result = {}
        for key, child in value.items():
            normalized = normalize_references(key)
            if normalized in result:
                raise ValueError(f"Colliding normalized asset key: {key}")
            result[normalized] = normalize_references(child)
        return result
    if isinstance(value, list):
        return [normalize_references(child) for child in value]
    if isinstance(value, str) and value.startswith("derived/") and "\n" not in value:
        return asset_ref(value)
    return value


def _write_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False), encoding="utf8")


def _files(output):
    return sorted(path for path in output.rglob("*") if path.is_file())


def write_index(output=OUT):
    """Write a stable old-name lookup without duplicating any media bytes."""
    output = Path(output).resolve()
    for category in CATEGORIES:
        (output / category).mkdir(parents=True, exist_ok=True)
    guide = output / "texts" / "README.md"
    guide.write_text(
        "# Converted asset layout\n\n"
        "Category names follow SFH3_datas. The source export stays unchanged.\n\n"
        "fonts: fonts; sounds: audio; shapes: generated SVG; images: static art;\n"
        "sprites: timeline frames, actor parts and atlases; frames: screen plates;\n"
        "scripts: runtime JSON catalogs and conversion metadata; symbolClass: path index.\n"
        "morphshapes and movies have no separate converted payloads yet.\n\n"
        "Use symbolClass/asset-layout.json to look up former flat names.\n"
        "Regenerate with python tools/prepare_assets.py. Validate with\n"
        "python tools/asset_layout.py --check. Details: docs/11-asset-layout.md.\n",
        encoding="utf8")
    paths = [p.relative_to(output).as_posix() for p in _files(output)
             if p.relative_to(output).as_posix() != INDEX.as_posix()]
    data = {"schema_version": 1, "source_root": "SFH3_datas",
            "asset_root": "assets", "layout_root": "derived",
            "categories": list(CATEGORIES), "file_count": len(paths),
            "counts": dict(sorted(Counter(p.split("/")[0] for p in paths).items())),
            "paths": {"derived/" + PurePosixPath(p).name: "derived/" + p for p in paths}}
    if len(data["paths"]) != len(paths):
        raise ValueError("Duplicate basenames cannot be indexed as former flat assets")
    _write_json(output / INDEX, data)
    return data


def migrate(output=OUT):
    """Preflight every move, then reorganize an existing converted tree in place."""
    output = Path(output).resolve()
    if not output.is_dir():
        raise ValueError(f"Missing converted asset directory: {output}")
    plan = []
    destinations = set()
    for path in _files(output):
        relative = path.relative_to(output)
        target = output / relative_path(relative.as_posix())
        if not target.resolve().is_relative_to(output):
            raise ValueError(f"Asset target escapes output: {target}")
        if target in destinations or target != path and target.exists():
            raise ValueError(f"Asset destination already exists: {target}")
        destinations.add(target)
        plan.append((path, target))
    # Parse and normalize before moving anything, so malformed catalogs fail early.
    rewrites = {}
    for source, target in plan:
        if source.suffix == ".json" and target.relative_to(output) != INDEX:
            data = json.loads(source.read_text(encoding="utf8"))
            if source.name != "asset-cache.json":
                normalized = normalize_references(data)
                if normalized != data:
                    rewrites[target] = normalized
    # Map hashes depend on other catalogs. Reject dangling/unsafe manifest
    # entries while every original file is still in place.
    maps_target = output / relative_path("maps.json")
    sources = {target: source for source, target in plan}
    if maps_target in sources:
        maps = rewrites.get(maps_target)
        if maps is None:
            maps = json.loads(sources[maps_target].read_text(encoding="utf8"))
        for entry in maps["maps"]:
            ref = entry["manifest"]
            relative = relative_path(ref)
            target = (output / relative).resolve()
            if not ref.startswith("derived/") or target not in sources:
                raise ValueError(f"Missing or unsafe map manifest: {ref}")
    for source, target in plan:
        if source != target:
            target.parent.mkdir(parents=True, exist_ok=True)
            source.rename(target)
    for path, data in rewrites.items():
        _write_json(path, data)
    maps_path = output / relative_path("maps.json")
    if maps_path.exists():
        maps = json.loads(maps_path.read_text(encoding="utf8"))
        changed = False
        for entry in maps["maps"]:
            if "manifest_sha256" in entry:
                relative = PurePosixPath(entry["manifest"]).relative_to("derived")
                entry["manifest_sha256"] = hashlib.sha256((output / relative).read_bytes()).hexdigest()
                changed = True
        if changed:
            _write_json(maps_path, maps)
    result = write_index(output)
    result = {"moved": sum(source != target for source, target in plan),
              "rewritten_catalogs": len(rewrites), "counts": result["counts"]}
    return result


def check_layout(output=OUT):
    output = Path(output).resolve()
    errors = []
    references = set()
    if not output.is_dir():
        return {"files": 0, "references": 0, "errors": [f"Missing asset directory: {output}"]}

    def walk(value):
        if isinstance(value, dict):
            for key, child in value.items():
                walk(key)
                walk(child)
        elif isinstance(value, list):
            for child in value:
                walk(child)
        elif isinstance(value, str) and value.startswith("derived/") and "\n" not in value:
            references.add(value)

    for path in _files(output):
        relative = path.relative_to(output).as_posix()
        if len(PurePosixPath(relative).parts) == 1:
            errors.append(f"Unorganized root file: {relative}")
        elif relative != INDEX.as_posix():
            try:
                if relative_path(path.name).as_posix() != relative:
                    errors.append(f"Incorrect asset category: {relative}")
            except ValueError as error:
                errors.append(str(error))
        if path.suffix == ".json" and relative != INDEX.as_posix() and path.name != "asset-cache.json":
            walk(json.loads(path.read_text(encoding="utf8")))
    for ref in sorted(references):
        try:
            relative = PurePosixPath(ref).relative_to("derived")
            path = (output / relative).resolve()
            if not path.is_relative_to(output) or not path.is_file():
                errors.append(f"Missing or unsafe reference: {ref}")
            if asset_ref(ref) != ref:
                errors.append(f"Legacy flat reference: {ref}")
        except ValueError:
            errors.append(f"Invalid reference: {ref}")
    return {"files": len(_files(output)), "references": len(references), "errors": errors}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    if not args.check:
        print(json.dumps(migrate(), ensure_ascii=False))
    result = check_layout()
    print(json.dumps(result, ensure_ascii=False))
    if result["errors"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
