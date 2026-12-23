"""Raster original BH effect timelines and separate rotating turret pieces."""
from asset_layout import asset_path, asset_ref
import io
import math
import re
import argparse
from functools import lru_cache
import prepare_assets as p
from prepare_ui import UIScene
from prepare_missions import LiteralReader


def filtered_bounds(box, filters):
    """Include four Gaussian sigmas and source offsets for each outer pass."""
    x0,x1,y0,y1=box
    for f in filters:
        if f['type'] not in (0,1,2) or f.get('inner'):
            continue
        sigma=math.sqrt(max(0,f.get('passes',1))/12)
        px,py=4*f['blur_x']*sigma,4*f['blur_y']*sigma
        dx=math.cos(f.get('angle_radians',0))*f.get('distance',0)
        dy=math.sin(f.get('angle_radians',0))*f.get('distance',0)
        x0,x1=min(x0,x0+dx-px),max(x1,x1+dx+px)
        y0,y1=min(y0,y0+dy-py),max(y1,y1+dy+py)
    return x0,x1,y0,y1


@lru_cache(None)
def artwork_bounds(sid):
    if p.LIB.definitions[sid][0]!=39:return p.bounds(sid)
    boxes=[p.transformed_bounds(filtered_bounds(artwork_bounds(c['symbol']),c.get('filters',[])),c['matrix'])
           for frame in p.frames(sid)[0] for c in frame if c.get('symbol') in p.LIB.definitions]
    return (min(b[0] for b in boxes),max(b[1] for b in boxes),min(b[2] for b in boxes),max(b[3] for b in boxes)) if boxes else (0,0,0,0)


def placement_filters(scene, placement, content):
    """Apply the BH MC filter list in encoded order after its ColorTransform.

    The generic scene handles nested artwork filters; these are the filters
    on the BH parent placement which were previously lost by extracting MC.
    One filter graph retains blur -> grayscale -> glow order. Inner glow is
    made from the blurred inverse alpha clipped to the original silhouette.
    Gaussian variance approximates Flash's box kernel; source parameters are
    retained verbatim in the catalog rather than claiming pixel equivalence.
    """
    items=placement.get('filters',[])
    if not items:return content
    scene.serial+=1
    key=f'bhplacement{scene.serial}'
    box=filtered_bounds(artwork_bounds(placement['symbol']),items)
    filt=p.element('filter',id=key,filterUnits='userSpaceOnUse',x=box[0]-2,y=box[2]-2,
                   width=box[1]-box[0]+4,height=box[3]-box[2]+4,color_interpolation_filters='sRGB')
    previous='SourceGraphic'
    for index,f in enumerate(items):
        prefix=f'pass{index}'
        output=prefix+'out'
        kind=f['type']
        if kind==6:
            values=list(f['matrix'])
            for k in (4,9,14,19):values[k]/=255
            filt.append(p.element('feColorMatrix',**{'in':previous},type='matrix',values=' '.join(map(str,values)),result=output))
        elif kind in (0,1,2):
            sigma=math.sqrt(max(0,f.get('passes',1))/12)
            if kind==1:
                filt.append(p.element('feGaussianBlur',**{'in':previous},stdDeviation=f"{f['blur_x']*sigma} {f['blur_y']*sigma}",result=output))
            else:
                alpha=prefix+'alpha'
                filt.append(p.element('feColorMatrix',**{'in':previous},type='matrix',values='0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0',result=alpha))
                mask=alpha
                if f.get('inner'):
                    mask=prefix+'inverse'
                    transfer=p.element('feComponentTransfer',**{'in':alpha},result=mask)
                    transfer.append(p.element('feFuncA',type='table',tableValues='1 0'))
                    filt.append(transfer)
                soft=prefix+'soft'
                filt.append(p.element('feGaussianBlur',**{'in':mask},stdDeviation=f"{f['blur_x']*sigma} {f['blur_y']*sigma}",result=soft))
                if kind==0:
                    filt.append(p.element('feOffset',**{'in':soft},dx=math.cos(f['angle_radians'])*f['distance'],dy=math.sin(f['angle_radians'])*f['distance'],result=soft))
                transfer=p.element('feComponentTransfer',**{'in':soft},result=soft)
                transfer.append(p.element('feFuncA',type='linear',slope=f['strength']))
                filt.append(transfer)
                red,green,blue,alpha_value=f['color_rgba']
                filt.append(p.element('feFlood',flood_color=f'#{red:02x}{green:02x}{blue:02x}',flood_opacity=alpha_value/255,result=prefix+'tint'))
                effect=prefix+'effect'
                filt.append(p.element('feComposite',**{'in':prefix+'tint'},in2=soft,operator='in',result=effect))
                if f.get('inner') or f.get('knockout'):
                    filt.append(p.element('feComposite',**{'in':effect},in2=previous,operator='in' if f.get('inner') else 'out',result=effect))
                if f.get('composite_source',True) and not f.get('knockout'):
                    merge=p.element('feMerge',result=output)
                    order=(previous,effect) if f.get('inner') else (effect,previous)
                    for source in order:merge.append(p.element('feMergeNode',**{'in':source}))
                    filt.append(merge)
                else:
                    filt.append(p.element('feComposite',**{'in':effect},in2=effect,operator='in',result=output))
        else:
            raise ValueError(f'Unsupported BH placement filter {kind}')
        previous=output
    group,defs=p.element('g'),p.element('defs')
    defs.append(filt);group.append(defs)
    filtered=p.element('g',filter=f'url(#{key})');filtered.append(content);group.append(filtered)
    return group


