"""Extract original slot-machine plates and reel symbols without invented art.

Run: python tools/prepare_slots.py. The independent slots.json uses the same
screen records as ui.json, with additional source timeline/geometry evidence.
"""
from __future__ import annotations
from asset_layout import asset_path, asset_ref, normalize_references
import copy
import json
import math
import prepare_assets as p
import prepare_ui as ui


class SlotScene(ui.UIScene):
    def __init__(self):
        super().__init__('slot_extract')

    def children(self, sid, frame):
        code, _ = p.LIB.definitions[sid]
        children = copy.deepcopy(ui.button(sid) if code in (7, 34) else p.frames(sid)[0][frame - 1])
        for child in children:
            name = child.get('name', '')
            # These are runtime state or invisible input geometry. Retain the
            # source backgrounds, masks and result backing shapes at each frame.
            child['_skip'] = sid == 2742 and name in ('hitbox', 'slot1', 'slot2', 'slot3', 'txt_extra', 'txt_result')
            if sid == 2408:
                child['_skip'] = name in ('hitbox', 'item', 'txt_title')
        return children

    def blur_wrapper(self, child, rendered):
        return super().blur_wrapper(child, rendered)


def main():
    p.OUT.mkdir(parents=True, exist_ok=True)
    scene = SlotScene()
    records = []
    for frame in range(1, len(p.frames(2742)[0]) + 1):
        filename = f'ui_slot_machine_{frame:02}.png'
        ui.plate_raster(scene.render(2742, frame), filename)
        records.append({'id': 'slot_machine' if frame == 1 else f'slot_machine_{frame}',
                        'image': asset_ref(filename), **ui.PLATE_META,
                        'source_symbol': 2742, 'source_frame': frame,
                        'nodes': ui.UIScene('extract').nodes(2742, frame),
                        'class_text': {'slot_alpha': {
                            c['name']: c.get('color_transform', p.IDENTITY_COLOR)['mult'][3]
                            for c in p.frames(2742)[0][frame - 1] if c.get('name', '').startswith('txt_')},
                            'reel_end_offsets': [next(c['matrix'][5] for c in f if c.get('name') == 'icon')
                                                 for f in p.frames(2738)[0][17:25]]}})
    box = ui.ui_bounds(2736)
    width, height = math.ceil(box[1] - box[0]), math.ceil(box[3] - box[2])
    for label in p.frames(2736)[1]:
        name, frame = label['name'], label['frame']
        filename = f'ui_slot_icon_{name}.png'
        root = p.element('svg', width=width * 2, height=height * 2,
                         viewBox=f'{box[0]} {box[2]} {width} {height}')
        root.append(scene.render(2736, frame))
        p.raster(p.ET.tostring(root), asset_path(filename))
        records.append({'id': f'slot_icon_{name}', 'image': asset_ref(filename),
                        'width': width, 'height': height, 'density': 2,
                        'pivot': [-box[0], -box[2]],
                        'source_symbol': 2736, 'source_frame': frame, 'nodes': []})
    # The actual original reel strip (2737), its startup and its blur filters,
    # rather than cycling invented symbols. The source timeline jumps from
    # frame4 to a random6..16; frame17 returns to spin(frame5).
    for frame in range(1, 18):
        filename = f'ui_slot_reel_{frame:02}.png'
        x, y, width, height = -117., -88.05, 243., 188.35
        root = p.element('svg', width=math.ceil(width * 2), height=math.ceil(height * 2),
                         viewBox=f'{x} {y} {width} {height}')
        root.append(scene.render(2738, frame))
        p.raster(p.ET.tostring(root), asset_path(filename))
        records.append({'id': f'slot_reel_{frame}', 'image': asset_ref(filename),
                        'width': width, 'height': height, 'density': 2, 'pivot': [-x, -y],
                        'source_symbol': 2738, 'source_frame': frame, 'nodes': []})
    for name, frame in [('get', 2), ('full', 3), ('junk', 5), ('sell', 91)]:
        filename = f'ui_slot_prize_{name}.png'
        ui.plate_raster(scene.render(2408, frame), filename)
        records.append({'id': f'slot_prize_{name}', 'image': asset_ref(filename),
                        **ui.PLATE_META, 'source_symbol': 2408, 'source_frame': frame,
                        'nodes': ui.UIScene('extract').nodes(2408, frame)})
    catalog = {'schema_version': 1, 'fps': 30, 'screens': records,
               'source': ['scripts/SlotMachine.as', 'scripts/Menu.as', 'scripts/GetItem.as'],
               'reel_stop_ticks': [30, 35, 40], 'loss_end_tick': 70,
               'win_end_tick': 100, 'perfect_feast_end_tick': 150,
               'fidelity_notes': [
                   'All twenty source parent presentation frames, nine icon labels and seventeen startup/spin reel frames are extracted.',
                   'Native logic follows original stop/reward frames and source end-bounce offsets. Spin-loop initial frame is deterministic per paid spin.',
                   'Reel textures crop to source window extent; exact rounded-mask edges and Flash blur require visual comparison.',
                   'Result text is supplied at runtime; Flash font/filter/pixel comparison remains outstanding.']}
    (asset_path('slots.json')).write_text(json.dumps(normalize_references(catalog), indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    print(f'Slots: {len(records)} source plates/icons', flush=True)


if __name__ == '__main__':
    main()
