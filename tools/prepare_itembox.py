"""Export the authored ItemBox timelines, masks and original-font glyphs.

Runtime fills these display lists; no alternate card layout is introduced.
SFH3_datas remains read-only.
"""
import copy
import json
import prepare_assets as p
from PIL import ImageFont, ImageDraw
import prepare_ui as ui
import prepare_ui_panels as panels
from asset_layout import asset_path, asset_ref


class Static(ui.UIScene):
    def __init__(self):
        super().__init__('extract')

    def children(self, sid, frame):
        children = super().children(sid, frame)
        if sid == 2377:
            for c in children:
                if c.get('name'):
                    c['_skip'] = True
        if sid==2547:
            for c in children:
                if c.get('name'):c['_skip']=True
        return children


def build():
    parts = {}
    def part(key, sid, frame=1):
        box=ui.ui_bounds(sid)
        if p.LIB.definitions[sid][0] in (7,34,39):
            visible=[c for c in Static().children(sid,frame) if not c.get('_skip') and c.get('symbol') in p.LIB.definitions]
            if visible:box=panels.static_bounds(Static(),sid,frame)
        if box[1]<=box[0] or box[3]<=box[2]:box=(0,1,0,1)
        content=Static().render(sid,frame)
        if key=='mask':
            # Flash vector masks use path coverage even though shape224 has
            # a transparent fill for ordinary hit testing.
            for node in content.iter():
                if node.get('fill-opacity') is not None:node.set('fill-opacity','1')
        record = panels.raster_piece('itembox_' + key, content, box)
        parts[key] = dict(texture=record['image'], width=record['width'], height=record['height'], pivot=record['pivot'])
    for frame in range(1, 21): part(f'bg{frame}', 2189, frame)
    for frame in range(1, 7): part(f'stars{frame-1}', 2195, frame)
    for frame in range(1, 5): part(f'arrow{frame}', 2364, frame)
    for key, sid, frame in [('mask',2170,1),('selected',2379,1),('bar',2080,1),
                            ('star',2368,1),('stats1',2377,1),('stats2',2377,2),
                            ('default',2345,p.named_frame(2345,'default')),('none',2345,p.named_frame(2345,'none'))]:
        part(key,sid,frame)
    for kind in range(13): part(f'gun{kind}',2034,p.named_frame(2034,f'gun{kind}'))
    fields={}
    for frame in (1,2):
        placements_by_name={c.get('name'):c for c in p.frames(2377)[0][frame-1]}
        fields[str(frame)]=[
            dict(node, filters=placements_by_name[node['name']].get('filters', []))
            for node in ui.UIScene('extract').nodes(2377,frame)
            if node['name'].startswith('txt_')
        ]
    box, info=ui.text_info(2347)
    fields['level']=[dict(name='txt_level',x=box[0],y=box[2],width=box[1]-box[0],height=box[3]-box[2],**info)]
    # Rasterize glyphs from the supplied original fonts, with baseline offsets
    # and advances. Cards can then clip *all* text to the source vector mask.
    fonts={}
    for field in [n for group in fields.values() for n in group]:
        key=f"{field['font']}:{field['font_size']:g}";field['glyph_font']=key
        if key in fonts:continue
        font=ImageFont.truetype(str(next((p.SOURCE/'fonts').glob(f"{field['font']}_*.ttf"))),round(field['font_size']*2))
        chars=''.join(chr(i) for i in range(32,127))+'’‘–—…éèáàíóúñ'
        atlas=p.Image.new('RGBA',(512,512));draw=ImageDraw.Draw(atlas);glyphs={}
        for i,ch in enumerate(chars):
            x=(i%16)*32;y=(i//16)*48
            bbox=font.getbbox(ch,anchor='ls');w=bbox[2]-bbox[0];h=bbox[3]-bbox[1]
            draw.text((x-bbox[0],y-bbox[1]),ch,font=font,fill='white',anchor='ls')
            glyphs[ch]=dict(rect=[x,y,w,h],offset=[bbox[0]/2,bbox[1]/2],advance=font.getlength(ch)/2)
        filename='ui_itembox_font_'+key.replace(':','_')+'.png';atlas.save(asset_path(filename))
        fonts[key]=dict(texture=asset_ref(filename),size=field['font_size'],glyphs=glyphs)
    frames=[]
    for frame in p.frames(2380)[0]:
        frames.append([{k:c[k] for k in ('symbol','depth','name','matrix','clip_depth','color_transform','filters') if k in c} for c in frame])
    variants=json.loads(asset_path('weapon_variants.json').read_text())['variants']
    perks=json.loads(asset_path('perks.json').read_text())['perks']
    # Every icon gets its own authored bounds, including armor aliases.
    perk_records={}
    for perk in perks:
        for armor in (False,True):
            prefix='armor_' if armor else ''
            texture=perk.get(prefix+'icon')
            if not texture:continue
            sid=perk.get(prefix+'source_symbol',perk['source_symbol']);frame=perk.get(prefix+'source_frame',perk['source_frame'])
            key='perk_'+('_' if armor else '')+perk['id']
            part(key,sid,frame)
            perk_records[('_' if armor else '')+perk['id']]=parts[key]
    placements={}
    for sid,origin in [(2470,[0,136]),(2447,[800,136])]:
        for c in p.frames(sid)[0][0]:
            if c.get('symbol')!=2380:continue
            matrix=copy.deepcopy(c['matrix']);matrix[4]+=origin[0];matrix[5]+=origin[1]
            placements[c['name']]=matrix
    bob=[f[0]['matrix'][5] for f in p.frames(2346)[0][1:]]
    p.dump(asset_path('itembox.json'),dict(schema_version=1,source_symbol=2380,frames=frames,parts=parts,fields=fields,fonts=fonts,
        variants=variants,perks=perk_records,heroes=placements,bob=bob))
    # Footer sits above heroCont in Menu's original display list. Keep a tight
    # standalone source strip to occlude the roster below stage y=572.
    scene=ui.UIScene('heroes')
    footer=panels.raster_piece('menu_footer',scene.render(2913,p.named_frame(2913,'heroes')),(0,800,572,600))
    footer.update(id='menu_footer',nodes=[])
    catalog=json.loads(asset_path('ui_panels.json').read_text())
    infos=[]
    for frame in (1,3,5):
        scene=Static();record=panels.raster_piece(f'source_info_{frame}',scene.render(2547,frame),ui.ui_bounds(2547))
        record.update(id=f'source_info_{frame}',nodes=scene.nodes(2547,frame),source_symbol=2547,source_frame=frame)
        infos.append(record)
    record=panels.raster_piece('source_info_box',Static().render(2536),ui.ui_bounds(2536))
    record.update(id='source_info_box',nodes=[]);infos.append(record)
    changed={r['id'] for r in [footer]+infos}
    catalog['screens']=[r for r in catalog['screens'] if r['id'] not in changed]+[footer]+infos
    p.dump(asset_path('ui_panels.json'),catalog)
    print(f'ItemBox: {len(frames)} authored frames, 4 card modes, original masks, fonts and footer',flush=True)


if __name__=='__main__':build()