def effect_art(scene, placement, frame):
    content=scene.render(placement['symbol'],frame)
    p.apply_color(content,placement.get('color_transform',p.IDENTITY_COLOR))
    content=placement_filters(scene,placement,content)
    wrapper=p.element('g',transform='matrix('+' '.join(map(str,placement['matrix']))+')')
    wrapper.append(content)
    return wrapper


def weapon_effects():
    """Resolve exactly the addItem defaults, family switch, then gun extras.

    Keep hidden killstreak weapons too: turret bullets use the same effects.
    Perfection extras in this source do not override any of these fields.
    """
    text = (p.SOURCE / 'scripts/Stats_Guns.as').read_text(encoding='utf8')
    declarations, body = text.split('public static function addItem(', 1)
    before_switch, switch = body.split('switch(type)', 1)
    switch = switch.split('for(s in extra)', 1)[0]
    fields = {'effShoot': 'shoot', 'effHit': 'hit', 'effShell': 'shell'}

    def assignments(code):
        return {fields[key]: value for key, value in re.findall(
            r'item\.(effShoot|effHit|effShell)\s*=\s*"([^"]*)";', code)}

    defaults = assignments(before_switch)
    families = {int(case): assignments(code) for case, code in re.findall(
        r'case (\d+):(.*?)(?=case \d+:|\Z)', switch, re.S)}
    result = []
    for match in re.finditer(r'\baddItem\(', declarations):
        args = LiteralReader(declarations[match.end():]).sequence(')')
        extra = args[16]
        effects = {**defaults, **families.get(args[0], {})}
        effects.update({dest: extra[key] for key, dest in fields.items() if key in extra})
        result.append({'id': args[1], **effects, 'no_blood': bool(extra.get('noBlood', False))})
    return result

def rotation_counts():
    """BH frame scripts set `rotate`; setup() caches rotate-1 poses of the clip."""
    text = (p.SOURCE / 'scripts/BH.as').read_text(encoding='utf8')
    return {int(frame): max(0, int(value) - 1) for frame, value in re.findall(
        r'function frame(\d+)\(\)[^{]*\{\s*this\.rotate = (\d+);', text)}

def effect_canvas(bh_frame, placement):
    """Keep every animation pose inside a stable atlas cell and registration.

    BH.setup advances MC before measuring BitmapData dimensions. A first-pose
    bounding box is therefore not an animation envelope. Bevy needs one cell
    size for the whole clip; retain the old BH centre while padding that cell
    to contain the complete source timeline (including negative coordinates).
    """
    first = p.bounds(4189, bh_frame)
    animated = p.transformed_bounds(filtered_bounds(artwork_bounds(placement['symbol']),placement.get('filters',[])), placement['matrix'])
    left = math.floor(min(0, first[0], animated[0])) - 1
    top = math.floor(min(0, first[2], animated[2])) - 1
    right = math.ceil(max(first[1], animated[1])) + 1
    bottom = math.ceil(max(first[3], animated[3])) + 1
    width, height = right-left, bottom-top
    centre = [int(first[1]-first[0])/2, int(first[3]-first[2])/2]
    return width, height, [-left, -top], [centre[0]-left, centre[1]-top]

