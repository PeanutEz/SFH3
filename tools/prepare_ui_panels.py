"""Extract the Heroes side panels and ItemBox/GetItem pieces as source art.

Run: python tools/prepare_ui_panels.py (after prepare_ui.py).

Menu.as slides `box_left` (symbol 2470) and `box_right` (symbol 2447) in from
x=-235/1050, so prepare_ui leaves them out of the still Heroes plate. This
script rasterises their static layers (rules, headings, stat icons, ItemBox
frames) without the runtime-filled children, and keeps the panels' local
named-instance metadata (text field font/size/colour/alignment, bars, boxes).
It also exports the ItemBox idle pieces (frame 2170, `sel` 2379), the stat
bar sprite 2080 and the GetItem (symbol 2408) frames used by menu prompts.
Output: assets/derived/scripts/ui_panels.json, assets/derived/images/ui_panel_*.png.
SFH3_datas is read only.
"""
from __future__ import annotations
from asset_layout import asset_path, asset_ref
import copy
import math
import prepare_assets as p
import prepare_ui as ui

DENSITY = 2

# Runtime-filled or conditional children of each panel (Menu.as:890-979).
DYNAMIC = {
    2470: {'trait', 'flaw', 'streak', 'perk00', 'perk01', 'perk10', 'perk11', 'perk20', 'perk21',
           'traitbox', 'flawbox', 'streakbox', 'perk00box', 'perk01box', 'perk10box', 'perk11box',
           'perk20box', 'perk21box', 'newskill', 'txt_newskill', 'mc_class', 'bar',
           'col1', 'col2', 'col3', 'col4', 'col5', 'col6'},
    2447: {'primary', 'secondary', 'gun', 'armor', 'primarybox', 'secondarybox', 'gunbox',
           'armorbox', 'bt_dismiss'},
}


class PanelScene(ui.UIScene):
    def __init__(self):
        super().__init__('panel_extract')

    def children(self, sid, frame):
        children = super().children(sid, frame)
        for child in children:
            name = child.get('name', '')
            if name in DYNAMIC.get(sid, ()) or name.startswith(('bar1_', 'bar2_')):
                child['_skip'] = True
            if sid == 2408 and name in ('hitbox', 'item', 'item2'):
                child['_skip'] = True
        return children


def raster_piece(ident, content, box):
    """Rasterise `content` (local units) cropped to `box` at DENSITY."""
    x, y = math.floor(box[0]), math.floor(box[2])
    width, height = math.ceil(box[1]) - x, math.ceil(box[3]) - y
    root = p.element('svg', width=width * DENSITY, height=height * DENSITY,
                     viewBox=f'{x} {y} {width} {height}')
    root.append(content)
    filename = f'ui_panel_{ident}.png'
    p.raster(p.ET.tostring(root), asset_path(filename))
    return {'id': f'panel_{ident}', 'image': asset_ref(filename), 'width': width, 'height': height,
            'density': DENSITY, 'pixel_width': width * DENSITY, 'pixel_height': height * DENSITY,
            'pivot': [-x, -y]}


def static_bounds(scene, sid, frame=1):
    boxes = []
    for child in scene.children(sid, frame):
        if child.get('_skip') or child.get('symbol') not in p.LIB.definitions:
            continue
        b = p.transformed_bounds(ui.ui_bounds(child['symbol']), child['matrix'])
        if b[1] > b[0] and b[3] > b[2]:
            boxes.append(b)
    return (min(b[0] for b in boxes), max(b[1] for b in boxes),
            min(b[2] for b in boxes), max(b[3] for b in boxes))


def panel(ident, sid, origin):
    scene = PanelScene()
    box = static_bounds(scene, sid)
    record = raster_piece(ident, scene.render(sid), box)
    record.update({'source_symbol': sid, 'source_frame': 1, 'origin': origin,
                   'nodes': scene.nodes(sid)})
    return record


def symbol_piece(ident, sid, frame=1, state=None):
    scene = PanelScene()
    if state:
        scene.button_states[sid] = state
    content = scene.render(sid, frame)
    box = ui.ui_bounds(sid)
    record = raster_piece(ident, content, box)
    record.update({'source_symbol': sid, 'source_frame': frame, 'nodes': []})
    return record


def stage_alias(record, ident, origin):
    """Keep a tight sprite while exposing its fields in stage coordinates."""
    result=copy.deepcopy(record);result['id']=ident
    result['pivot']=[record['pivot'][i]-origin[i] for i in range(2)]
    for node in result.get('nodes',[]):
        node['x']+=origin[0];node['y']+=origin[1]
        node['matrix'][4]+=origin[0];node['matrix'][5]+=origin[1]
    return result


