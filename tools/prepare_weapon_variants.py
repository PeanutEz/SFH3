"""Extract real GunMC rarity frames and ItemBox presentation from source.

The Native menu images retain source registration at density3. Icon images
fit the complete source silhouette inside256x128, independently of gun size.
Broken/Prototype use the source ItemBox color transform on the base frame.
Dual (type4) icons follow ItemBox.InitGun: item frame "gun2" draws two GunMC
instances (gun2 behind gun) with the script's rotation/offsets. Blueprint
screens keep one gun, so dual variants also export a single_icon.
"""
from asset_layout import asset_path, asset_ref
import argparse
import hashlib
import io
import math
import re
import prepare_assets as p
from prepare_catalog_weapons import catalog

DENSITY=3
RARITIES=[('NORMAL',0x999999),('REFINED',0x66ff99),('FLAWLESS',0x99ccff),('CUSTOM',0xffff00),('BROKEN',0xcc9900),('PROTOTYPE',0x9999ff)]

GUN_MC=844
ITEM_CLIP=2345  # ItemBox.cont.item: labels gun / gun2 / blueprint ...
DUAL_TYPE=4

def stem(name):return re.sub('[^a-z0-9]','',name.lower())

def menu_registration(frame):
    """GunMC child reg_menu (ItemBox reads reg_menu.x/y after gotoAndStop)."""
    reg=next(c for c in p.frames(GUN_MC)[0][frame-1] if c.get('name')=='reg_menu')
    return reg['matrix'][4],reg['matrix'][5]

def dual_item_layers(frame):
    """ItemBox.InitGun for stats.type==4, in source display depth order.

    item.gotoAndStop("gun2") shows gun2 (depth1, behind) and gun (depth13).
    The script then sets gun.rotation=8, gun.x=-reg_menu.x*scaleX-15,
    gun.y=-reg_menu.y*scaleY+8, gun2.x=-reg_menu.x*scaleX+15 and
    gun2.y=-reg_menu.y*scaleY-8; gun2 keeps its authored rotation/scale.
    """
    children=p.frames(ITEM_CLIP)[0][p.named_frame(ITEM_CLIP,'gun2')-1]
    rx,ry=menu_registration(frame)
    layers=[]
    for child in children:
        if child.get('symbol')!=GUN_MC:continue
        a,b,c,d=child['matrix'][:4]
        sx,sy=math.hypot(a,b),math.hypot(c,d)
        if child.get('name')=='gun':
            r=math.radians(8)
            a,b,c,d=sx*math.cos(r),sx*math.sin(r),-sy*math.sin(r),sy*math.cos(r)
            tx,ty=-rx*sx-15,-ry*sy+8
        elif child.get('name')=='gun2':
            tx,ty=-rx*sx+15,-ry*sy-8
        else:raise ValueError(f'Unexpected ItemBox gun2 child {child}')
        layers.append({'instance':child['name'],'depth':child['depth'],'matrix':[a,b,c,d,tx,ty]})
    if [l['instance'] for l in layers]!=['gun2','gun']:raise ValueError(f'ItemBox gun2 frame changed: {layers}')
    return layers


def single_item_layers(frame):
    child=next(c for c in p.frames(ITEM_CLIP)[0][p.named_frame(ITEM_CLIP,'gun')-1]
               if c.get('name')=='gun')
    a,b,c,d=child['matrix'][:4];rx,ry=menu_registration(frame)
    sx,sy=math.hypot(a,b),math.hypot(c,d)
    return [{'instance':'gun','depth':child['depth'],'matrix':[a,b,c,d,-rx*sx,-ry*sy]}]


def item_layout(record,dual):
    return dual_item_layers(record['source_frame']) if dual else single_item_layers(record['source_frame'])

