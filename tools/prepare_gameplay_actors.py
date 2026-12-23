"""Export UnitMC/weapon display lists for runtime cosmetic composition.

The source is read only. Unlike the historical atlases, these nodes do not bake
face1/skin1/hair1 or a class's first costume into the fighting character.
"""
from asset_layout import asset_path, asset_ref
import copy
import argparse
import hashlib
import io
import json
import math
import re
from functools import lru_cache

import prepare_assets as p
import prepare_menu_actors as menu
from prepare_catalog_weapons import events


REDRAWN = set()


@lru_cache(None)
def callbacks(sid):
    return events(sid)


def nodes(sid, frame):
    return [menu.node_record(c) for c in p.frames(sid)[0][frame - 1]]


def weapon_part(sid, weapon, rarity, hidden=False):
    try:
        frame = p.named_frame(sid, weapon) + (rarity if rarity <= 3 else 0)
    except (StopIteration, ValueError):
        frame = 1
    art = p.Scene(weapon=weapon, rarity=rarity, include_gun_parts=True).render(
        sid, frame, skin=True, clip_hidden=hidden)
    tint = [1, .9, .8, 1] if rarity == 4 else [.9, .9, 1, 1] if rarity == 5 else [1, 1, 1, 1]
    p.apply_color(art, {'mult': tint, 'add': [0, 0, 0, 0]})
    x0, x1, y0, y1 = p.timeline_bounds(sid)
    left, top = math.floor(x0) - 2, math.floor(y0) - 2
    width, height = math.ceil(x1) - left + 2, math.ceil(y1) - top + 2
    svg = p.svg_canvas(width, height, art, offset=(-left, -top))
    digest = hashlib.sha256(svg).hexdigest()[:20]
    filename = f'gameplay_actors_gun_{digest}.png'
    target = asset_path(filename)
    metadata = asset_path(target.with_suffix('.json').name)
    if (menu.REDRAW and target not in REDRAWN) or not target.exists() or not metadata.exists():
        REDRAWN.add(target)
        data = p.svg_to_png(bytestring=svg, output_width=width * 3, output_height=height * 3)
        image = p.Image.open(io.BytesIO(data)).convert('RGBA')
        box = image.getbbox()
        if box:
            # Keep two raster pixels of transparent border for filtering.
            box = (max(0, box[0]-2), max(0, box[1]-2), min(image.width, box[2]+2), min(image.height, box[3]+2))
            image = image.crop(box)
        else:
            box = (0, 0, 3, 3)
            image = p.Image.new('RGBA', (3, 3))
        image.save(target)
        p.dump(metadata, {'texture': asset_ref(filename),
            'width': image.width / 3, 'height': image.height / 3,
            'pivot': [-left-box[0]/3, -top-box[1]/3]})
    return json.loads(metadata.read_text(encoding='utf8'))


def hidden_clip(sid, frame):
    hidden = False
    for at, code in sorted(callbacks(sid).items()):
        if at > frame:
            break
        if 'showGunClip(false)' in code:
            hidden = True
        if 'showGunClip(true)' in code:
            hidden = False
    return hidden


def complete_hair_selectors(result):
    # Some original hair MovieClips have12 frames while UnitInfo accepts13.
    # Flash/Scene clamps an out-of-range selector to the last source frame.
    for children in result['heads'].values():
        for node in children:
            if node.get('kind') == 'hair':
                sid = node['symbol']
                maximum = len(p.frames(sid)[0])
                for hair in range(1,14):
                    if f'{sid}:{hair}' not in result['hairs']:
                        result['hairs'][f'{sid}:{hair}'] = menu.part_record(sid,min(hair,maximum))


def complete_holsters(result):
    source = json.loads((asset_path('menu_actors.json')).read_text(encoding='utf8'))
    result['secondary_slots'] = {name:rule['secondary_slot'] for name,rule in source['weapon_rules'].items()}
    result['holsters'] = copy.deepcopy(source['holsters'])
    for frame in map(int,result['heads']):
        for slot,sid in [('body',1545),('frontLeg',1361),('backLeg',1361)]:
            children=p.frames(sid)[0][min(frame,len(p.frames(sid)[0]))-1]
            first_static=min((node['depth'] for node in children if node.get('name')!='gun'),default=0)
            result['holsters'][f'{frame}:{slot}']=[dict(menu.node_record(node),
                draw_before_parent=node['depth']<first_static) for node in children if node.get('name')=='gun']
    result['holster_parts']={}
    variants=json.loads((asset_path('weapon_variants.json')).read_text(encoding='utf8'))['variants']
    for variant in variants:
        for sid,part in [(844,variant['menu']),(1362,variant.get('holster'))]:
            if part:result['holster_parts'][f'{variant["id"]}:{variant["rarity"]}:{sid}']=part
    complete_carried_flags(result)


def complete_carried_flags(result):
    # Guns.swapGuns sets body.gun (1362) to flag1 or flag2 while carrying.
    for label in ('flag1', 'flag2'):
        frame = p.named_frame(1362, label)
        result['holster_parts'][f'{label}:0:1362'] = menu.part_record(1362, frame, skip=('reg_menu',), omit_radial=True)


def complete_rappel(result):
    # UnitMC.prepareSpawn shows these authored holders until frame58's
    # showGuns callback. The rope is a real SWF vector, not a generated line.
    result['rappel_arms'] = nodes(1924, 1)
    result['textures']['1967'] = menu.part_record(1967)


