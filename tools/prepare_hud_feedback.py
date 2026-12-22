"""Original masked score rails and BH headshot text, read-only SWF input."""
import io
import math
from asset_layout import asset_path, asset_ref
import prepare_ui as ui
from prepare_effects import effect_canvas

p=ui.p

class ScoreScene(ui.UIScene):
    def __init__(self, width, frame):
        super().__init__('extract')
        self.fill_width=width
        self.fill_frame=frame

    def children(self,sid,frame):
        children=super().children(sid,frame)
        if sid==3596:
            for child in children:
                if child.get('name')=='bar':
                    child['_frame']=self.fill_frame
                    child['matrix'][0]=self.fill_width/6
                elif child.get('name')=='cap':
                    child['matrix'][4]=8.95+self.fill_width
        return children

def main():
    hud=p.frames(3715)[0][0]
    score=next(c for c in hud if c.get('name')=='scorebar')
    records=[]
    for number in (1,2):
        rail=next(c for c in p.frames(3600)[0][0] if c.get('name')==f'scorebar{number}')
        matrix=ui.compose(score['matrix'],rail['matrix'])
        bounds=p.transformed_bounds(ui.ui_bounds(3596),matrix)
        x,y=math.floor(bounds[0])-1,math.floor(bounds[2])-1
        width,height=math.ceil(bounds[1])-x+1,math.ceil(bounds[3])-y+1
        for team in (0,1,2):
            frame=(1 if number==1 else 2) if team==0 else team+2
            # Quarter-source-pixel positions preserve the authored clip mask
            # and cap at every score, including narrow fractional fills.
            count,columns,density=521,32,2
            cell_w,cell_h=width*density,height*density
            atlas=p.Image.new('RGBA',(columns*cell_w,math.ceil(count/columns)*cell_h))
            for index in range(count):
                scene=ScoreScene(index/4,frame)
                content=p.element('g',transform='matrix('+' '.join(map(str,matrix))+')')
                content.append(scene.render(3596))
                root=p.element('svg',width=cell_w,height=cell_h,viewBox=f'{x} {y} {width} {height}')
                root.append(content)
                image=p.Image.open(io.BytesIO(p.svg_to_png(bytestring=p.ET.tostring(root)))).convert('RGBA')
                atlas.alpha_composite(image,((index%columns)*cell_w,(index//columns)*cell_h))
            name=f'hud_score_{number}_{team}.png'
            atlas.save(asset_path(name))
            records.append({'id':f'scorebar{number}_{team}','atlas':asset_ref(name),'rect':[x,y,width,height],
                'cell_width':cell_w,'cell_height':cell_h,'columns':columns,'frames':count,
                'source_symbol':3596,'source_matrix':matrix,'source_mask':3588,'maximum_local_width':130})
            print('Masked score rail',number,team,flush=True)
    p.dump(asset_path('hud_feedback.json'),{'schema_version':1,'score_fills':records,'effects':big_text_effects(),'start':start_art()})

def big_text_effects():
    """symbol4054 bigText frames (critical, headshot, lucky, ...) as placed by BH frame 25."""
    source_frame=25
    placement=next(c for c in p.frames(4189)[0][source_frame-1] if c.get('name')=='MC')
    width,height,offset,pivot=effect_canvas(source_frame,placement)
    effects=[]
    for label in p.frames(4054)[1]:
        wrapper=p.element('g',transform='matrix('+' '.join(map(str,placement['matrix']))+')')
        wrapper.append(ui.UIScene('extract').render(4054,label['frame']))
        p.apply_color(wrapper,placement.get('color_transform',p.IDENTITY_COLOR))
        name='hud_headshot.png' if label['name']=='headshot' else f"hud_text_{label['name']}.png"
        p.raster(p.svg_canvas(width,height,wrapper,offset=offset),asset_path(name))
        effects.append({'id':label['name'],'atlas':asset_ref(name),'cell_width':width,'cell_height':height,
            'columns':1,'rows':1,'pivot':pivot,'frames':[0],'source_symbol':4054,'source_frame':label['frame'],
            'source_behavior':'Particle.text: rise one pixel per tick, 21 ticks'})
    return effects+exp_text_effects()

def exp_text_effects():
    """BH frame 26 expText: frames 1-10 digits 0-9, frame 11 the plus sign."""
    source_frame=26
    placement=next(c for c in p.frames(4189)[0][source_frame-1] if c.get('name')=='MC')
    width,height,offset,pivot=effect_canvas(source_frame,placement)
    effects=[]
    for frame in range(1,12):
        wrapper=p.element('g',transform='matrix('+' '.join(map(str,placement['matrix']))+')')
        wrapper.append(ui.UIScene('extract').render(placement['symbol'],frame))
        p.apply_color(wrapper,placement.get('color_transform',p.IDENTITY_COLOR))
        name=f'hud_exp_{frame}.png'
        p.raster(p.svg_canvas(width,height,wrapper,offset=offset),asset_path(name))
        effects.append({'id':f'exp_{frame}','atlas':asset_ref(name),'cell_width':width,'cell_height':height,
            'columns':1,'rows':1,'pivot':pivot,'frames':[0],'source_symbol':placement['symbol'],'source_frame':frame,
            'source_behavior':'Particle.slowText: rise 0.7 pixel per tick, 35 ticks'})
    return effects

def start_art():
    """Hud frames 69-100: the "START" letters (3707) and the dark sweep bar
    (3706) with their per-frame placement, played after Game.startGame."""
    hud=p.frames(3715)[0]
    pieces={}
    bounds={}
    for sid,name in ((3707,'text'),(3706,'bar')):
        b=ui.ui_bounds(sid)
        bounds[name]=b
        w,h=math.ceil(b[1]-b[0]),math.ceil(b[3]-b[2])
        filename=f'hud_start_{name}.png'
        root=p.element('svg',width=w*3,height=h*3,viewBox=f'{b[0]} {b[2]} {w} {h}')
        root.append(ui.UIScene('extract').render(sid,1))
        p.raster(p.ET.tostring(root),asset_path(filename))
        pieces[name]={'texture':asset_ref(filename),'width':w,'height':h,'pivot':[-b[0],-b[2]],'source_symbol':sid}
    frames=[]
    text_tints={}
    for frame in range(69,101):
        record={'source_frame':frame}
        for c in hud[frame-1]:
            key={3707:'text',3706:'bar'}.get(c.get('symbol'))
            if key:
                ct=c.get('color_transform',p.IDENTITY_COLOR)
                record[key]={'matrix':c['matrix'],'mult':ct['mult'],'add':ct['add']}
                if key=='text':
                    rgb=(tuple(ct['mult'][:3]),tuple(ct['add'][:3]))
                    if rgb != ((1,1,1),(0,0,0)):
                        if rgb not in text_tints:
                            name=f'hud_start_text_tint_{len(text_tints)}.png'
                            b=bounds['text']
                            w,h=pieces['text']['width'],pieces['text']['height']
                            root=p.element('svg',width=w*3,height=h*3,
                                viewBox=f'{b[0]} {b[2]} {w} {h}')
                            art=ui.UIScene('extract').render(3707,1)
                            p.apply_color(art,{'mult':[*rgb[0],1],'add':[*rgb[1],0]})
                            root.append(art)
                            p.raster(p.ET.tostring(root),asset_path(name))
                            text_tints[rgb]=asset_ref(name)
                        record[key]['texture']=text_tints[rgb]
        frames.append(record)
    return {**pieces,'frames':frames,'starts_at_frame':70,'source':'Hud.as frame70 startGame; symbol3715 frames 69-100'}

if __name__=='__main__':main()
