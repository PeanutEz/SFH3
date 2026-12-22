"""Hud end timeline and killstreak HUD surfaces from the original display list."""
import copy
import hashlib
import json
import math
import prepare_ui as ui
import prepare_ui_panels as panels
from asset_layout import asset_path,asset_ref
p=ui.p


def source_alpha_lut():
    """Continuous sRGB-to-linear overlay coverage, against a neutral arena.

    Morph3709 changes dark gray toward black. Correcting only exact black
    caused a large opacity jump when the morph became static shape3712.
    The neutral 0.25 reference also reduces the white panel's linear wash;
    final blending against arbitrary live backgrounds remains approximate.
    """
    background=0.25;linear=background**2.2
    result=[]
    for gray in range(256):
        color=gray/255;denominator=color**2.2-linear
        result.append([round(255*max(0,min(1,(((1-a/255)*background+a/255*color)**2.2-linear)/denominator)))
                       if abs(denominator)>1e-9 else a for a in range(256)])
    return result


class MatchScene(ui.UIScene):
    def __init__(self,mode):
        super().__init__('hud');self.mode=mode
    def children(self,sid,frame):
        children=super().children(sid,frame)
        if sid==3715:
            for child in children:
                if self.mode=='static':
                    if child.get('name')=='hud_bg':child['_skip']=True
                else:
                    keep={3709,3710,3712} if self.mode=='under' else {3713,3714}
                    child['_skip']=child.get('symbol') not in keep
        return children


def stage(ident,content,**metadata):
    filename=f'ui_{ident}.png';ui.plate_raster(content,filename)
    return dict(id=ident,image=asset_ref(filename),**ui.PLATE_META,nodes=[],**metadata)


def streak_icon(ident, placement):
    frame=p.named_frame(2034,ident)
    scene=ui.UIScene('extract')
    # Render the source icon without mc_streak's black drop shadow.
    wrapper=p.element('g',transform='matrix('+' '.join(map(str,placement['matrix']))+')')
    wrapper.append(scene.render(2034,frame))
    boxes=[p.transformed_bounds(ui.ui_bounds(c['symbol']),ui.compose(placement['matrix'],c['matrix'])) for c in p.frames(2034)[0][frame-1] if c.get('symbol') in p.LIB.definitions]
    pad=14*placement['matrix'][0]
    box=(min(b[0] for b in boxes)-pad,max(b[1] for b in boxes)+pad,min(b[2] for b in boxes)-pad,max(b[3] for b in boxes)+pad)
    name='match_streak_'+ident
    record=panels.raster_piece(name,wrapper,box)
    record.update(id=name,source_symbol=2034,source_frame=frame,nodes=[])
    return record


def build():
    records=[];frames=p.frames(3715)[0]
    records.append(stage('match_hud_static',MatchScene('static').render(3715,1),source_symbol=3715,source_frame=1))
    shadow=dict(type=0,blur_x=5,blur_y=5,passes=1,strength=1,color_rgba=[0,0,0,255],
                angle_radians=math.pi/4,distance=5,inner=False,knockout=False,composite_source=True)
    glow=dict(type=2,blur_x=3,blur_y=3,passes=1,strength=1,color_rgba=[0,255,255,255],
              inner=False,knockout=False,composite_source=True)
    bg=next(c for c in frames[0] if c.get('name')=='hud_bg')
    for ready in (False,True):
        scene=ui.UIScene('hud');content=scene.render(bg['symbol'])
        content=scene.blur_wrapper({'filters':[shadow]+([glow] if ready else [])},content)
        wrapper=p.element('g',transform='matrix('+' '.join(map(str,bg['matrix']))+')');wrapper.append(content)
        records.append(stage('match_hud_ready' if ready else 'match_hud_shadow',wrapper,source_symbol=3579,source_frame=1))
    perk_source=json.loads(asset_path('perks.json').read_text())['perks']
    placement=next(c for c in frames[0] if c.get('name')=='mc_streak')
    text_field=next(c for c in frames[0] if c.get('name')=='txt_streakready')
    def status_text(ident,value):
        scene=ui.UIScene('extract')
        content=scene.blur_wrapper(text_field,ui.fixed_edit_text_art(text_field['symbol'],value))
        wrapper=p.element('g',transform='matrix('+' '.join(map(str,text_field['matrix']))+')');wrapper.append(content)
        box=p.transformed_bounds(ui.ui_bounds(text_field['symbol']),text_field['matrix'])
        box=(box[0]-10,box[1]+10,box[2]-10,box[3]+10)
        record=panels.raster_piece(ident,wrapper,box)
        record.update(id=ident,source_symbol=text_field['symbol'],source_frame=1,nodes=[],text=value)
        records.append(record)
    status_text('match_streak_text_active','In Progress!')
    for perk in [r for r in perk_source if r['type']==6]:
        status_text('match_streak_text_'+perk['id'],perk['name']+' ready!')
        records.append(streak_icon(perk['id'],placement))
    cache={};alpha_lut=source_alpha_lut()
    for frame in range(101,252):
        for layer in ('under','over'):
            content=MatchScene(layer).render(3715,frame)
            digest=hashlib.sha256(p.ET.tostring(content)).hexdigest()[:16]
            if digest not in cache:
                record=stage('match_end_'+digest,content,source_symbol=3715,source_frame=frame)
                # Apply the same transfer to every gray shade of the morph,
                # not just the exact-black pixels of its final static frame.
                path=p.ROOT/'assets'/record['image'];im=p.Image.open(path).convert('RGBA')
                # resvg's interpolation can round a neutral pixel to (0,0,1).
                # Treat these near-grays consistently too, preserving RGB.
                im.putdata([(r,g,b,alpha_lut[(r+g+b+1)//3][a] if max(r,g,b)-min(r,g,b)<=2 else a) for r,g,b,a in im.getdata()]);im.save(path)
                cache[digest]=record
            record=copy.deepcopy(cache[digest]);record.update(id=f'match_end_{frame}_{layer}',source_frame=frame)
            records.append(record)
    catalog=json.loads(asset_path('ui_panels.json').read_text(encoding='utf8'))
    catalog['screens']=[r for r in catalog['screens'] if not r['id'].startswith(('match_hud_','match_streak_','match_end_'))]+records
    p.dump(asset_path('ui_panels.json'),catalog)
    print('Match feedback:16 killstreak icons,151 end frames,',len(cache),'unique end layers',flush=True)


if __name__=='__main__':build()
