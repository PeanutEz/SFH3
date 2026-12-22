"""Regenerate the bigText effects of hud_feedback.json via resvg (keeps score fills)."""
import sys, types, json
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_hud_feedback as h
from asset_layout import asset_path

path = root / "assets/derived/scripts/hud_feedback.json"
data = json.loads(path.read_text(encoding="utf8"))
data["effects"] = h.big_text_effects()
path.write_text(json.dumps(data, indent=2, ensure_ascii=False), encoding="utf8")
for e in data["effects"]:
    asset_path(Path(e["atlas"]).with_suffix(".svg").name).unlink(missing_ok=True)
print([e["id"] for e in data["effects"]])