def complete_weapon_effects(result):
    # Arm timelines contain unnamed muzzle flashes, ejected shells and melee
    # trails. They are display-list children just like the named gun and hands.
    # Keep every nested frame so the runtime can advance each from placement.
    symbols = {node['symbol'] for weapon in result['weapons'].values()
               for frames in weapon.values() for frame in frames
               for node in frame['front'] + frame['back'] if not node.get('name')}
    result['weapon_effects'] = {}
    result['weapon_effect_random'] = []
    for script in (p.SOURCE/'scripts').rglob('MuzzleFlash*.as'):
        code = script.read_text(encoding='utf8')
        symbol = re.search(r'symbol="symbol(\d+)"', code)
        if symbol and 'gotoAndStop(UT.irand(1,totalFrames))' in code:
            sid = int(symbol.group(1))
            if sid in symbols:
                result['weapon_effect_random'].append(sid)
    result['weapon_effect_random'].sort()
    for sid in sorted(symbols):
        count = len(p.frames(sid)[0]) if p.LIB.definitions[sid][0] == 39 else 1
        result['weapon_effects'][str(sid)] = [menu.part_record(sid, frame)
                                            for frame in range(1, count + 1)]


def main():
    existing = json.loads((asset_path('menu_actors.json')).read_text(encoding='utf8'))
    result = {key: copy.deepcopy(existing[key]) for key in ('body_parts', 'heads', 'faces', 'hairs', 'textures')}
    result.update(schema_version=1, source_symbol=1970, body_frames=[], weapons={}, weapon_parts={})
    source = json.loads((asset_path('character.json')).read_text(encoding='utf8'))
    result['body_frames'] = [nodes(1970, f['source_frame']) for f in source['frames']]
    result['source_frames'] = [f['source_frame'] for f in source['frames']]
    # Named heroes use the original special costumes, beyond the regular
    # six-color class ranges already present in menu_actors.json.
    for frame in range(201, len(p.frames(1923)[0]) + 1):
        for sid in menu.BODY_SYMBOLS.values():
            for skin in range(1, 9):
                result['body_parts'][f'{sid}:{frame}:{skin}'] = menu.part_record(sid, frame, skin=skin, head=frame)
        children = []
        for child in p.frames(1923)[0][frame-1]:
            node = menu.node_record(child)
            sid, name = child['symbol'], child.get('name', '')
            if name == 'face':
                node['kind'] = 'face'
                for face in range(1,4):
                    for skin in range(1,9):
                        result['faces'][f'{sid}:{face}:{skin}'] = menu.part_record(sid, face, skin=skin, face=face, head=frame)
            elif name == 'hair':
                node['kind'] = 'hair'
                for hair in range(1,len(p.frames(sid)[0])+1):
                    result['hairs'][f'{sid}:{hair}'] = menu.part_record(sid,hair,head=frame)
            else:
                node.update(kind='texture',part_id=str(sid))
                result['textures'][str(sid)] = menu.part_record(sid,head=frame)
            children.append(node)
        result['heads'][str(frame)] = children
    for weapon in json.loads((asset_path('weapons.json')).read_text(encoding='utf8'))['weapons']:
        clips = {}
        symbols = set()
        for name, clip in weapon['animations'].items():
            frames = []
            for index in range(len(clip['frames'])):
                front_source = clip['source_frames']
                back_source = clip.get('back_source_frames', front_source)
                front = front_source[min(index,len(front_source)-1)]
                back = back_source[min(index,len(back_source)-1)]
                pair = {'front':nodes(1965,front), 'back':nodes(928,back), 'hidden_clip':hidden_clip(1965,front)}
                for node in pair['front'] + pair['back']:
                    if node.get('name') in ('gun','gun2','clip','part'):
                        symbols.add(node['symbol'])
                frames.append(pair)
            clips[name] = frames
        result['weapons'][weapon['source_id']] = clips
        for sid in symbols:
            for rarity in range(6):
                for hidden in (False,True) if sid == 844 else (False,):
                    key = f'{sid}:{weapon["source_id"]}:{rarity}:{int(hidden)}'
                    result['weapon_parts'][key] = weapon_part(sid,weapon['source_id'],rarity,hidden)
        print('GAMEPLAY rig',weapon['id'],flush=True)
    complete_hair_selectors(result)
    complete_holsters(result)
    complete_rappel(result)
    complete_weapon_effects(result)
    result['fidelity_notes'] = [
        'Source UnitMC1970 body display lists and independent Arm1965/928 timelines; source matrices and depths retained.',
        'Runtime selects saved body/head/color/face/skin/hair for every body, sleeve, hand and head part.',
        'Gun rarity frames and clip callbacks are preserved; source inputs are never rewritten.',
        'Unnamed weapon timeline children retain original muzzle flashes, shells and melee trails, including nested animation frames.']
    menu.draw_pending()
    p.dump(asset_path('gameplay_actors.json'),result)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--flags-only', action='store_true')
    if parser.parse_args().flags_only:
        path = asset_path('gameplay_actors.json')
        catalog = json.loads(path.read_text(encoding='utf8'))
        complete_carried_flags(catalog)
        menu.draw_pending()
        p.dump(path, catalog)
    else:
        main()
