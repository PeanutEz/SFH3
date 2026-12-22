"""Menu.tutorial (symbol2561) plates without the hand, the sliding hand and
the waiting wheel of the GetItem popups (2390).

Renders the same pieces as prepare_ui.reference_art() and replaces their
records in ui.json, then refreshes the index.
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

pieces = [u.overlay_plate(f"menu_tutorial_{i}", 2561, i) for i in range(1, 7)] + [u.tutorial_hand_art(), u.getitem_spinner_art()]
path = root / "assets/derived/scripts/ui.json"
data = json.loads(path.read_text(encoding="utf8"))
new = {piece["id"]: piece for piece in p.normalize_references(pieces)}
data["screens"] = [new.pop(s["id"], s) for s in data["screens"]]
# A first run adds new pieces after the hand, as prepare_ui.reference_art() does.
at = next(i for i, s in enumerate(data["screens"]) if s["id"] == "tutorial_hand") + 1
data["screens"][at:at] = new.values()
path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
for piece in pieces:  # Intermediates the rasterizer leaves.
    (root / "assets/derived/shapes" / (Path(piece["image"]).stem + ".svg")).unlink(missing_ok=True)
write_index()
print(len(pieces), "pieces")
