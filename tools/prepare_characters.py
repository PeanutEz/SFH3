"""Eight source classes, original first costume, complete body source timelines."""
from asset_layout import asset_path, asset_ref
import copy
import io
import json
import argparse
import prepare_assets as p

CLASSES=[('eng',81),('eli',21),('jug',121),('mer',141),('sni',101),('nin',61),('med',1),('gun',41)]

def main():
    parser=argparse.ArgumentParser();parser.add_argument('--alternate',action='store_true');parser.add_argument('--frame',type=int);parser.add_argument('--id');parser.add_argument('--face',type=int,default=1);parser.add_argument('--skin',type=int,default=1);parser.add_argument('--hair',type=int,default=1);options=parser.parse_args()
    base=json.loads((asset_path('character.json')).read_text())
    records=json.loads((asset_path('characters.json')).read_text())['characters'] if (options.alternate or options.frame) and (asset_path('characters.json')).exists() else []
    selected=[(cls+'_'+str(skin+10),skin+10) for cls,skin in CLASSES] if options.alternate else CLASSES
    if options.frame:selected=[(options.id or f'frame_{options.frame}',options.frame)]
    selected_ids={cls for cls,_ in selected};records=[r for r in records if r['id'] not in selected_ids]
    for cls,skin in selected:
        manifest=copy.deepcopy(base)
        scene=p.Scene(skin_frame=skin,face=options.face,skin_tone=options.skin,hair=options.hair)
        filename=f'character_{cls}_atlas.png'
        if cls=='eng':
            p.shutil.copyfile(asset_path('character_atlas.png'),asset_path(filename))
        else:
            atlas=p.Image.new('RGBA',(base['columns']*base['cell_width'],base['rows']*base['cell_height']))
            for f in base['frames']:
                i=f['index'];content=scene.render(1970,f['source_frame'],skin=True,root_mode='body')
                data=p.svg_to_png(bytestring=p.svg_canvas(256,256,content,offset=base['pivot']))
                atlas.alpha_composite(p.Image.open(io.BytesIO(data)).convert('RGBA'),((i%16)*256,(i//16)*256))
            atlas.save(asset_path(filename))
        manifest['atlas']=asset_ref(filename)
        head=f'head_{cls}.png'
        p.raster(p.svg_canvas(128,128,scene.render(1923,skin,skin=True),offset=(64,64)),asset_path(head))
        manifest['head']['texture']=asset_ref(head)
        manifest['source'].update(body_frame=skin,head_frame=skin,face=options.face,skin=options.skin,hair=options.hair)
        classfile=asset_path('class_weapons.json')
        if classfile.exists():
            classdata=json.loads(classfile.read_text())['classes']
            costume=next((c for c in classdata if c['id']==cls),None) or next((c for c in classdata if c['id']==cls.split('_')[0]),None)
            if costume:
                weapon=next(w for w in costume['weapons'] if w['source_id']=='XM8A1')
                manifest['front_arm']=copy.deepcopy(weapon['front_arm']);manifest['back_arm']=copy.deepcopy(weapon['back_arm'])
                manifest['arm_animations']=copy.deepcopy(weapon['animations'])
        manifest['fidelity_notes']=[f'Original {cls} costume frame{skin}; complete original body animation placements, color1/face1/skin1/hair1.','Per-weapon arms use original first costume for the matching class. Alternate costume sleeves and individualized nested face/skin/hair are not generated.']
        p.dump(asset_path(f'character_{cls}.json'),manifest)
        portrait=p.Image.open(asset_path(filename)).convert('RGBA').crop((0,0,256,256))
        for texture,anchor,pivot in [(manifest['back_arm']['texture'],base['frames'][0]['shoulder'],(32,64)),(asset_ref(head),base['frames'][0]['head'],(64,64)),(manifest['front_arm']['texture'],base['frames'][0]['shoulder'],(32,64))]:
            im=p.Image.open(p.OUT.parent/texture).convert('RGBA')
            portrait.alpha_composite(im,(round(128+anchor[0]-pivot[0]),round(192+anchor[1]-pivot[1])))
        box=portrait.getbbox();box=(max(0,box[0]-4),max(0,box[1]-4),min(256,box[2]+4),min(256,box[3]+4))
        portrait=portrait.crop(box);portrait.save(asset_path(f'portrait_{cls}.png'))
        records.append({'id':cls,'class_id':cls.split('_')[0],'manifest':asset_ref(f'character_{cls}.json'),'portrait':asset_ref(f'portrait_{cls}.png'),'skin_frame':skin,'body_frame':skin,'color':((skin-1)%10)+1 if skin<241 else 1,'face':options.face,'skin':options.skin,'hair':options.hair,'portrait_width':portrait.width,'portrait_height':portrait.height,'portrait_pivot':[128-box[0],192-box[1]]})
        if cls=='eng_color3':
            records=[r for r in records if r['id']!='eng_83']+[dict(records[-1],id='eng_83')]
        p.dump(asset_path('characters.json'),{'schema_version':1,'characters':records})
        print('Class',cls,skin,flush=True)

if __name__=='__main__':main()
