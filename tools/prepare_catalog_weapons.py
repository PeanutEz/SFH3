"""Original gun catalog and per-family original arm poses from Stats_Guns.

The complete catalog carries source IDs, exact stats declarations, all base gun
art, audio and family-selected arm animation. Callback clip visibility is read
from the decompiled arm source; no alternate weapon is substituted.
"""
from asset_layout import asset_path, asset_ref
import copy
import argparse
import io
import math
import re
import prepare_assets as p
from prepare_missions import LiteralReader
from prepare_weapons import copy_sound

FAMILIES=['pistol','smg','knife','rifle','pistol2','sniper','shotgun','heavy','rocket','thrower','rifle']
VARIANTS={'TAC 45':'Tac45','P99':'P99','Honey Badger':'HoneyBadger','XM8A1':'Xm8a1','AK12':'Ak12','FAL OSW':'FalOsw','Knife':'Knife','Katana':'Katana','Vector':'Vector','BM9':'Bm9','Intervention':'Intervention','R870':'R870','MK48':'Mk48','SMAWG':'Smawg','Panzer':'Panzer','MK32':'Mk32','Tesla':'Tesla','Flame Thrower':'FlameThrower','Ion Cannon':'IonCannon'}
RELOAD_SOUNDS={'pistol':'S_PistolReload','magnum':'S_PistolReload','magnum2':'S_Magnum2Reload','pistol2':'S_MpistolBReload','smg2':'S_MpistolBReload','rifle':'S_RifleReload','smg':'S_SMGReload','top':'S_SMGReload','bottom':'S_SMGReload','shotgun':'S_ShotgunReload','judgement':'S_ShotgunReload','sbullpup':'S_ShotgunBReload','heavy':'S_HeavyReload','sniper':'S_SniperReload','rocket':'S_RocketReload','launcher':'S_RocketReload','bullpup':'S_BulpupReload','hbullpup':'S_BulpupBReload'}

def reload_sound(family):
    cls=RELOAD_SOUNDS.get(family)
    return copy_sound(cls,f'reload_{family}.mp3') if cls else asset_ref('reload.mp3')

def catalog():
    text=(p.SOURCE/'scripts/Stats_Guns.as').read_text(encoding='utf8').split('public static function addItem(',1)[0]
    result=[]
    for m in re.finditer(r'\baddItem\(',text):
        r=LiteralReader(text[m.end():]);args=r.sequence(')')
        if args[0]>=11 and args[1] not in ('Betsy','Shuriken'):continue
        result.append(args)
    return result

def events(sid):
    path=next(path for path in (p.SOURCE/'scripts').rglob('*.as') if f'symbol="symbol{sid}"' in path.read_text(encoding='utf8'))
    text=path.read_text(encoding='utf8');result={}
    for m in re.finditer(r'internal function frame(\d+)\(\).*?\{(.*?)\n      }',text,re.S):
        result[int(m[1])]=m[2]
    return result

def clip(sid,family,kind,callbacks):
    labels=p.frames(sid)[1];name=family+('_'+kind if kind!='idle' else '')
    matches=[i for i,l in enumerate(labels) if l['name']==name]
    if not matches:return [p.named_frame(sid,family)]
    i=matches[0];start=labels[i]['frame']
    if kind=='idle':return [start]
    ending='doneShoot' if kind.startswith('fire') else 'doneReload'
    stop=next((f for f,code in sorted(callbacks.items()) if f>=start and ending in code),None)
    if stop is None:stop=labels[i+1]['frame']-1 if i+1<len(labels) else len(p.frames(sid)[0])
    return list(range(start,stop+1))