def heroes_pieces(left,right):
    pieces=[stage_alias(left,'heroes_left',[0,136]),stage_alias(right,'heroes_right',[800,136])]
    status=panel('heroes_status',2435,[400.8,181.8])
    pieces.append(stage_alias(status,'hero_status',[400.8,181.8]))
    dismiss=symbol_piece('heroes_dismiss_source',2446)
    pieces.append(stage_alias(dismiss,'hero_dismiss',[682.3,468.25]))
    for ident,sid,frame,box in [
        ('hero_recruit_tile',2075,1,ui.ui_bounds(2075)),
        ('hero_selected_tile',2069,1,ui.ui_bounds(2065)),
        ('hero_perk_selected',2379,1,ui.ui_bounds(2379)),
    ]:
        record=raster_piece(ident,ui.UIScene('extract').render(sid,frame),box)
        record.update(id=ident,source_symbol=sid,source_frame=frame,nodes=[])
        pieces.append(record)
    # ItemBox.cont.item carries this scale in source symbol2346. Retain it
    # rather than fitting the DEFAULT / empty-mod glyph to a new rectangle.
    scale=0.9649810791015625
    for ident,label in [('hero_default_weapon','default'),('hero_empty_mod','none')]:
        frame=p.named_frame(2345,label);content=ui.UIScene('extract').render(2345,frame)
        mat=[scale,0,0,scale,0,0];wrapper=p.element('g',transform=f'matrix({scale} 0 0 {scale} 0 0)');wrapper.append(content)
        children=p.frames(2345)[0][frame-1]
        bounds=[p.transformed_bounds(ui.ui_bounds(c['symbol']),ui.compose(mat,c['matrix']))
                for c in children if c.get('symbol') in p.LIB.definitions]
        box=(min(b[0] for b in bounds),max(b[1] for b in bounds),
             min(b[2] for b in bounds),max(b[3] for b in bounds))
        record=raster_piece(ident,wrapper,box)
        record.update(id=ident,source_symbol=2345,source_frame=frame,nodes=[])
        pieces.append(record)
    return pieces


def roster_title():
    scene=PanelScene();content=p.element('g');bounds=[]
    for child in p.frames(2473)[0][0]:
        if child['symbol'] not in (2471,2472):
            continue
        group=p.element('g',transform='matrix('+' '.join(map(str,child['matrix']))+')')
        group.append(scene.render(child['symbol']))
        content.append(group)
        bounds.append(p.transformed_bounds(ui.ui_bounds(child['symbol']),child['matrix']))
    box=(min(b[0] for b in bounds),max(b[1] for b in bounds),
         min(b[2] for b in bounds),max(b[3] for b in bounds))
    record=raster_piece('heroes_roster_title',content,box)
    record.update(source_symbol=2473,source_frame=1,nodes=[])
    return stage_alias(record,'hero_roster_title',[9.75,515])


def getitem_frame(label, frame):
    scene = PanelScene()
    filename = f'ui_panel_getitem_{label}.png'
    ui.plate_raster(scene.render(2408, frame), filename)
    return {'id': f'panel_getitem_{label}', 'image': asset_ref(filename), **ui.PLATE_META,
            'source_symbol': 2408, 'source_frame': frame, 'nodes': scene.nodes(2408, frame)}


def main():
    pieces = [
        # Menu frame 1 placements: box_left (0, 136), box_right (800, 136).
        panel('heroes_box_left', 2470, [0, 136]),
        panel('heroes_box_right', 2447, [800, 136]),
        symbol_piece('heroes_dismiss', 2446),
        symbol_piece('heroes_dismiss_over', 2446, state=2),
        symbol_piece('item_frame', 2170),
        symbol_piece('item_sel', 2379),
        symbol_piece('stat_bar', 2080),
    ]
    pieces.extend(heroes_pieces(pieces[0],pieces[1]))
    pieces.append(roster_title())
    detail_scene=PanelScene();detail_frame=2
    detail=raster_piece('heroes_perk_detail',detail_scene.render(2377,detail_frame),
                        static_bounds(detail_scene,2377,detail_frame))
    detail.update(id='hero_perk_detail',source_symbol=2377,source_frame=detail_frame,
                  nodes=detail_scene.nodes(2377,detail_frame))
    pieces.append(detail)
    # GetItem settled frames, where both answer buttons are on the display
    # list: get 2 (bt_take/bt_sell), sell 91 (bt_sellYes/No), buy 105
    # (bt_buyYes/No), build 122 (bt_build/bt_cancel). `unlock` (137) and
    # `hire` (148) are already exported by prepare_ui.
    for label, frame in (('get', 2), ('sell', 91), ('buy', 105), ('build', 122)):
        pieces.append(getitem_frame(label, frame))
    p.dump(asset_path('ui_panels.json'), {
        'schema_version': 1,
        'screens': pieces,
        'fidelity_notes': [
            'Static panel layers rendered from the SWF display list without runtime-filled children; '
            'node coordinates are local to each panel symbol.',
            'Filters and blend modes follow prepare_ui; not pixel-compared against Flash.',
        ],
    })
    print('UI panels', len(pieces), flush=True)


if __name__ == '__main__':
    main()
