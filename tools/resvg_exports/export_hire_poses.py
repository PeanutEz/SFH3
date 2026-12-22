"""Add the Menu actor hire/hire_akimbo poses to menu_actors.json.

Poses only reference existing body-part textures, so nothing is rasterized;
the node records come from prepare_menu_actors exactly as main() builds them.
"""
import json, sys, types
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_menu_actors as m
from asset_layout import asset_path

path = asset_path("menu_actors.json")
catalog = json.loads(path.read_text(encoding="utf8"))
for name in ("hire", "hire_akimbo"):
    start, end = m.POSES[name]
    frames = []
    for index in range(start, end + 1):
        nodes = []
        for child in m.p.frames(m.ACTOR)[0][index - 1]:
            if child.get("name") in {"gun", "gun2", "head", "body", "waist", "backArm", "backForearm", "backHand", "backLeg", "backShin", "backFoot", "frontArm", "frontForearm", "frontHand", "frontLeg", "frontShin", "frontFoot"}:
                nodes.append(m.node_record(child))
            elif child.get("symbol") == 2089:
                record = m.node_record(child)
                record.update(name="shadow", kind="texture", part_id="2089")
                nodes.append(record)
        frames.append({"source_frame": index, "nodes": nodes})
    catalog["poses"][name] = {"fps": 30, "loop": False, "frames": frames}
    print(name, len(frames))
m.p.dump(path, catalog)
