"""AI action boxes of every map (NodeAiAction, symbol 3020) without Cairo.

python tools/resvg_exports/export_map_actions.py .
"""
import hashlib, json, sys, types
from pathlib import Path
root = Path(sys.argv.pop(1))
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
import prepare_maps
from asset_layout import write_index

catalog_path = p.asset_path("maps.json")
catalog = json.loads(catalog_path.read_text(encoding="utf8"))
for entry in catalog["maps"]:
    path = root / "assets" / entry["manifest"]
    manifest = json.loads(path.read_text(encoding="utf8"))
    arena = p.frames(3454)[0][p.named_frame(3454, entry["id"]) - 1]
    manifest["actions"] = prepare_maps.node_metadata(arena)["actions"]
    p.dump(path, manifest)
    entry["manifest_sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()
p.dump(catalog_path, catalog)
write_index()