def main():
    # Gun icons complete first, so application can consume the catalog while
    # the larger arm atlases are being regenerated.
    parser=argparse.ArgumentParser();parser.add_argument('--weapon',action='append');options=parser.parse_args()
    source=catalog()
    if options.weapon:source=[args for args in source if args[1] in options.weapon]
    guns=[];front_events=events(1965);back_events=events(928)
    for args in source:
        typ,name=args[:2];extra=args[16]
        stem=re.sub('[^a-z0-9]','',name.lower());frame=p.named_frame(844,name)
        texture=f'{stem}_gun.png';content=p.Scene(weapon=name).render(844,frame,skin=True)
        box=p.bounds(844,frame);scale=min(120/(box[1]-box[0]),56/(box[3]-box[2]))
        pivot=[64-scale*(box[0]+box[1])/2,32-scale*(box[2]+box[3])/2]
        icon=p.element('g',transform=f'translate({pivot[0]} {pivot[1]}) scale({scale})');icon.append(content)
        p.raster(p.svg_canvas(128,64,icon),asset_path(texture))
        sound=args[13].get('source_identifier') if isinstance(args[13],dict) else None
        shot=copy_sound(sound,f'{stem}_shot.mp3') if sound else asset_ref('shot.mp3')
        family=FAMILIES[typ] if typ<len(FAMILIES) else extra['frameIdle']
        guns.append({'id':name,'weapon_id':VARIANTS.get(name,name),'texture':asset_ref(texture),'width':128,'height':64,'pivot':pivot,'icon_scale':scale,'source_symbol':844,'source_frame':frame,'family':family,'type':typ,'stats':{'damage':args[5],'clip_size':args[6],'range':args[7],'aim':args[8],'fire_type':args[9],'rps':args[10],'cost_mod':args[4]},'extra':extra,'sounds':{'shot':shot,'reload':reload_sound(extra.get('frameReload',family))}})
    existing=p.json.loads((asset_path('guns.json')).read_text())['guns'] if options.weapon and (asset_path('guns.json')).exists() else []
    p.dump(asset_path('guns.json'),{'schema_version':1,'guns':[g for g in existing if g['id'] not in {x['id'] for x in guns}]+guns})
    print('Catalog guns',len(guns),flush=True)
    records=p.json.loads((asset_path('weapons.json')).read_text())['weapons'] if options.weapon and (asset_path('weapons.json')).exists() else []
    records=[r for r in records if r['source_id'] not in {a[1] for a in source}]
    for args,gun in zip(source,guns):
        typ,name=args[:2];extra=args[16];family=FAMILIES[typ] if typ<len(FAMILIES) else extra['frameIdle']
        stem=re.sub('[^a-z0-9]','',name.lower())
        fs={kind:extra.get('frame'+kind.title(),family) for kind in ('idle','fire','reload')}
        if any(l['name']==fs['fire']+'_fire2' for l in p.frames(1965)[1]):
            # Guns.setFrame: isDual weapons alternate "<frame>_fire" and "<frame>_fire2".
            fs['fire2']=fs['fire']
        fc={kind:clip(1965,fs[kind],kind,front_events) for kind in fs}
        bc={kind:clip(928,fs[kind],kind,back_events) for kind in fs}
        count=sum(len(v) for v in fc.values());columns,cell=16,128
        front=p.Image.new('RGBA',(columns*cell,math.ceil(count/columns)*cell));back=p.Image.new('RGBA',front.size)
        anim={};index=0
        for kind,frames in fc.items():
            indices=[]
            for n,f in enumerate(frames):
                for sid,target,callback,frm in [(1965,front,front_events,f),(928,back,back_events,bc[kind][min(n,len(bc[kind])-1)])]:
                    # Visibility is driven by source callbacks, including the
                    # different back-arm frame numbering after shotgun.
                    hidden=False
                    for event_frame,code in sorted(callback.items()):
                        if event_frame>frm:break
                        if 'showGunClip(false)' in code:hidden=True
                        if 'showGunClip(true)' in code:hidden=False
                    content=p.Scene(weapon=name).render(sid,frm,skin=True,clip_hidden=hidden)
                    data=p.svg_to_png(bytestring=p.svg_canvas(cell,cell,content,offset=(32,64)))
                    target.alpha_composite(p.Image.open(io.BytesIO(data)).convert('RGBA'),((index%columns)*cell,(index//columns)*cell))
                indices.append(index);index+=1
            anim[kind]={'frames':indices,'fps':30,'source_frames':frames,'back_source_frames':bc[kind],'loop':kind=='idle'}
        descriptors={}
        for part,im in [('front',front),('back',back)]:
            filename=f'{stem}_{part}_arm_atlas.png';single=f'{stem}_{part}_arm.png';im.save(asset_path(filename));im.crop((0,0,128,128)).save(asset_path(single))
            descriptors[part+'_arm']={'texture':asset_ref(single),'atlas':asset_ref(filename),'width':128,'height':128,'cell_width':128,'cell_height':128,'columns':16,'rows':im.height//128,'pivot':[32,64]}
        records.append({'id':VARIANTS.get(name,name),'source_id':name,'family':family,**descriptors,'animations':anim,'gun':{'texture':gun['texture'],'pivot':[32,32],'embedded_in_front_arm':True,'source_symbol':844,'source_frame':gun['source_frame']},'sounds':gun['sounds'],'fidelity_notes':['Original source family front/back arm frames and weapon geometry; Engineer skin81.','Gun clip callbacks applied. Holstered guns, spare reload parts and full class arm variants are not included.']})
        p.dump(asset_path('weapons.json'),{'schema_version':1,'weapons':records,'source':'Stats_Guns and front/back source timeline callbacks','unsupported_placement_effects':sorted(p.UNSUPPORTED)})
        print('Weapon',name,count,flush=True)

if __name__=='__main__':main()