def rasterize(art,bounds):
    x0,x1,y0,y1=bounds
    left,top=math.floor(x0)-12,math.floor(y0)-12
    width,height=math.ceil(x1-left)+12,math.ceil(y1-top)+12
    data=p.svg_to_png(bytestring=p.svg_canvas(width,height,art,offset=(-left,-top)),output_width=width*DENSITY,output_height=height*DENSITY)
    image=p.Image.open(io.BytesIO(data)).convert('RGBA')
    box=image.getbbox()
    if not box:return None,None,left,top
    pad=2*DENSITY
    box=(max(0,box[0]-pad),max(0,box[1]-pad),min(image.width,box[2]+pad),min(image.height,box[3]+pad))
    return image.crop(box),box,left,top

def fit_icon(image,filename):
    icon=p.Image.new('RGBA',(256,128))
    scale=min(248/image.width,120/image.height)
    fitted=image.resize((max(1,round(image.width*scale)),max(1,round(image.height*scale))),p.Image.Resampling.LANCZOS)
    icon.alpha_composite(fitted,((256-fitted.width)//2,(128-fitted.height)//2))
    icon.save(asset_path(filename))
    return {'texture':asset_ref(filename),'width':256,'height':128}

def dual_icon(scene,frame,tint,filename):
    layers=dual_item_layers(frame)
    art=p.element('g')
    for layer in layers:
        a,b,c,d,tx,ty=layer['matrix']
        group=p.element('g',transform=f'matrix({a} {b} {c} {d} {tx} {ty})')
        group.append(scene.render(GUN_MC,frame,skin=True))
        art.append(group)
    p.apply_color(art,{'mult':tint,'add':[0,0,0,0]})
    boxes=[p.transformed_bounds(p.timeline_bounds(GUN_MC),l['matrix']) for l in layers]
    union=(min(b[0] for b in boxes),max(b[1] for b in boxes),min(b[2] for b in boxes),max(b[3] for b in boxes))
    image,_,_,_=rasterize(art,union)
    if image is None:raise ValueError(f'Empty dual gun {filename}')
    return {**fit_icon(image,filename),'composition':'ItemBox.InitGun type4 item frame gun2','source_symbol':ITEM_CLIP,'layers':layers}

def holster_gun(name,rarity):
    try:frame=p.named_frame(1362,name)+(rarity if rarity<=3 else 0)
    except StopIteration:return None
    art=p.Scene(weapon=name,rarity=rarity,include_gun_parts=True).render(1362,frame,skin=True)
    tint=[1,0.9,0.8,1] if rarity==4 else [0.9,0.9,1,1] if rarity==5 else [1,1,1,1]
    p.apply_color(art,{'mult':tint,'add':[0,0,0,0]})
    x0,x1,y0,y1=p.timeline_bounds(1362);left,top=math.floor(x0)-12,math.floor(y0)-12
    width,height=math.ceil(x1-left)+12,math.ceil(y1-top)+12
    data=p.svg_to_png(bytestring=p.svg_canvas(width,height,art,offset=(-left,-top)),output_width=width*DENSITY,output_height=height*DENSITY)
    image=p.Image.open(io.BytesIO(data)).convert('RGBA');box=image.getbbox()
    if not box:return None
    pad=2*DENSITY;box=(max(0,box[0]-pad),max(0,box[1]-pad),min(image.width,box[2]+pad),min(image.height,box[3]+pad));image=image.crop(box)
    filename=f'weapon_variants_{stem(name)}_r{rarity}_holster.png';image.save(asset_path(filename))
    return {'texture':asset_ref(filename),'width':image.width/DENSITY,'height':image.height/DENSITY,'pivot':[-left-box[0]/DENSITY,-top-box[1]/DENSITY],'density':DENSITY,'pixel_width':image.width,'pixel_height':image.height,'source_symbol':1362,'source_frame':frame}

def native_gun(name,rarity,dual=False):
    frame=p.named_frame(GUN_MC,name)+(rarity if rarity<=3 else 0)
    scene=p.Scene(weapon=name,rarity=rarity,include_gun_parts=True)
    art=scene.render(GUN_MC,frame,skin=True)
    tint=[1,0.9,0.8,1] if rarity==4 else [0.9,0.9,1,1] if rarity==5 else [1,1,1,1]
    p.apply_color(art,{'mult':tint,'add':[0,0,0,0]})
    # All source gun frames fit this union. Generous padding excludes clipped
    # registration artefacts while retaining source nested clip/part geometry.
    image,box,left,top=rasterize(art,p.timeline_bounds(GUN_MC))
    if image is None:raise ValueError(f'Empty source gun {name} rarity{rarity}')
    native=f'weapon_variants_{stem(name)}_r{rarity}_native.png'
    image.save(asset_path(native))
    pivot=[-left-box[0]/DENSITY,-top-box[1]/DENSITY]
    icon_name=f'weapon_variants_{stem(name)}_r{rarity}_icon.png'
    record={'source_frame':frame,'color_transform':tint}
    if dual:
        # ItemBox (inventory, store, loadout, GetItem, slot prize) shows both
        # guns; blueprint frames (GetItem/Menu workshop) show one GunMC.
        record['icon']=dual_icon(scene,frame,tint,icon_name)
        record['single_icon']=fit_icon(image,f'weapon_variants_{stem(name)}_r{rarity}_single_icon.png')
    else:
        record['icon']=fit_icon(image,icon_name)
    return {**record,'item_layers':item_layout(record,dual),'menu':{'texture':asset_ref(native),'width':image.width/DENSITY,'height':image.height/DENSITY,'pivot':pivot,'density':DENSITY,'pixel_width':image.width,'pixel_height':image.height},'holster':holster_gun(name,rarity)}

# ItemBox.bg (symbol2189) frames: InitGun rarity+1, InitPerk perkInfo.type+10,
# armorPerk boxes with an armorname 20.
TYPE_BACKGROUND_FRAMES=[f for f in range(10,21) if p.frames(2189)[0][f-1]]

def background_canvas():
    x0,x1,y0,y1=p.timeline_bounds(2189)
    left,top=math.floor(x0)-2,math.floor(y0)-2
    return left,top,math.ceil(x1-left)+2,math.ceil(y1-top)+2

def background_content(frame):
    """Painted rect of one bg frame inside the shared canvas, in source units."""
    left,top,_,_=background_canvas();x0,x1,y0,y1=p.bounds(2189,frame)
    return [x0-left,y0-top,x1-x0,y1-y0]

def background(rarity):
    # ItemBox.bg.gotoAndStop(rarity+1) uses its real raster/vector palette.
    art=p.Scene().render(2189,rarity+1)
    left,top,width,height=background_canvas()
    filename=f'weapon_variants_background_r{rarity}.png'
    data=p.svg_to_png(bytestring=p.svg_canvas(width,height,art,offset=(-left,-top)),output_width=width*3,output_height=height*3)
    p.Image.open(io.BytesIO(data)).save(asset_path(filename))
    return {'rarity':rarity,'name':RARITIES[rarity][0],'text_color':RARITIES[rarity][1],'texture':asset_ref(filename),'width':width,'height':height,'pivot':[-left,-top],'content':background_content(rarity+1),'source_symbol':2189,'source_frame':rarity+1}

def type_background(frame):
    """ItemBox.InitPerk bg: perk type frames 10..19 and the armor frame 20."""
    left,top,width,height=background_canvas()
    root=p.element('svg',width=width*3,height=height*3,viewBox=f'0 0 {width} {height}')
    group=p.element('g',transform=f'translate({-left} {-top})');group.append(p.Scene().render(2189,frame));root.append(group)
    filename=f'weapon_variants_background_f{frame}.png';p.raster(p.ET.tostring(root),asset_path(filename))
    role={'armor':True} if frame==20 else {'perk_type':frame-10}
    return {'frame':frame,**role,'texture':asset_ref(filename),'width':width,'height':height,'pivot':[-left,-top],'content':background_content(frame),'source_symbol':2189,'source_frame':frame}

def stars(count):
    art=p.Scene().render(2195,count+1)
    width,height=54,13
    filename=f'weapon_variants_stars_{count}.png'
    data=p.svg_to_png(bytestring=p.svg_canvas(width,height,art,offset=(2,2)),output_width=width*3,output_height=height*3)
    p.Image.open(io.BytesIO(data)).save(asset_path(filename))
    return {'count':count,'texture':asset_ref(filename),'width':width,'height':height,'pivot':[2,2],'source_symbol':2195,'source_frame':count+1}

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--weapon',action='append')
    parser.add_argument('--item-layout-only',action='store_true',help='Refresh source ItemBox matrices in an existing complete catalog')
    options=parser.parse_args()
    if options.item_layout_only:
        out=asset_path('weapon_variants.json');catalogue=p.json.loads(out.read_text(encoding='utf8'))
        families={w['id']:w['type'] for w in catalogue['weapons']}
        for record in catalogue['variants']:
            record['item_layers']=item_layout(record,families[record['id']]==DUAL_TYPE)
        p.dump(out,catalogue)
        print('ItemBox source layouts',len(catalogue['variants']),flush=True)
        return
    source=catalog();max_impact={kind:max(a[5] for a in source if a[0]==kind) for kind in {a[0] for a in source}}
    selected=[a for a in source if not options.weapon or a[1] in options.weapon]
    weapons=[];variants=[]
    for args in selected:
        typ,name,display,custom=args[:4]
        weapons.append({'id':name,'name':display or name,'custom_name':custom or display or name,'type':typ,'damage':args[5],'clip_size':args[6],'range':args[7],'accuracy':args[8],'rps':args[10],'extra':args[16] if len(args)>16 else {},'description':args[17] if len(args)>17 else '', 'perfect':args[18] if len(args)>18 else {},'perfect_description':args[19] if len(args)>19 else '', 'maximum_family_impact':max_impact[typ]})
        for rarity in range(6):variants.append({'id':name,'rarity':rarity,**native_gun(name,rarity,typ==DUAL_TYPE)})
        print('Weapon variants',name,flush=True)
    out=asset_path('weapon_variants.json')
    if options.weapon and out.exists():
        old=p.json.loads(out.read_text(encoding='utf8'))
        # Replace in place so a partial rebuild keeps the source catalog order.
        fresh={w['id']:w for w in weapons};fresh_variants={(v['id'],v['rarity']):v for v in variants}
        weapons=[fresh.pop(w['id'],w) for w in old['weapons']]+list(fresh.values())
        variants=[fresh_variants.pop((v['id'],v['rarity']),v) for v in old['variants']]+list(fresh_variants.values())
    source_hash=hashlib.sha256((p.SOURCE/'scripts/Stats_Guns.as').read_bytes()).hexdigest()
    p.dump(out,{'schema_version':1,'source':'GunInfo.setStats/Stats_Guns.setGunInfoStats/ItemBox.InitGun','stats_source_sha256':source_hash,'weapons':weapons,'variants':variants,'backgrounds':[background(r) for r in range(6)],'type_backgrounds':[type_background(f) for f in TYPE_BACKGROUND_FRAMES],'stars':[stars(n) for n in range(6)],'notes':['Rarity0..3 select original source frames;4/5 use original base frame and source color transform.','Native gun menu dimensions/pivots are source coordinates at density3; icon textures have a uniform2:1 canvas.','Complete gun silhouette includes source clip/part frames; source files are read-only.','Dual (type4) icon follows ItemBox.InitGun item frame gun2: gun2 behind, gun rotated8 and offset (-15,+8), gun2 offset (+15,-8); single_icon keeps one GunMC for blueprint frames.']})
    print('Weapon rarity catalog',len(weapons),'weapons',len(variants),'variants',flush=True)

if __name__=='__main__':main()
