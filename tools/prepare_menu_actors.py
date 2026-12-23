"""Extract source Menu actor2090 parts, source poses, cosmetics and roster heads.

No game/runtime code executes Python. Textures retain local source coordinates;
all pose matrices are copied verbatim from the read-only SWF display lists.
"""
from asset_layout import asset_path, asset_ref
import argparse
import copy
import hashlib
import json
import math
import os
from concurrent.futures import ThreadPoolExecutor
from functools import lru_cache

import prepare_assets as p

ACTOR = 2090
DENSITY = 3
CLASSES = [('med',1),('eli',21),('gun',41),('nin',61),('eng',81),('sni',101),('jug',121),('mer',141)]
BODY_SYMBOLS = {'arm':357,'forearm':479,'hand':588,'shin':1080,'leg':1361,'foot':1189,'body':1545,'waist':1714}
POSES = {'hire':(63,102),'hire_akimbo':(254,285),'idle':(4,61),'idle_post':(4,61),'levelup':(103,132),'injured':(133,191),'idle_akimbo':(194,252),'tired':(286,344),'idle_undermount':(346,404),'critical':(406,464),'idle_launcher':(466,524)}
FONT_FILES = {'20_QTypeSquare-Book.ttf':'QTypeSquare-Book.ttf','2053_Xoireqe.ttf':'Xoireqe.ttf','2350_QTypeSquare-Light.ttf':'QTypeSquare-Light.ttf','23_QTypeSquare-BlackMajuscles.ttf':'QTypeSquare-BlackMajuscles.ttf','16_QTypeSquare-Medium.ttf':'QTypeSquare-Medium.ttf'}


# File names hash the vector art, so a change to the drawing step alone needs
# SFH_REDRAW_PARTS=1 to replace images that already exist.
REDRAW = bool(os.environ.get('SFH_REDRAW_PARTS'))
PENDING = {}


def queue_part(path, svg):
    if path not in PENDING and (REDRAW or not path.exists()):
        PENDING[path] = svg


