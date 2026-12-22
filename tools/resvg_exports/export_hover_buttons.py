"""Re-render the hover states of tinted buttons with their placement's tint, and
the Dismiss dialog with its readable label. Extra arguments limit the screens."""
import json, sys, types
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_ui as u

catalog = json.loads(p.asset_path("ui.json").read_text(encoding="utf-8"))
hovered = set(sys.argv[2:]) or {button["screen"] for button in catalog["hover_buttons"]}
if "dismiss_modal" in hovered:
    u.plate_raster(u.OverlayScene("dismiss_modal").render(2408, 171), "ui_dismiss_modal.png")
records = u.hover_art([s for s in catalog["screens"] if s["id"] in hovered], tinted_only=True)
known = {(b["screen"], b["name"]): b for b in catalog["hover_buttons"]}
for record in records:
    old = known.get((record["screen"], record["name"]))
    print(record["screen"], record["name"], "same record" if old == record else f"record differs: {old} -> {record}")
