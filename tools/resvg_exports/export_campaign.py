"""Campaign map pieces (prepare_ui.campaign_art) through resvg.

Re-renders the mission dots without the selected-dot pulse and exports the
pulse (symbol 2160, 52 frames) as mission_ring_<n>; replaces those pieces and
the `campaign` record in ui.json, then refreshes the asset index.
"""
import sys, types, json
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_ui as u
from asset_layout import write_index

pieces, campaign = u.campaign_art()
path = root / "assets/derived/scripts/ui.json"
data = json.loads(path.read_text(encoding="utf8"))
ids = {piece["id"] for piece in pieces}
old = [i for i, s in enumerate(data["screens"]) if s["id"] in ids]
at = old[0] if old else len(data["screens"])
screens = [s for s in data["screens"] if s["id"] not in ids]
screens[at:at] = p.normalize_references(pieces)
data["screens"] = screens
data["campaign"] = p.normalize_references(campaign)
path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
write_index()
print(len(pieces), "campaign pieces")
