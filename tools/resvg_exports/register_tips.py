"""Add the Menu `tips` screen record to ui.json, matching prepare_ui.main()."""
import sys, types, json
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
import prepare_ui as u
from asset_layout import asset_ref
frame = {l["name"]: l["frame"] for l in p.frames(2913)[1]}["tips"]
record = {"id": "tips", "image": asset_ref("ui_tips.png"), **u.PLATE_META,
          "source_symbol": 2913, "source_frame": frame,
          "nodes": u.UIScene("tips").nodes(2913, frame)}
path = root / "assets/derived/scripts/ui.json"
data = json.loads(path.read_text(encoding="utf8"))
screens = [s for s in data["screens"] if s["id"] != "tips"]
at = next(i for i, s in enumerate(screens) if s["id"] == "credits")
screens.insert(at, record)
data["screens"] = screens
path.write_text(json.dumps(data, indent=2, ensure_ascii=False), encoding="utf8")
print(record["image"], frame, len(record["nodes"]))
