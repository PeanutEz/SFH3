"""ItemBox perk/armor backgrounds (symbol2189 frames 10..20) through resvg.

Renders prepare_weapon_variants.type_background() for every non-empty perk
type frame plus the armor frame 20, adds the painted `content` rect to the
existing cairo rarity backgrounds, and writes both into weapon_variants.json
without touching weapons, variants or stars. Refreshes the index afterwards.
"""
import sys, types, json
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_weapon_variants as wv
from asset_layout import write_index

path = root / "assets/derived/scripts/weapon_variants.json"
data = json.loads(path.read_text(encoding="utf8"))
for record in data["backgrounds"]:
    record["content"] = wv.background_content(record["source_frame"])
data["type_backgrounds"] = p.normalize_references([wv.type_background(f) for f in wv.TYPE_BACKGROUND_FRAMES])
path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
write_index()
for svg in (root / "assets/derived/shapes").glob("weapon_variants_background_f*.svg"):
    svg.unlink()
print(len(data["type_backgrounds"]), "type backgrounds")
