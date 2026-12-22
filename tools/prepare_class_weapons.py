"""All eight original class costumes with all57 weapon arm timelines.

Run after prepare_catalog_weapons.py. Three independent class conversions run
in parallel; only the parent writes the combined catalog after all finish.
"""
from asset_layout import asset_path, asset_ref
import concurrent.futures
import copy
import io
import json
import argparse
from pathlib import Path
import prepare_assets as p
from prepare_characters import CLASSES
from prepare_catalog_weapons import events

def convert_class(record):
    cls,skin,*appearance=record;skin_tone=appearance[0] if appearance else 1;weapons=json.loads((asset_path('weapons.json')).read_text())['weapons']
    if cls=='eng':return {'id':cls,'weapons':weapons}
    fe=events(1965);be=events(928)
    for number,weapon in enumerate(weapons):
        scene=p.Scene(weapon=weapon['source_id'],skin_frame=skin,skin_tone=skin_tone)
        for part,sid,callbacks in [('front',1965,fe),('back',928,be)]:
            info=weapon[part+'_arm'];width=info['columns']*128;height=info['rows']*128
            atlas=p.Image.new('RGBA',(width,height));index=0
            for clip in weapon['animations'].values():
                source=clip['source_frames'] if part=='front' else clip.get('back_source_frames',clip['source_frames'])
                for n in range(len(clip['frames'])):
                    frame=source[min(n,len(source)-1)];hidden=False
                    for event_frame,code in sorted(callbacks.items()):
                        if event_frame>frame:break
                        if 'showGunClip(false)' in code:hidden=True
                        if 'showGunClip(true)' in code:hidden=False
                    content=scene.render(sid,frame,skin=True,clip_hidden=hidden)
                    data=p.svg_to_png(bytestring=p.svg_canvas(128,128,content,offset=(32,64)))
                    atlas.alpha_composite(p.Image.open(io.BytesIO(data)).convert('RGBA'),((index%16)*128,(index//16)*128));index+=1
            original=Path(info['atlas']).stem;filename=f'{cls}_{original}.png';texture=f'{cls}_{Path(info["texture"]).name}'
            atlas.save(asset_path(filename));atlas.crop((0,0,128,128)).save(asset_path(texture))
            info.update(atlas=asset_ref(filename),texture=asset_ref(texture))
        weapon['fidelity_notes']=[f'Original {cls} costume frame{skin}, source weapon geometry and independent front/back family timelines.','Clip callbacks applied; holstered weapons and spare reload parts remain omitted.']
        if number%10==9:print('Class arms',cls,number+1,'/57',flush=True)
    result={'id':cls,'weapons':weapons};p.dump(asset_path(f'class_weapons_{cls}.json'),result)
    print('Class arms complete',cls,flush=True)
    return result

def main():
    parser=argparse.ArgumentParser();parser.add_argument('--id');parser.add_argument('--frame',type=int);parser.add_argument('--skin-tone',type=int,default=1);options=parser.parse_args()
    selected=[(options.id,options.frame,options.skin_tone)] if options.id and options.frame else CLASSES
    with concurrent.futures.ProcessPoolExecutor(max_workers=3) as pool:
        result=list(pool.map(convert_class,selected))
    if options.id:
        old=json.loads((asset_path('class_weapons.json')).read_text())['classes']
        result=[r for r in old if r['id']!=options.id]+result
    p.dump(asset_path('class_weapons.json'),{'schema_version':1,'classes':result})

if __name__=='__main__':main()