def piece(sid,frame,filename,skip=()):
    box=p.bounds(sid,frame);width=math.ceil(box[1]-box[0]+4);height=math.ceil(box[3]-box[2]+4)
    pivot=[2-box[0],2-box[2]]
    scene=p.Scene(skip_names=skip)
    p.raster_seamless(p.svg_canvas(width,height,scene.render(sid,frame),offset=pivot),asset_path(filename))
    return {'texture':asset_ref(filename),'width':width,'height':height,'pivot':pivot}

def turret_art():
    turrets=[]
    for name,sid in [('turret',3532),('sentry',3564)]:
        frame=p.named_frame(sid,'idle');head=next(c for c in p.frames(sid)[0][frame-1] if c.get('name')=='head')
        base=piece(sid,frame,f'{name}_base.png',skip=('head','mc_hp','txt_level','txt_name'))
        top=piece(head['symbol'],1,f'{name}_head.png')
        fire=[piece(head['symbol'],i,f'{name}_head_fire{i}.png') for i in range(2,len(p.frames(head['symbol'])[0])+1)]
        turrets.append({'id':name,'base':base,'head':top,'fire':fire,'head_anchor':head['matrix'][4:6],'source_symbol':sid,'source_frame':frame,'head_symbol':head['symbol']})
    return turrets

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--metadata-only', action='store_true',
                        help='Refresh weapon rules, rotations and turrets; keep the effect atlases')
    options = parser.parse_args()
    if options.metadata_only:
        catalog = p.json.loads(asset_path('effects.json').read_text(encoding='utf8'))
        catalog['weapon_effects'] = weapon_effects()
        rotations = rotation_counts()
        for record in catalog['effects']:
            record['rotations'] = rotations[record['bh_source_frame']]
        catalog['turrets'] = turret_art()
        p.dump(asset_path('effects.json'), catalog)
        print('Combat effect metadata', len(catalog['weapon_effects']), flush=True)
        return
    records=[];rotations=rotation_counts()
    skip={'nothing','bigText','expText','pickups','radar'}
    for label in p.frames(4189)[1]:
        name=label['name']
        if name in skip:continue
        frame=label['frame'];placement=next(c for c in p.frames(4189)[0][frame-1] if c.get('name')=='MC')
        sid=placement['symbol'];count=len(p.frames(sid)[0])
        width,height,offset,pivot=effect_canvas(frame,placement)
        cols=min(16,count);atlas=p.Image.new('RGBA',(cols*width,math.ceil(count/cols)*height))
        for i in range(count):
            wrapper=effect_art(UIScene(name),placement,i+1)
            data=p.svg_to_png(bytestring=p.svg_canvas(width,height,wrapper,offset=offset))
            atlas.alpha_composite(p.Image.open(io.BytesIO(data)).convert('RGBA'),((i%cols)*width,(i//cols)*height))
        filename=f'effect_{frame}_{name}.png';texture=f'effect_{frame}_{name}_first.png';atlas.save(asset_path(filename));atlas.crop((0,0,width,height)).save(asset_path(texture))
        labels=p.frames(sid)[1]
        animations={label['name']:{'frames':list(range(label['frame']-1,labels[i+1]['frame']-1 if i+1<len(labels) else count)),'fps':30} for i,label in enumerate(labels)}
        records.append({'id':name,'texture':asset_ref(texture),'atlas':asset_ref(filename),'width':width,'height':height,'cell_width':width,'cell_height':height,'columns':cols,'rows':atlas.height//height,'pivot':pivot,'canvas_offset':offset,'frames':list(range(count)),'animations':animations,'fps':30,'source_symbol':sid,'bh_source_frame':frame,'rotations':rotations[frame],'source_matrix':placement['matrix'],'source_filters':placement.get('filters',[])})
        print('Effect',name,count,flush=True)
    p.dump(asset_path('effects.json'),{'schema_version':1,'effects':records,'turrets':turret_art(),'weapon_effects':weapon_effects(),'fidelity_notes':['Original BH MC timeline geometry and canvas transforms; runtime rotation and lifespan remain separate.','BH MC placement ColorTransform then filter list order are retained, including blur, ColorMatrix and outer/inner glow. Atlas padding includes nested and parent filter extents without moving the source registration.','Gaussian variance approximates repeated Flash box blur; exact Flash kernel, compositing and pixel parity remain unverified. Turrets use original idle base and separate rotating head.','Bullet.as references mud_splash/leaf_splash, but neither clip exists in the exported BH timeline. Base weapon impact and available snowSplash remain source-derived.']})

if __name__=='__main__':main()
