"""Validate the generated Factory slice; read-only except an optional JSON report.

python tools/validate_assets.py [--report artifacts/asset-validation.json]
Requires the same local Pillow installation as prepare_assets.py.
"""
from __future__ import annotations
from asset_layout import asset_ref

import argparse
import hashlib
import json
import math
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
sys.path.insert(0, str(ROOT / ".tools" / "python"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    errors = []
    checks = []
    resolved = set()

    def check(condition, message):
        (checks if condition else errors).append(message)

    def resource(relative):
        path = (ASSETS / relative).resolve()
        check(path.is_relative_to(ASSETS.resolve()), f"Asset path remains inside assets: {relative}")
        check(path.is_file(), f"Asset exists: {relative}")
        resolved.add(path)
        return path

    def dimensions(relative):
        path = resource(relative)
        header = path.read_bytes()[:24]
        check(header[:8] == b"\x89PNG\r\n\x1a\n", f"Valid PNG signature: {relative}")
        return struct.unpack_from(">II", header, 16)

    factory = json.loads((ASSETS / asset_ref('factory.json')).read_text(encoding="utf-8"))
    character = json.loads((ASSETS / asset_ref('character.json')).read_text(encoding="utf-8"))
    support = json.loads((ASSETS / asset_ref('support.json')).read_text(encoding="utf-8"))
    report = json.loads((ASSETS / asset_ref('conversion-report.json')).read_text(encoding="utf-8"))
    check(factory["id"] == "factory", "Map identity is Factory")
    shape = (factory["width"], factory["height"])
    check(dimensions(factory["visual"]) == shape, "Map visual matches world dimensions")
    check(dimensions(factory["mask"]) == shape, "RGBA mask matches world dimensions")
    check(factory["source"]["symbol"] == 3454 and factory["source"]["frame"] == 3,
          "Factory points to Arena symbol3454 frame3")
    source = ROOT / "SFH3_datas/scripts/_assets/assets.swf"
    check(hashlib.sha256(source.read_bytes()).hexdigest() == report["source_swf_sha256"],
          "Converted assets match the current source SWF hash")
    waypoints = factory["waypoints"]
    ids = {w["id"] for w in waypoints}
    check(len(ids) == len(waypoints), "Waypoint IDs are unique")
    check(len(factory["spawns"]) >= 4, "Map has enough original spawn nodes for the slice")
    for group in (factory["spawns"], waypoints, factory["actions"], factory["pickups"]):
        for node in group:
            check(all(math.isfinite(node[k]) for k in ("x", "y")),
                  f"Finite position: {node['instance_name']}")
            if "connectors" in node:
                check(set(node["connectors"]) <= ids, f"Connectors resolve: {node['instance_name']}")
            if group is factory["spawns"]:
                check(node["id"] in ids, f"Spawn waypoint resolves: {node['instance_name']}")
    atlas_size = dimensions(character["atlas"])
    check(atlas_size == (character["columns"] * character["cell_width"],
                         character["rows"] * character["cell_height"]), "Body atlas grid matches manifest")
    capacity = character["columns"] * character["rows"]
    for label, clip in character["animations"].items():
        check(bool(clip["frames"]) and all(0 <= f < capacity for f in clip["frames"]),
              f"Body frame indices resolve: {label}")
    frames = character["frames"]
    check(all(f["index"] == i for i, f in enumerate(frames)), "Pose anchors use contiguous runtime frame IDs")
    check(len(frames) == report["character_frames"], "Pose count matches conversion report")
    for part in ("head", "front_arm", "back_arm"):
        info = character[part]
        check(dimensions(info["texture"]) == (info["width"], info["height"]), f"Part texture dimensions: {part}")
        if "atlas" in info:
            check(dimensions(info["atlas"]) == (info["columns"] * info["cell_width"],
                                                info["rows"] * info["cell_height"]), f"Part atlas grid: {part}")
    resource(character["gun"]["texture"])
    resource(support["font"])
    for path in support["sounds"].values():
        resource(path)
    sounds = json.loads((ASSETS / asset_ref('sounds.json')).read_text(encoding="utf8"))
    for sound in sounds["sounds"]:
        path = resource(sound["path"])
        original = ROOT / "SFH3_datas" / sound["source"]
        check(hashlib.sha256(path.read_bytes()).hexdigest() == sound["sha256"] == hashlib.sha256(original.read_bytes()).hexdigest(),
              f"Original sound bytes and source hash: {sound['id']}")
    def walk_resources(value):
        if isinstance(value, dict):
            for key, child in value.items():
                walk_resources(key)
                walk_resources(child)
        elif isinstance(value, list):
            for child in value:
                walk_resources(child)
        elif isinstance(value, str) and value.startswith("derived/"):
            resource(value)
    for manifest in (factory, character, support):
        walk_resources(manifest)
    catalog = json.loads((ASSETS / asset_ref('maps.json')).read_text(encoding="utf8"))
    expected_order = ["factory", "street", "canyon", "caves", "forest", "cavesb", "cqc", "frigate", "construction", "junkyard", "temple", "volcano", "gorge"]
    check([entry["id"] for entry in catalog["maps"]] == expected_order, "Catalog preserves all 13 source maps in mapOrder")
    map_results = []
    map_effects = {}
    for entry in catalog["maps"]:
        manifest = json.loads(resource(entry["manifest"]).read_text(encoding="utf8"))
        label = entry["id"]
        check(manifest["id"] == label, f"Catalog manifest identity: {label}")
        shape = (manifest["width"], manifest["height"])
        check(dimensions(manifest["visual"]) == shape, f"Map visual dimensions: {label}")
        check(dimensions(manifest["mask"]) == shape, f"Map mask dimensions: {label}")
        ids = {node["id"] for node in manifest["waypoints"]}
        check(len(ids) == len(manifest["waypoints"]), f"Unique map waypoint IDs: {label}")
        check(len(manifest["spawns"]) >= 4, f"Original spawn nodes exist: {label}")
        for key in ("spawns", "waypoints", "actions", "pickups", "ctf_flags", "holdpoints"):
            for node in manifest[key]:
                check(all(math.isfinite(node[k]) for k in ("x", "y")), f"Finite map node: {label}/{node['instance_name']}")
                if "connectors" in node:
                    check(set(node["connectors"]) <= ids, f"Map graph connectors resolve: {label}/{node['instance_name']}")
        check({node["team"] for node in manifest["ctf_flags"]} == {1, 2}, f"Both source CTF flags exist: {label}")
        check(bool(manifest["holdpoints"]), f"Source domination points exist: {label}")
        walk_resources(manifest)
        map_results.append({"id": label, "dimensions": shape, "spawns": len(manifest["spawns"]), "waypoints": len(ids), "flags": len(manifest["ctf_flags"]), "holdpoints": len(manifest["holdpoints"])})
        if manifest.get("unsupported_placement_effects"):
            map_effects[label] = manifest["unsupported_placement_effects"]
    missions = json.loads(resource(asset_ref('missions.json')).read_text(encoding="utf8"))
    check(len(missions["missions"]) == 60, "All 60 original mission/challenge records are retained")
    check((missions["mission_count"], missions["challenge_count"]) == (48, 12), "Original mission/challenge counts match")
    for mission in missions["missions"]:
        check(mission["map"] in expected_order, f"Mission map resolves: {mission['id']}")
        check(mission["score"] > 0 and mission["team1"] > 0 and mission["team2"] > 0, f"Mission score/team sizes resolve: {mission['id']}")
    weapons = json.loads(resource(asset_ref('weapons.json')).read_text(encoding="utf8"))
    check(len(weapons['weapons']) == 57, 'All55 source gun variants and2 streak weapons exist')
    for weapon in weapons["weapons"]:
        for part in ("front_arm", "back_arm"):
            info = weapon[part]
            check(dimensions(info["atlas"]) == (info["columns"] * info["cell_width"], info["rows"] * info["cell_height"]), f"Weapon arm atlas dimensions: {weapon['id']}/{part}")
            for clip in weapon["animations"].values():
                check(bool(clip["frames"]) and max(clip["frames"]) < info["columns"] * info["rows"], f"Weapon animation fits atlas: {weapon['id']}/{part}")
        walk_resources(weapon)
    characters=json.loads(resource(asset_ref('characters.json')).read_text())
    check(len(characters['characters'])>=8,'All eight original classes exist')
    for entry in characters['characters']:
        manifest=json.loads(resource(entry['manifest']).read_text())
        check(dimensions(manifest['atlas'])==(manifest['columns']*manifest['cell_width'],manifest['rows']*manifest['cell_height']),f"Class atlas dimensions: {entry['id']}")
        walk_resources(manifest)
    ui=json.loads(resource(asset_ref('ui.json')).read_text())
    feedback=json.loads(resource(asset_ref('hud_feedback.json')).read_text())
    for fill in feedback['score_fills']:
        check(dimensions(fill['atlas'])==(fill['cell_width']*fill['columns'],
              fill['cell_height']*math.ceil(fill['frames']/fill['columns'])),
              f"Masked source score atlas dimensions: {fill['id']}")
        check(fill['source_mask']==3588 and fill['maximum_local_width']==130,
              f"Source score clipping and maximum width: {fill['id']}")
    for effect in feedback['effects']:
        check(dimensions(effect['atlas'])==(effect['cell_width'],effect['cell_height']),
              f"Original HUD feedback bitmap: {effect['id']}")
    screen_ids={screen['id'] for screen in ui['screens']}
    for button in ui.get('hover_buttons',[]):
        check(button['screen'] in screen_ids and len(button['hit_rect'])==4
              and all(math.isfinite(v) for v in button['hit_rect']+button['rect'])
              and all(v>0 for v in button['rect'][2:]),
              f"Original button state registration: {button['screen']}/{button['name']}")
        expected=tuple(round(v*button['density']) for v in button['rect'][2:])
        for state in ('over','down'):
            check(dimensions(button[state])==expected,
                  f"Original button {state} dimensions: {button['screen']}/{button['name']}")
    gameplay=json.loads(resource(asset_ref('gameplay_actors.json')).read_text())
    for symbol,frames in gameplay.get('weapon_effects',{}).items():
        check(bool(frames),f"Original embedded weapon effect frames: {symbol}")
        for frame in frames:
            check(dimensions(frame['texture'])==(frame.get('pixel_width',frame['width']),frame.get('pixel_height',frame['height'])),
                  f"Original embedded weapon effect dimensions: {symbol}")
    for screen in ui['screens']:
        expected=(screen.get('pixel_width',screen.get('width',800)),screen.get('pixel_height',screen.get('height',600)))
        check(dimensions(screen['image'])==expected,f"Original screen/piece dimensions: {screen['id']}")
    panels=json.loads(resource(asset_ref('ui_panels.json')).read_text(encoding='utf8'))
    panel_ids={screen['id'] for screen in panels['screens']}
    check({'heroes_left','heroes_right','hero_status','hero_dismiss','hero_selected_tile',
           'hero_recruit_tile','hero_default_weapon','hero_empty_mod'}<=panel_ids,
          'Heroes source panels and conditional item/tile states exist')
    for screen in panels['screens']:
        check(dimensions(screen['image'])==(screen['pixel_width'],screen['pixel_height']),
              f"Original Heroes/prompt piece dimensions: {screen['id']}")
    walk_resources(panels)
    campaign=ui['campaign']
    check(len(campaign['nodes'])==60 and len(campaign['missions'])==48,'Campaign has original48 missions plus12 challenge positions')
    check(sum(n['challenge'] for n in campaign['nodes'])==12,'Campaign preserves twelve original challenge branches')
    check(all(n['index']==i and math.isfinite(n['x']) and math.isfinite(n['y']) for i,n in enumerate(campaign['nodes'])),'Campaign coordinates and source ordering are valid')
    screen_ids={s['id'] for s in ui['screens']}
    check({'custom','custom_code','deploy_picker'}<=screen_ids,'Original custom and deploy picker state plates exist')
    for key in ('mission_dot','challenge_dot','mission_shield'):
        check(set(campaign['images'][key])<=screen_ids,f'Original dynamic campaign art resolves: {key}')
    for icon in ui['icons']:
        check(dimensions(icon['image'])==(icon['width'],icon['height']),f"Original icon dimensions: {icon['id']}")
    for piece in ui.get('bars',[])+ui.get('map_previews',[]):
        check(dimensions(piece['image'])==(piece['width'],piece['height']),f"Original dynamic UI art dimensions: {piece['id']}")
    heads=json.loads(resource(asset_ref('heads.json')).read_text())
    check(len(heads['heads'])==276,'All276 source head frames exist')
    for head in heads['heads']:
        check(dimensions(head['texture'])==(head['width'],head['height']),f"Source head dimensions: {head['frame']}")
    perks=json.loads(resource(asset_ref('perks.json')).read_text())
    check(len(perks['perks'])==109,'All109 source perk records exist')
    for perk in perks['perks']:
        if 'icon' in perk:
            check(dimensions(perk['icon'])==(perk['icon_width'],perk['icon_height']),f"Source perk icon: {perk['id']}")
    objectives=json.loads(resource(asset_ref('objectives.json')).read_text())
    check(len(objectives['ctf'])==2 and len(objectives['holdpoints'])==3,'Original objective team art exists')
    for objective in objectives['ctf']+objectives['holdpoints']:
        walk_resources(objective)
    ragdolls=json.loads(resource(asset_ref('ragdolls.json')).read_text())
    check(len(ragdolls['parts'])==14 and len(ragdolls['joints'])==13,'Original14-part corpse skeleton exists')
    for cls in ragdolls['classes']:
        walk_resources(cls)
    effects=json.loads(resource(asset_ref('effects.json')).read_text())
    for effect in effects['effects']:
        check(dimensions(effect['atlas'])==(effect['columns']*effect['cell_width'],effect['rows']*effect['cell_height']),f"Effect atlas dimensions: {effect['id']}")
    class_path=ASSETS/asset_ref('class_weapons.json')
    if class_path.exists():
        class_weapons=json.loads(resource(asset_ref('class_weapons.json')).read_text())
        check(len(class_weapons['classes'])>=8,'All eight classes have original weapon arms')
        for entry in class_weapons['classes']:
            check(len(entry['weapons'])==57,f"All57 class arm variants: {entry['id']}")
            for weapon in entry['weapons']:
                for part in ('front_arm','back_arm'):
                    info=weapon[part]
                    check(dimensions(info['atlas'])==(info['columns']*info['cell_width'],info['rows']*info['cell_height']),f"Class weapon atlas: {entry['id']}/{weapon['source_id']}/{part}")
    weapon_variants=json.loads(resource(asset_ref('weapon_variants.json')).read_text(encoding='utf8'))
    variants=weapon_variants['variants']
    check(len(variants)==57*6,'All57 source guns have six source rarity presentations')
    for variant in variants:
        for name in ('menu','holster','icon'):
            part=variant.get(name)
            if not part:continue
            actual=dimensions(part['texture'])
            expected=(part.get('pixel_width',part['width']),part.get('pixel_height',part['height']))
            check(actual==expected,f"Source rarity native/icon dimensions: {variant['id']}/{variant['rarity']}/{name}")
    menu_actors=json.loads(resource(asset_ref('menu_actors.json')).read_text(encoding='utf8'))
    check(menu_actors['source_symbol']==2090,'Menu actors use source symbol2090 rather than gameplay1970')
    check(len(menu_actors['body_parts'])==8*96*8,'Menu body catalog contains eight parts for96 costume/colorframes and8 skintones')
    for key in ('body_parts','faces','hairs','textures','roster_icons'):
        unique={part['texture']:part for part in menu_actors[key].values()}
        for texture,part in unique.items():
            check(dimensions(texture)==(part['pixel_width'],part['pixel_height']),f"Native menu part dimensions: {key}/{texture}")
    for name,pose in menu_actors['poses'].items():
        check(bool(pose['frames']),f"Source menu pose has original frames: {name}")
        for frame in pose['frames']:
            check(all(all(math.isfinite(v) for v in node['matrix']) for node in frame['nodes']),f"Finite source actor matrices: {name}/{frame['source_frame']}")
    for font in ('QTypeSquare-Book.ttf','QTypeSquare-Light.ttf','QTypeSquare-BlackMajuscles.ttf','QTypeSquare-Medium.ttf','Xoireqe.ttf'):
        check(resource(asset_ref(font)).stat().st_size>1000,f"Original menu font exists: {font}")
    pickups = json.loads(resource(asset_ref('pickups.json')).read_text(encoding="utf8"))
    check({p["id"] for p in pickups["pickups"]} == {"health", "healthbig", "armor", "armorbig", "ammo", "ammobig"}, "Six source pickup glyphs exist")
    for pickup in pickups["pickups"]:
        check(dimensions(pickup["texture"]) == (pickup["width"], pickup["height"]), f"Pickup texture dimensions: {pickup['id']}")
        check(pickup["source_symbol"] == 3055 and pickup["hover_offset_y"] == -30, f"Pickup source contract: {pickup['id']}")
        walk_resources(pickup)
    cinematics = json.loads(resource(asset_ref('cinematics.json')).read_text(encoding="utf8"))
    check(cinematics["source_bg"] == 3899 and cinematics["source_top"] == 3807,
          "Cinematics preserve original background/top symbols")
    check(cinematics["fps"] == 30 and cinematics["intro"] == [1, 10] and cinematics["ending"] == [11, 19],
          "Cinematics retain source30fps and intro/ending frame windows")
    check([scene["frame"] for scene in cinematics["scenes"]] == list(range(1, 21)),
          "All twenty original cinematic background poses exist")
    for scene in cinematics["scenes"]:
        for presentation in (scene, scene["words"]):
            check(dimensions(presentation["image"]) == tuple(round(value*2) for value in presentation["bounds"][2:]),
                  f"Original cinematic image dimensions: {presentation['image']}")
        check(scene["duration"] > 0 and 0 <= scene["fade_at"] <= scene["duration"],
              f"Cinematic duration/fade window: {scene['frame']}")
        check(all(math.isfinite(value) for key in ("camera_start", "camera_end") for value in scene[key]),
              f"Finite original cinematic camera matrices: {scene['frame']}")
    scene_pieces = cinematics.get("scene_pieces", [])
    for piece in scene_pieces:
        check(dimensions(piece["image"]) == tuple(round(value*2) for value in piece["bounds"][2:]),
              f"Original nested cinematic image dimensions: {piece['image']}")
    for timeline in cinematics.get("scene_timelines", {}).values():
        check(bool(timeline["frames"]) and timeline["behavior"] in ("loop", "stop", "blood"),
              f"Nested cinematic timeline behavior: {timeline['symbol']}")
        for frame in timeline["frames"]:
            check(all(0 <= node["piece"] < len(scene_pieces) and len(node["matrix"]) == 6
                      and all(math.isfinite(value) for value in node["matrix"]) for node in frame),
                  "Nested cinematic frame pieces/matrices resolve")
    credits = cinematics["credits"]
    check(len(credits["frames"]) == credits["stop_frame"] == 1821,
          "Credits retain all1821 source timeline frames and final stop")
    for piece in credits["pieces"]:
        check(dimensions(piece["image"]) == tuple(round(value*2) for value in piece["bounds"][2:]),
              f"Original credit piece dimensions: {piece['image']}")
    for frame in credits["frames"]:
        check(all(0 <= node["piece"] < len(credits["pieces"]) and len(node["matrix"]) == 6
                  and all(math.isfinite(value) for value in node["matrix"]) for node in frame),
              "Credit frame pieces/matrices resolve")
    walk_resources(cinematics)
    slots = json.loads(resource(asset_ref('slots.json')).read_text(encoding="utf8"))
    check(slots["fps"] == 30 and len(slots["screens"]) == 50,
          "Slot machine has source30fps, twenty plates, nine icons, seventeen reel poses and four GetItem states")
    check(sorted(screen["source_frame"] for screen in slots["screens"] if screen["source_symbol"] == 2742) == list(range(1, 21)),
          "All twenty source slot-machine plate frames exist")
    check(sorted(screen["source_frame"] for screen in slots["screens"] if screen["source_symbol"] == 2738) == list(range(1, 18)),
          "All seventeen original startup/spin reel frames exist")
    check({screen["id"] for screen in slots["screens"] if screen["source_symbol"] == 2736} ==
          {"slot_icon_"+label for label in ("poop", "money", "armor", "attach", "gun", "star", "sky", "sfh", "feast")},
          "Slot reel glyphs retain all nine original symbol labels")
    for screen in slots["screens"]:
        density = screen.get("density", 1)
        check(dimensions(screen["image"]) == (screen.get("pixel_width", math.ceil(screen["width"]*density)), screen.get("pixel_height", math.ceil(screen["height"]*density))),
              f"Original slot image dimensions: {screen['id']}")
    walk_resources(slots)
    itembox=json.loads((ASSETS/asset_ref('itembox.json')).read_text(encoding='utf8'))
    check(itembox['source_symbol']==2380 and len(itembox['frames'])==47,
          'ItemBox retains all47 source timeline frames')
    check(len(itembox['variants'])==342 and len(itembox['heroes'])==13,
          'ItemBox retains every weapon variant and Heroes placement')
    for name,part in itembox['parts'].items():
        check(dimensions(part['texture'])==(part['width']*2,part['height']*2),f'ItemBox part dimensions: {name}')
    walk_resources(itembox)
    from PIL import Image
    with Image.open(ASSETS / factory["mask"]) as mask:
        check(mask.mode == "RGBA", "Collision mask retains RGBA channels")
        colors = mask.getcolors(mask.width * mask.height)
        opaque = {color[:3] for _, color in colors if color[3] == 255}
        check((255, 0, 0) in opaque, "Original red collision geometry is retained")
        check((255, 255, 255) in opaque, "Original snow surface RGB is retained")
        check(any(color[3] == 0 for _, color in colors), "Mask contains transparent traversable space")
    result = {
        "status": "pass" if not errors else "fail",
        "checks_passed": len(checks), "errors": errors,
        "source_swf_sha256": report["source_swf_sha256"],
        "world_dimensions": [factory["width"], factory["height"]], "spawns": len(factory["spawns"]),
        "waypoints": len(waypoints), "action_zones": len(factory["actions"]),
        "body_frames": len(frames), "resolved_resources": len(resolved),
        "known_visual_deviations": report.get("unsupported_placement_effects", []),
        "maps": map_results, "map_visual_deviations": map_effects,
        "mission_records": len(missions["missions"]), "weapon_variants": len(weapons["weapons"]),
        "pickup_variants": len(pickups["pickups"]),
        "menu_actor_parts":len(menu_actors['body_parts']),"rarity_presentations":len(variants),
        "cinematic_scenes":len(cinematics['scenes']),"credit_timeline_frames":len(credits['frames']),
        "slot_presentations":len(slots['screens']),
        "evidence": "Generated metadata and raw asset validation, not observed Flash runtime parity.",
    }
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result, indent=2))
    return bool(errors)


if __name__ == "__main__":
    raise SystemExit(main())