def draw_pending():
    """Draw the queued part images; every caller of part_record ends with this."""
    jobs = [(svg, path) for path, svg in PENDING.items() if svg is not None]
    with ThreadPoolExecutor(max(1, (os.cpu_count() or 2) // 2)) as pool:
        for _ in pool.map(lambda job: p.raster_seamless(*job), jobs):
            pass
    PENDING.update((path, None) for path in list(PENDING))
    print('Drew', len(jobs), 'part images', flush=True)


def merge_bounds(boxes):
    if not boxes:return (0.,0.,0.,0.)
    return min(b[0] for b in boxes),max(b[1] for b in boxes),min(b[2] for b in boxes),max(b[3] for b in boxes)


@lru_cache(None)
def local_bounds(sid,frame=1,skin=1,face=1,hair=1,head=81,icon_class='eng',is_icon=False):
    code,_=p.LIB.definitions[sid]
    if code!=39:return p.bounds(sid)
    children=p.frames(sid)[0][min(frame,len(p.frames(sid)[0]))-1]
    boxes=[]
    for child in children:
        name=child.get('name','')
        if name in {'gun','gun2','reg_menu','reg','box','part','clip','selected','newskill','bt','txt_status'}:continue
        csid=child['symbol'];selected=1
        if name=='skin':selected=skin
        elif name=='face':selected=face
        elif name=='hair':selected=hair
        elif name=='head':selected=head
        elif name=='mc_class':selected=p.named_frame(csid,icon_class)
        if csid not in p.LIB.definitions:continue
        b=local_bounds(csid,selected,skin,face,hair,head,icon_class,is_icon)
        boxes.append(p.transformed_bounds(b,child['matrix']))
    return merge_bounds(boxes)


class MenuScene(p.Scene):
    def __init__(self,head=81,icon_class='eng',**kwargs):
        super().__init__(**kwargs);self.head_frame=head;self.icon_class=icon_class
    def render(self,sid,frame=1,**kwargs):
        if sid==1923:frame=self.head_frame
        if sid==2034:frame=p.named_frame(sid,self.icon_class)
        return super().render(sid,frame,**kwargs)
    def leaf(self,sid,color):
        node=super().leaf(sid,color)
        if sid==2060:
            # CairoSVG evaluates SVG masks as luminance, while Flash's green
            # vector clip uses alpha only. Preserve coverage using white.
            p.apply_color(node,{'mult':[0,0,0,1],'add':[255,255,255,0]})
            for child in node.iter():
                if child.get('fill','none')!='none':child.set('fill-opacity','1')
        return node


def part_record(sid,frame=1,skin=1,face=1,hair=1,head=81,icon_class='eng',skip=(),omit_radial=False):
    scene=MenuScene(head=head,icon_class=icon_class,skin_tone=skin,face=face,hair=hair,skin_frame=head,skip_names={'gun','gun2','part','clip','selected','newskill','bt','txt_status',*skip})
    content=scene.render(sid,frame,skin=True)
    if omit_radial:p.hide_radial_fills(content)
    box=local_bounds(sid,frame,skin,face,hair,head,icon_class)
    x0=math.floor(box[0]-1);y0=math.floor(box[2]-1)
    width=max(1,math.ceil(box[1]+1)-x0);height=max(1,math.ceil(box[3]+1)-y0)
    svg=p.element('svg',width=width*DENSITY,height=height*DENSITY,viewBox=f'{x0} {y0} {width} {height}')
    svg.append(content);data=p.ET.tostring(svg)
    key=hashlib.sha256(data).hexdigest()[:20]
    filename=f'menu_actors_part_{key}.png'
    path=asset_path(filename)
    queue_part(path,data)
    return {'texture':asset_ref(filename),'width':width,'height':height,'pivot':[-x0,-y0],'density':DENSITY,'pixel_width':width*DENSITY,'pixel_height':height*DENSITY,'source_symbol':sid,'source_frame':frame}


def node_record(child):
    return {key:copy.deepcopy(child[key]) for key in ('name','symbol','matrix','depth','color_transform','visible') if key in child}


def complete_roster_layers(catalog):
    layers=catalog['roster_layers']
    layers['mask']=part_record(2060)
    layers['classes']={cls:part_record(2034,p.named_frame(2034,cls),icon_class=cls)
                       for cls,_ in CLASSES}
    layers['classes']['akq']=part_record(2034,p.named_frame(2034,'akq'),icon_class='akq')


def complete_poses(catalog):
    for name,(start,end) in POSES.items():
        frames=[]
        for index in range(start,end+1):
            nodes=[]
            for child in p.frames(ACTOR)[0][index-1]:
                if name in ('idle_post','levelup') and child.get('name') in ('gun','gun2'):continue
                if child.get('name') in {'gun','gun2','head','body','waist','backArm','backForearm','backHand','backLeg','backShin','backFoot','frontArm','frontForearm','frontHand','frontLeg','frontShin','frontFoot'}:nodes.append(node_record(child))
                elif child.get('symbol')==2089:
                    record=node_record(child);record.update(name='shadow',kind='texture',part_id='2089');nodes.append(record)
            frames.append({'source_frame':index,'nodes':nodes})
        catalog['poses'][name]={'fps':30,'loop':not (name.startswith('hire') or name=='levelup'),'frames':frames}
        if name in ('idle_post','levelup'):catalog['poses'][name]['unarmed']=True


def main():
    parser=argparse.ArgumentParser();parser.add_argument('--quick',action='store_true',help='Only default skin1 plus exact Wesley skin2; all source geometry remains represented')
    args=parser.parse_args();p.OUT.mkdir(parents=True,exist_ok=True)
    for source,destination in FONT_FILES.items():p.shutil.copyfile(p.SOURCE/'fonts'/source,asset_path(destination))
    body_frames=[base+costume+color for _,base in CLASSES for costume in (0,10) for color in range(6)]
    catalog={'schema_version':1,'source_symbol':ACTOR,'density':DENSITY,'source_fps':30,'body_parts':{},'heads':{},'faces':{},'hairs':{},'textures':{},'poses':{},'holsters':{},'roster_icons':{},'classes':[{'id':cls,'body_frames':[base,base+10]} for cls,base in CLASSES],
        'status_rules':[{'min':301,'label':'','pose':'weapon.frameMenu','color':'#00ff66'},{'min':201,'label':'TIRED','pose':'injured','color':'#ffcc33'},{'min':101,'label':'INJURED','pose':'tired','color':'#ff6600'},{'min':0,'label':'CRITICAL','pose':'critical','color':'#ff3300'}],
        'fidelity_notes':['Menu actor symbol2090, not gameplay UnitMC1970. Pose transforms and source display depths are retained.','Textures are vector rasterized at density3; width/height/pivot are SOURCE units, pixel_width/pixel_height describe the PNG.','Head nodes are composited in depth order; face and hair selectors remain separate so saved face/skin/hair combinations work without baking every combination.','body_parts keys are SYMBOL:BODYFRAME:SKIN. Body frame already includes color offset. Primary gun/gun2 and nested secondary holsters use weapon_variants.json native art.']}
    catalog['textures']['2089']=part_record(2089)
    catalog['roster_layers']={'source_symbol':2076,'mask_bounds':[-19.3,19.6,-19.95,19.95],
        'backgrounds':{str(status):part_record([2059,2072,2073,2074][status-1]) for status in range(1,5)},
        'head_matrix':[1.473358154296875,0,0,1.473358154296875,-6.2,11.25],
        'class_matrix':[1.25677490234375,0,0,1.25677490234375,-11.2,11.35],
        'source_width':39.9,'source_height':39.85}
    complete_roster_layers(catalog)
    guns=json.loads((asset_path('guns.json')).read_text(encoding='utf8'))['guns']
    catalog['weapon_rules']={gun['id']:{'pose':gun.get('extra',{}).get('frameMenu',{4:'idle_akimbo',7:'idle_undermount',8:'idle_launcher'}.get(gun['type'],'idle')),
        'secondary_slot':'frontLeg' if gun.get('extra',{}).get('unequip','legup1' if gun['type'] in (0,2,4) else 'body')=='legup1' else gun.get('extra',{}).get('unequip','body')}
        for gun in guns}
    complete_poses(catalog)
    for frame in body_frames:
        skins=(1,2) if args.quick and frame==83 else (1,) if args.quick else range(1,9)
        for sid in BODY_SYMBOLS.values():
            for skin in skins:catalog['body_parts'][f'{sid}:{frame}:{skin}']=part_record(sid,frame,skin=skin,head=frame)
        for slot,sid in [('body',1545),('frontLeg',1361),('backLeg',1361)]:
            children=p.frames(sid)[0][frame-1];first_static=min(c['depth'] for c in children if c.get('name')!='gun')
            catalog['holsters'][f'{frame}:{slot}']=[dict(node_record(c),draw_before_parent=c['depth']<first_static) for c in children if c.get('name')=='gun']
        nodes=[]
        for child in p.frames(1923)[0][frame-1]:
            record=node_record(child);sid=child['symbol'];name=child.get('name','')
            if name=='face':
                record['kind']='face'
                for face in range(1,4):
                    for skin in range(1,9):catalog['faces'][f'{sid}:{face}:{skin}']=part_record(sid,face,skin=skin,face=face,head=frame)
            elif name=='hair':
                record['kind']='hair'
                for hair in range(1,len(p.frames(sid)[0])+1):catalog['hairs'][f'{sid}:{hair}']=part_record(sid,hair,head=frame)
            else:
                record['kind']='texture';record['part_id']=str(sid)
                catalog['textures'][str(sid)]=part_record(sid,head=frame)
            nodes.append(record)
        catalog['heads'][str(frame)]=nodes
        cls=next(cls for cls,base in CLASSES if base<=frame<=base+15)
        for status_frame in range(1,5):
            catalog['roster_icons'][f'{frame}:{status_frame}']=part_record(2076,status_frame,head=frame,icon_class=cls)
        if frame==83:
            for status_frame in range(1,5):catalog['roster_icons'][f'Wesley:{status_frame}']=part_record(2076,status_frame,head=83,skin=2,face=3,hair=13,icon_class='eng')
        p.dump(asset_path('menu_actors.json'),catalog)
        print('MENU costume frame',frame,flush=True)
    draw_pending()
    p.dump(asset_path('menu_actors.json'),catalog)
    print('MENU actor extraction complete',len(catalog['body_parts']),'body records',len(catalog['roster_icons']),'roster icons',flush=True)

if __name__=='__main__':main()
