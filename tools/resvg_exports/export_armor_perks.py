"""Armor art for store/inventory armor boxes through resvg.

Renders prepare_perks.armor_icon() (perk clip symbol2327 frames "_"+sprite,
shown by ItemBox.as when armorPerk is set and the perk has an armorname) and
adds the armor_icon fields to the existing perks.json records, leaving the
cairo-rendered skill icons untouched. Refreshes the index afterwards.
"""
import sys, types, json
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_perks as perks
from asset_layout import write_index

path = root / "assets/derived/scripts/perks.json"
data = json.loads(path.read_text(encoding="utf8"))
sources = perks.icon_sources()
count = 0
for record in data["perks"]:
    for key in [k for k in record if k.startswith("armor_") and k != "armor_name"]:
        del record[key]
    art = perks.armor_icon(record, sources)
    record.update(art)
    count += bool(art)
path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
write_index()
print(count, "armor icons")
