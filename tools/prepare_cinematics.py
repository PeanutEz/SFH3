"""Extract CutsceneBg/CutsceneTop and the complete original credits timeline.

This reads the preserved SWF/export only. Camera marks and timing flags are
metadata, not visible art. Run: python tools/prepare_cinematics.py
"""
from __future__ import annotations
from asset_layout import asset_path, asset_ref, normalize_references

import copy
import html
import json
import math
import re
from html.parser import HTMLParser

import prepare_assets as p
import prepare_ui as ui
from PIL import ImageDraw, ImageFont


class Paragraphs(HTMLParser):
    def __init__(self):
        super().__init__()
        self.lines = []
        self.current = ''

    def handle_data(self, data):
        self.current += data

    def handle_endtag(self, tag):
        if tag.lower() == 'p':
            self.lines.append(self.current)
            self.current = ''


def dialogue(sid):
    """SWF initial HTML retains paragraph breaks lost by the plain text export."""
    payload = p.LIB.definitions[sid][1]
    start = payload.find(b'<p ')
    if start >= 0:
        parser = Paragraphs()
        parser.feed(payload[start:].rstrip(b'\0').decode('utf-8'))
        return '\n'.join(parser.lines)
    return html.unescape(ui.text_info(sid)[1]['text'])


class CinematicScene(ui.UIScene):
    def __init__(self, part):
        super().__init__('cinematic')
        self.part = part

    def children(self, sid, frame):
        # Do not apply menu visibility or substitutions to cinematic symbols.
        code, _ = p.LIB.definitions[sid]
        children = copy.deepcopy(ui.button(sid) if code in (7, 34) else p.frames(sid)[0][frame - 1])
        for child in children:
            name = child.get('name', '')
            child['_skip'] = sid == 3899 and bool(name)
            if sid == 3807:
                child['_skip'] = name in ('black', 'skip', 'txt_word')
            # CreditsMC_86 selects sponsor identities using the same source
            # Logo_LogoBox symbol, whose two frames are distinct sponsors.
            if sid == 3806 and name == 'logo2':
                child['_frame'] = 2
        return children


def raster(content, filename, box, density=2):
    x0, x1, y0, y1 = box
    width = max(1, math.ceil(x1 - x0))
    height = max(1, math.ceil(y1 - y0))
    root = p.element('svg', width=width * density, height=height * density,
                     viewBox=f'{x0} {y0} {width} {height}')
    root.append(content)
    p.raster(p.ET.tostring(root), asset_path(filename))
    return {'image': asset_ref(filename), 'bounds': [x0, y0, width, height]}


def timings(names):
    duration = 150 + (40 if 'long1' in names else 0)
    duration += -80 if 'short0' in names else 0
    duration += 80 if 'long0' in names else 0
    intro = .04 if 'long1' in names else .05 if 'short1' in names else .4
    fade_at, fade = duration - 6, .4
    if 'long2' in names:
        duration += 60
        fade_at, fade = duration - 60, .05
    return {'duration': duration, 'fade_at': fade_at, 'fade_speed': fade, 'intro_speed': intro}


def text_plate(text, filename):
    # Cutscene.setFrame copies plain TextField.text to top.txt_word. Preserve
    # its SWF font, size, alignment and bounds with the bundled original font.
    box, info = ui.text_info(3780)
    matrix = next(c['matrix'] for c in p.frames(3807)[0][0] if c.get('name') == 'txt_word')
    density = 2
    image = p.Image.new('RGBA', (1600, 1200))
    draw = ImageDraw.Draw(image)
    fonts = list((p.SOURCE / 'fonts').glob(f"{info['font']}_*.ttf"))
    font = ImageFont.truetype(str(fonts[0]), round(info['font_size'] * density))
    width = (box[1] - box[0] - 4) * density
    lines = []
    for paragraph in text.split('\n'):
        line = ''
        for word in paragraph.split(' '):
            candidate = (line + ' ' + word).strip()
            if line and draw.textlength(candidate, font=font) > width:
                lines.append(line)
                line = word
            else:
                line = candidate
        lines.append(line)
    center = (matrix[4] + (box[0] + box[1]) * .5) * density
    top = (matrix[5] + box[2] + 2) * density
    for index, line in enumerate(lines):
        draw.text((center, top + index * (info['font_size'] + 3) * density),
                  line, font=font, fill=info['color'], anchor='mt')
    crop = image.getbbox() or (0, 0, 1, 1)
    image.crop(crop).save(asset_path(filename))
    return {'image': asset_ref(filename),
            'bounds': [crop[0] / density, crop[1] / density,
                       (crop[2] - crop[0]) / density, (crop[3] - crop[1]) / density]}


