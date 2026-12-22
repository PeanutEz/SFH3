"""Alternate isDual fire clips ("<frame>_fire2") through resvg.

Guns.setFrame plays "<frame>_fire2" on every other shot of an isDual weapon
(melee stab after the slash, the second dual pistol). Re-runs
prepare_catalog_weapons.main() for the weapons whose fire frame has a
"_fire2" label, with cairosvg replaced by the `sfh_tools rasterize` helper,
then adds the `fire2` display lists to gameplay_actors.json exactly as
prepare_gameplay_actors.main() builds every clip.
"""
import sys, types, json, subprocess, tempfile
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
helper = root / "target" / "debug" / "sfh_tools.exe"


def svg2png(bytestring, write_to=None):
    with tempfile.TemporaryDirectory() as tmp:
        svg, png = Path(tmp) / "in.svg", Path(tmp) / "out.png"
        svg.write_bytes(bytestring)
        subprocess.run([str(helper), "rasterize", str(svg), str(png)], check=True, capture_output=True)
        data = png.read_bytes()
    if write_to:
        Path(write_to).write_bytes(data)
    return data


cairo = types.ModuleType("cairosvg")
cairo.svg2png = svg2png
sys.modules["cairosvg"] = cairo
import prepare_assets as p
import prepare_catalog_weapons as w
import prepare_gameplay_actors as g
from asset_layout import asset_path, write_index

labels = {l["name"] for l in p.frames(1965)[1]}
names = []
for args in w.catalog():
    extra = args[16]
    family = w.FAMILIES[args[0]] if args[0] < len(w.FAMILIES) else extra["frameIdle"]
    if extra.get("frameFire", family) + "_fire2" in labels:
        names.append(args[1])
def ids(catalog, key, field):
    return [r[field] for r in json.loads(asset_path(catalog).read_text(encoding="utf8"))[key]]


order = {"weapons.json": ids("weapons.json", "weapons", "source_id"), "guns.json": ids("guns.json", "guns", "id")}
sys.argv = [sys.argv[0]] + [x for name in names for x in ("--weapon", name)]
w.main()
# --weapon appends the refreshed records; keep the full-run catalog order.
for catalog, key, field in [("weapons.json", "weapons", "source_id"), ("guns.json", "guns", "id")]:
    data = json.loads(asset_path(catalog).read_text(encoding="utf8"))
    by_id = {r[field]: r for r in data[key]}
    data[key] = [by_id[i] for i in order[catalog]]
    p.dump(asset_path(catalog), data)

weapons = {r["source_id"]: r for r in json.loads(asset_path("weapons.json").read_text(encoding="utf8"))["weapons"]}
# prepare_class_weapons.convert_class: the Engineer entry is weapons.json itself.
classes = json.loads(asset_path("class_weapons.json").read_text(encoding="utf8"))
for entry in classes["classes"]:
    if entry["id"] == "eng":
        entry["weapons"] = list(weapons.values())
p.dump(asset_path("class_weapons.json"), classes)
path = asset_path("gameplay_actors.json")
actors = json.loads(path.read_text(encoding="utf8"))
for name in names:
    clip = weapons[name]["animations"]["fire2"]
    frames = []
    for index in range(len(clip["frames"])):
        front = clip["source_frames"][min(index, len(clip["source_frames"]) - 1)]
        back_source = clip.get("back_source_frames", clip["source_frames"])
        back = back_source[min(index, len(back_source) - 1)]
        frames.append({"front": g.nodes(1965, front), "back": g.nodes(928, back), "hidden_clip": g.hidden_clip(1965, front)})
    actors["weapons"][name]["fire2"] = frames
p.dump(path, actors)
write_index()
print(len(names), "fire2 weapons:", ", ".join(names))
