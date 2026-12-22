"""Source Inventory category, Workshop states and blueprint art; no source writes."""
import copy
import json
import math
import re
from asset_layout import asset_path
import prepare_assets as p
import prepare_ui as ui
import prepare_ui_panels as panels
from PIL import ImageDraw,ImageChops,ImageFont


class CommerceScene(panels.PanelScene):
    def children(self,sid,frame):
        children=super().children(sid,frame)
        for child in children:
            name=child.get('name','')
            if sid==2580 and name=='mc_icon':child['_skip']=True
            if sid==2759 and name=='mc_stars':child['_skip']=True
        return children


def piece(ident,sid,frame=1,state=None):
    scene=CommerceScene()
    if state:scene.button_states[2338]=state
    composite=p.LIB.definitions[sid][0] in (7,34,39)
    box=panels.static_bounds(scene,sid,frame) if composite else ui.ui_bounds(sid)
    record=panels.raster_piece(ident,scene.render(sid,frame),box)
    record.update(id=ident,source_symbol=sid,source_frame=frame,nodes=scene.nodes(sid,frame) if composite else [])
    return record


def blueprint_pieces():
    """Menu.rhymeMereDesire: apply the source INVERT above gun and title."""
    from prepare_catalog_weapons import catalog
    guns=[a[1] for a in catalog() if a[0]<11];records=[];density=2
    for mode,label in [(1,'blueprint1'),(2,'blueprint2'),(0,'blueprint3')]:
        frame=p.named_frame(2345,label);children=p.frames(2345)[0][frame-1]
        title=next(c for c in children if c.get('name')=='txt_title')
        invert=next(c for c in children if c.get('blend_mode')==10)
        below={c['depth'] for c in children if c['depth']<invert['depth'] and c.get('name') not in ('gun','txt_title')}
        bounds=[p.transformed_bounds(ui.ui_bounds(c['symbol']),c['matrix']) for c in children if c.get('name') not in ('gun','txt_title','bt')]
        box=(math.floor(min(b[0] for b in bounds))-1,math.ceil(max(b[1] for b in bounds))+1,
             math.floor(min(b[2] for b in bounds))-1,math.ceil(max(b[3] for b in bounds))+1)
        background=ui._mission_raster(ui.MissionItemScene(depths=below).render(2345,frame),box,density)
        maskdepth={c['depth'] for c in children if c.get('clip_depth')}
        coverage=ui._mission_raster(ui.MissionItemScene(depths=maskdepth|{invert['depth']}).render(2345,frame),box,density).getchannel('A')
        field,info=ui.text_info(title['symbol'])
        font=ImageFont.truetype(str(next((p.SOURCE/'fonts').glob(f"{info['font']}_*.ttf"))),round(info['font_size']*density))
        for index,weapon in enumerate(guns):
            image=background.copy()
            if mode:
                gun=next(c for c in children if c.get('name')=='gun');gframe=p.named_frame(844,weapon)
                reg=next(c for c in p.frames(844)[0][gframe-1] if c.get('name')=='reg_menu')['matrix']
                scale=math.hypot(*gun['matrix'][:2]);art=p.Scene(weapon=weapon,include_gun_parts=True).render(844,gframe,skin=True)
                p.apply_color(art,gun.get('color_transform',p.IDENTITY_COLOR))
                group=p.element('g',transform=f'matrix({scale} 0 0 {scale} {-reg[4]*scale} {-reg[5]*scale})');group.append(art)
                layer=ui._mission_raster(group,box,density)
                layer.putalpha(ImageChops.multiply(layer.getchannel('A'),coverage));image=p.Image.alpha_composite(image,layer)
            text=p.Image.new('RGBA',image.size);draw=ImageDraw.Draw(text)
            align=info['align'];fx=field[1]-2 if align=='right' else (field[0]+field[1])/2 if align=='center' else field[0]+2
            x=(title['matrix'][4]+fx-box[0])*density
            y=(title['matrix'][5]+field[2]+2-box[2])*density
            labeltext=f'BLUEPRINT {index+1}'+ ('\nNOT FOUND' if not mode else '')
            for line_index,line in enumerate(labeltext.splitlines()):
                draw.text((x,y+line_index*(info['font_size']*density+1)),line,font=font,fill=info['color'],
                          anchor={'right':'rt','center':'mt'}.get(align,'lt'))
            text.putalpha(ImageChops.multiply(text.getchannel('A'),coverage));image=p.Image.alpha_composite(image,text)
            rgb=image.convert('RGB');image=p.Image.composite(ImageChops.invert(rgb),rgb,coverage).convert('RGBA')
            image.putalpha(background.getchannel('A'))
            # Built stamp (depth22) is above the source INVERT layer.
            upper={c['depth'] for c in children if c['depth']>invert['depth'] and c.get('name')!='bt'}
            if upper:image=p.Image.alpha_composite(image,ui._mission_raster(ui.MissionItemScene(depths=upper).render(2345,frame),box,density))
            ident=f'workshop_bp_{mode}_{index}';filename=f'ui_{ident}.png';image.save(asset_path(filename))
            records.append({'id':ident,'image':ui.asset_ref(filename),'width':box[1]-box[0],'height':box[3]-box[2],
                            'pixel_width':image.width,'pixel_height':image.height,'pivot':[-box[0],-box[2]],
                            'density':density,'source_symbol':2345,'source_frame':frame,'weapon':weapon,'nodes':[]})
    return records