def main():
    p.OUT.mkdir(parents=True, exist_ok=True)
    scene = CinematicScene('bg')
    scenes = []
    for index, children in enumerate(p.frames(3899)[0][:20], 1):
        named = {c.get('name'): c for c in children if c.get('name')}
        art = raster(scene.render(3899, index), f'cinematic_scene_{index:02}.png', (0, 800, 0, 500))
        text = dialogue(named['txt_word']['symbol'])
        words = text_plate(text, f'cinematic_words_{index:02}.png')
        scenes.append({'frame': index, **art, 'dialogue': text, 'words': words,
                       'camera_start': named['cut1']['matrix'], 'camera_end': named['cut2']['matrix'],
                       'flags': sorted(n for n in named if n.startswith(('long', 'short'))),
                       **timings(named)})
        print('Cinematic scene', index, flush=True)

    # Only four artwork children have their own timelines. Preserve their
    # compact display lists and draw static siblings separately, so the scanner,
    # turret, blood and muzzle flash do not freeze at their first-frame pose.
    animated = {3869: 'loop', 3875: 'stop', 3881: 'blood', 3886: 'loop'}
    scene_pieces, scene_keys, timelines = [], {}, {}

    def scene_piece(symbol, ratio=0):
        key = (symbol, ratio)
        if key not in scene_keys:
            scene_keys[key] = len(scene_pieces)
            scene_pieces.append({'symbol': symbol, 'ratio': ratio,
                                 **raster(scene.render(symbol, ratio=ratio),
                                          f'cinematic_layer_{len(scene_pieces):02}.png', ui.ui_bounds(symbol))})
        return scene_keys[key]

    def placement(child):
        return {'piece': scene_piece(child['symbol'], child.get('ratio', 0)),
                'matrix': child['matrix'], 'depth': child['depth'],
                'color': child.get('color_transform', p.IDENTITY_COLOR)}

    for symbol, behavior in animated.items():
        timelines[str(symbol)] = {'symbol': symbol, 'behavior': behavior,
                                  'frames': [[placement(child) for child in frame]
                                             for frame in p.frames(symbol)[0]]}
    for index, children in enumerate(p.frames(3899)[0][:20]):
        if not any(child['symbol'] in animated for child in children):
            continue
        layers = []
        for child in children:
            if child.get('name'):
                continue
            if child['symbol'] in animated:
                layers.append({'timeline': child['symbol'], 'matrix': child['matrix'],
                               'depth': child['depth'], 'color': child.get('color_transform', p.IDENTITY_COLOR)})
            else:
                layers.append(placement(child))
        scenes[index]['layers'] = layers

    top = raster(CinematicScene('top').render(3807), 'cinematic_top.png', (0, 800, 0, 600))
    skip = raster(scene.render(2923), 'cinematic_skip.png', ui.ui_bounds(2923))
    skip['bounds'][0] += 726.85
    skip['bounds'][1] += 577.15

    # Every credits display-list frame is retained. Shared symbol textures keep
    # the 1,821-frame scroll compact, without sampling/approximating its motion.
    frames = p.frames(3806)[0]
    pieces, keys, timeline = [], {}, []
    for children in frames:
        placements = []
        for child in children:
            symbol = child['symbol']
            child_frame = 2 if child.get('name') == 'logo2' else 1
            key = (symbol, child.get('ratio', 0), child_frame)
            if key not in keys:
                keys[key] = len(pieces)
                box = ui.ui_bounds(symbol)
                pieces.append({'symbol': symbol, 'ratio': key[1], 'source_frame': child_frame,
                               **raster(scene.render(symbol, child_frame, ratio=key[1]),
                                        f'cinematic_credit_{len(pieces):02}.png', box)})
            placements.append({'piece': keys[key], 'matrix': child['matrix'], 'depth': child['depth'],
                               'color': child.get('color_transform', p.IDENTITY_COLOR)})
        timeline.append(placements)
    catalog = {
        'schema_version': 1, 'fps': 30, 'source_bg': 3899, 'source_top': 3807,
        'intro': [1, 10], 'ending': [11, 19], 'scenes': scenes, 'top': top, 'skip': skip,
        'scene_pieces': scene_pieces, 'scene_timelines': timelines,
        'credits': {'source_symbol': 3806, 'pieces': pieces, 'frames': timeline,
                    'offset': [390.4, 299.65], 'stop_frame': 1821},
        'fidelity_notes': ['Cutscene.as timings/camera and CutsceneBg.as callbacks are executed by the native cinematic player.',
                           'All original credits frames/placement transforms preserved. CreditsMC_86 frame21 Rush offset 16.4s; frame1821 stops.',
                           'Dialogue uses original SWF HTML paragraph breaks and original font; text wrapping and raster filters need Flash pixel comparison.',
                           'The four nested artwork timelines are preserved: scanner loop3869, turret stop3875, randomized blood3881, muzzle loop3886. Native source callbacks execute their cues.',
                           'Publisher logo startup sequence and animated title transitions are not extracted here.']}
    (asset_path('cinematics.json')).write_text(json.dumps(normalize_references(catalog), separators=(',', ':'), ensure_ascii=False) + '\n', encoding='utf-8')
    print('Cinematics:', len(scenes), 'scenes;', len(timeline), 'credits frames;', len(pieces), 'shared credits pieces')


if __name__ == '__main__':
    main()