def item_pieces():
    """ItemBox idle1 clips cont.item at depth12 to the authored2170 mask."""
    variants=json.loads(asset_path('weapon_variants.json').read_text())['variants']
    box=(-71.5,71.5,-40.,40.);density=2;size=(286,160);records=[];cache={}
    for variant in variants:
        part=variant['menu'];path=p.ROOT/'assets'/part['texture']
        if path not in cache:cache[path]=p.Image.open(path).convert('RGBA')
        source=cache[path];image=p.Image.new('RGBA',size)
        for layer in variant['item_layers']:
            m=ui.compose([.9649810791015625,0,0,.9649810791015625,-24.5,0],layer['matrix'])
            a,b,c,d,tx,ty=m;det=a*d-b*c
            # Dest pixels -> source local units -> native PNG pixels.
            kx=source.width/part['width'];ky=source.height/part['height']
            affine=(d/det/density*kx,-c/det/density*kx,
                    ((d*(box[0]-tx)-c*(box[2]-ty))/det+part['pivot'][0])*kx,
                    -b/det/density*ky,a/det/density*ky,
                    ((-b*(box[0]-tx)+a*(box[2]-ty))/det+part['pivot'][1])*ky)
            transformed=source.transform(size,p.Image.Transform.AFFINE,affine,resample=p.Image.Resampling.BICUBIC)
            image=p.Image.alpha_composite(image,transformed)
        stem=re.sub('[^a-z0-9]','',variant['id'].lower())
        ident=f'commerce_item_{stem}_r{variant["rarity"]}';filename=f'ui_{ident}.png';image.save(asset_path(filename))
        records.append({'id':ident,'image':ui.asset_ref(filename),'width':143,'height':80,
                        'pixel_width':286,'pixel_height':160,'density':2,'pivot':[71.5,40.],
                        'source_symbol':2380,'source_frame':1,'nodes':[]})
    return records


def main():
    catalogue=json.loads(asset_path('ui_panels.json').read_text(encoding='utf8'))
    records=[piece('inventory_category_1',2580,1),piece('inventory_category_2',2580,2),
             piece('inventory_category_over',2580,1,state=2),
             piece('workshop_bench',2745)]
    records.extend(piece(f'workshop_upgrade_{frame}',2759,frame) for frame in range(1,5))
    records.extend(blueprint_pieces())
    records.extend(item_pieces())
    changed={r['id'] for r in records}
    catalogue['screens']=[r for r in catalogue['screens'] if r['id'] not in changed]+records
    p.dump(asset_path('ui_panels.json'),catalogue)
    ui_catalog=json.loads(asset_path('ui.json').read_text(encoding='utf8'))
    for name in ('inventory','heroesInv','workshopInv','store','workshop'):
        frame=p.named_frame(2913,name);scene=ui.UIScene(name);filename=f'ui_{name.lower()}.png'
        ui.plate_raster(scene.render(2913,frame),filename)
        record={'id':name,'image':ui.asset_ref(filename),**ui.PLATE_META,'source_symbol':2913,'source_frame':frame,'nodes':scene.nodes(2913,frame)}
        ui_catalog['screens']=[r for r in ui_catalog['screens'] if r['id']!=name]+[record]
    p.dump(asset_path('ui.json'),ui_catalog)
    print('Commerce source pieces',len(records),flush=True)


if __name__=='__main__':main()
