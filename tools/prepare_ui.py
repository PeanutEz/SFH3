"""Render original SWF UI plates and preserve source hit/text placement metadata.

Only documented Menu.as settled transforms and visibility are applied. Text is
rasterized using the supplied original TTF; dynamic fields are left to runtime.
"""
from __future__ import annotations
from asset_layout import asset_path, asset_ref
import copy
import argparse
import json
import io
import math
import re
import struct
from functools import lru_cache
from pathlib import Path
import prepare_assets as p
from swf_extract import Bits, rectangle, matrix, color_transform, string
from PIL import ImageFont, ImageDraw

PLATE_DENSITY=2
PLATE_META={'width':800,'height':600,'density':PLATE_DENSITY,'pixel_width':800*PLATE_DENSITY,'pixel_height':600*PLATE_DENSITY}


def scratch_dir():
    # Cairo's temporary PNGs need a writable path on restricted Windows runs.
    path=Path(__file__).resolve().parents[1]/'target'/'ui-temp'
    path.mkdir(parents=True,exist_ok=True)
    return path


def plate_raster(content,filename):
    """Supersample screen art without changing the source-unit hit geometry."""
    root=p.element('svg',width=PLATE_META['pixel_width'],height=PLATE_META['pixel_height'],viewBox='0 0 800 600')
    root.append(content)
    p.raster(p.ET.tostring(root),asset_path(filename))


# Deliberate change from the source: the DISMISS label (2407) is red on its red
# button and cannot be read, so it gets the white of the CANCEL label beside it.
LEGIBLE_TEXT={2407:'#ffffff'}

def button(sid,state=1):
    code, data = p.LIB.definitions[sid]
    pos = 5 if code == 34 else 2
    children = []
    while data[pos]:
        flags = data[pos]; pos += 1
        sym, depth = struct.unpack_from('<HH', data, pos); pos += 4
        mat, pos = matrix(data, pos)
        ct = p.IDENTITY_COLOR
        if code == 34:
            ct, pos = color_transform(data, pos)
        child = {'symbol': sym, 'depth': depth, 'matrix': mat, 'color_transform': ct}
        if flags & state:
            children.append(child)
        if flags & 16:
            from swf_extract import filters
            _, pos = filters(data, pos)
        if flags & 32:
            pos += 1
    return sorted(children, key=lambda c: c['depth'])


@lru_cache(None)
def text_info(sid):
    code, data = p.LIB.definitions[sid]
    box, pos = rectangle(data, 2)
    text = (p.SOURCE / 'texts' / f'{sid}.txt').read_text(encoding='utf-8-sig') if (p.SOURCE / 'texts' / f'{sid}.txt').exists() else ''
    info = {'text': text, 'font': 2061, 'font_size': 14, 'color': '#ffffff', 'align': 'left'}
    if code == 37:
        flags = struct.unpack_from('<H', data, pos)[0]; pos += 2
        if flags & 1:
            info['font'] = struct.unpack_from('<H', data, pos)[0]; pos += 2
        if flags & 0x8000:
            _, pos = string(data, pos)
        if flags & 1:
            info['font_size'] = struct.unpack_from('<H', data, pos)[0] / 20; pos += 2
        if flags & 4:
            info['color'] = '#' + data[pos:pos+3].hex(); pos += 4
        if flags & 2:
            pos += 2
        if flags & 0x2000:
            info['align'] = ['left','right','center','justify'][data[pos]]
    else:
        _, pos = matrix(data, pos)
        pos += 2 # glyph and advance bit counts
        if data[pos]:
            flags = data[pos]; pos += 1
            if flags & 8:
                info['font'] = struct.unpack_from('<H', data, pos)[0]; pos += 2
            if flags & 4:
                info['color'] = '#' + data[pos:pos+3].hex(); pos += 4 if code == 33 else 3
            if flags & 1: pos += 2
            if flags & 2: pos += 2
            if flags & 8:
                info['font_size'] = struct.unpack_from('<H', data, pos)[0] / 20
    return box, info


@lru_cache(None)
def static_text_runs(sid):
    """Read DefineText records, preserving baselines, advances and rich styles.

    The text export separates Flash records with RECORDSEPARATOR; those markers
    are metadata, never visible strings. Source glyph advances position every
    character independently of the host font's kerning/layout implementation.
    """
    code,data=p.LIB.definitions[sid]
    if code not in (11,33):return []
    _,pos=rectangle(data,2);text_matrix,pos=matrix(data,pos)
    glyph_bits,advance_bits=data[pos:pos+2];pos+=2
    exported=text_info(sid)[1]['text'].split('\n--- RECORDSEPARATOR ---\n')
    runs=[];style={'font':2061,'size':14,'color':'#ffffff','alpha':255};x=y=0
    while data[pos]:
        flags=data[pos];pos+=1
        if flags&8:style['font']=struct.unpack_from('<H',data,pos)[0];pos+=2
        if flags&4:
            style['color']='#'+data[pos:pos+3].hex()
            style['alpha']=data[pos+3] if code==33 else 255;pos+=4 if code==33 else 3
        if flags&1:x=struct.unpack_from('<h',data,pos)[0]/20;pos+=2
        if flags&2:y=struct.unpack_from('<h',data,pos)[0]/20;pos+=2
        if flags&8:style['size']=struct.unpack_from('<H',data,pos)[0]/20;pos+=2
        count=data[pos];pos+=1;bits=Bits(data,pos)
        glyphs=[(bits.u(glyph_bits),bits.s(advance_bits)/20) for _ in range(count)]
        pos=bits.offset
        value=exported[len(runs)] if len(runs)<len(exported) else ''
        # Exporter stores line breaks between records, not in glyph arrays.
        value=value.replace('\r','').replace('\n','')
        if len(value)!=count:
            raise ValueError(f'Static text {sid}: {len(value)} exported characters for {count} glyphs')
        runs.append(dict(style,text=value,x=x,y=y,advances=[g[1] for g in glyphs],matrix=text_matrix))
        x+=sum(g[1] for g in glyphs)
    return runs


def static_text_art(sid,tint=None):
    box,_=text_info(sid);scale=3
    width=max(1,math.ceil(box[1]-box[0]+4));height=max(1,math.ceil(box[3]-box[2]+4))
    im=p.Image.new('RGBA',(width*scale,height*scale));draw=ImageDraw.Draw(im)
    for run in static_text_runs(sid):
        fonts=list((p.SOURCE/'fonts').glob(f"{run['font']}_*.ttf"))
        font=ImageFont.truetype(str(fonts[0] if fonts else asset_path('font.ttf')),max(1,round(run['size']*scale)))
        x=run['x'];fill=tuple(bytes.fromhex((tint or run['color'])[1:]))+(run['alpha'],)
        for char,advance in zip(run['text'],run['advances']):
            tx,ty=p.transform_point(run['matrix'],x,run['y'])
            draw.text(((tx-box[0])*scale,(ty-box[2])*scale),char,font=font,fill=fill,anchor='ls')
            x+=advance
    stream=io.BytesIO();im.save(stream,format='PNG')
    node=p.element('image',x=box[0],y=box[2],width=width,height=height,href='data:image/png;base64,'+p.base64.b64encode(stream.getvalue()).decode())
    return node


def fixed_edit_text_art(sid, value=None):
    """Bake a source EditText field whose instance has no runtime name."""
    box,info=text_info(sid);scale=3
    width=math.ceil(box[1]-box[0]);height=math.ceil(box[3]-box[2])
    fontpath=next((p.SOURCE/'fonts').glob(f"{info['font']}_*.ttf"))
    font=ImageFont.truetype(str(fontpath),round(info['font_size']*scale))
    im=p.Image.new('RGBA',(width*scale,height*scale));draw=ImageDraw.Draw(im)
    align=info['align'];x=width/2 if align=='center' else width-2 if align=='right' else 2
    draw.text((x*scale,2*scale),info['text'] if value is None else value,anchor={'center':'mt','right':'rt'}.get(align,'lt'),
              font=font,fill=info['color'])
    stream=io.BytesIO();im.save(stream,format='PNG')
    return p.element('image',x=box[0],y=box[2],width=width,height=height,
                     href='data:image/png;base64,'+p.base64.b64encode(stream.getvalue()).decode())


@lru_cache(None)
def ui_bounds(sid):
    code, _ = p.LIB.definitions[sid]
    if code in (11,33,37): return text_info(sid)[0]
    if code in (7,34): children = button(sid) or button(sid,8)
    elif code == 39: children = p.frames(sid)[0][0]
    elif code in (6,21,35,36,20,90):
        files = list((p.SOURCE/'images').glob(f'{sid}.*'))
        if files:
            im = p.Image.open(files[0]); return (0, im.width, 0, im.height)
        return (0,0,0,0)
    else: return p.bounds(sid)
    boxes = [p.transformed_bounds(ui_bounds(c['symbol']),c['matrix']) for c in children if c.get('symbol') in p.LIB.definitions]
    if not boxes: return (0,0,0,0)
    return (min(b[0] for b in boxes), max(b[1] for b in boxes), min(b[2] for b in boxes), max(b[3] for b in boxes))


def compose(a,b):
    aa,ab,ac,ad,ax,ay=a; ba,bb,bc,bd,bx,by=b
    return [aa*ba+ac*bb,ab*ba+ad*bb,aa*bc+ac*bd,ab*bc+ad*bd,aa*bx+ac*by+ax,ab*bx+ad*by+ay]


SKIP = {'hover','tutorial','getitem','scrollbox','char','char0','char1','char2','char3','char4','mc_status','heroCont'}
PROMOTIONAL_NAMES = {'_logo1','_logo2','_logo1b','_logo2b','logo1','logo2',
                     'bt_youtube','bt_facebook','bt_twitter','bt_akq','bt_akqhero','adknight'}
class UIScene(p.Scene):
    def __init__(self, screen):
        super().__init__(); self.early=screen.startswith('early_');self.screen=screen.removeprefix('early_');self.text_tint=None;self.node_path='';self.button_states={};self.button_colors={}

    def leaf(self,sid,color,ratio=0):
        return super().leaf(sid,color,ratio)

    def children(self,sid,frame):
        if sid==2675 and self.screen in ('custom','custom_code'):frame=2 if self.screen=='custom' else 3
        code,_=p.LIB.definitions[sid]
        children=copy.deepcopy(button(sid,self.button_states.get(sid,1)) if code in (7,34) else p.frames(sid)[0][frame-1])
        for c in children:
            name=c.get('name','')
            if sid==2913 and name=='bt_akqhero' and getattr(self,'hide_knight_claim',False):
                c['_skip']=True
            if name in ('_logo1','_logo1b'):c['_frame']=1
            if name in ('_logo2','_logo2b'):c['_frame']=2
            if self.screen in ('options','optionsTut') and name in ('_logo1','_logo2'):
                # The supplied Options reference uses the alternate source
                # ARMORFIRST ordering supported by Logo_LogoBox2.
                c['_frame']=2 if name=='_logo1' else 1
            if sid==2913:
                if name=='bg':
                    spot={'heroesInv':'heroes','workshopInv':'workshop','custom':'missions','options':'missions','optionsTut':'missions','deploy_picker':'deploy'}.get(self.screen,self.screen)
                    spots={x.get('name'):x for x in p.frames(2430)[0][0]}
                    c['matrix'][4]=-spots.get(spot,spots['heroes'])['matrix'][4]
                if name=='heroCont': c['matrix'][5]=572
                if name=='box_mission': c['matrix'][4]=521
                if name=='cont' and self.screen in ('inventory','heroesInv','workshopInv'): c['matrix'][4]=207
                if name=='cont' and self.screen=='store': c['matrix'][4]=503
                selected={'heroesInv':'heroes','workshopInv':'workshop','deploy':'missions','deploy_picker':'missions','custom':'missions','custom_code':'missions'}.get(self.screen,self.screen)
                if name=='bt_'+selected:
                    c['color_transform']={'mult':[0,0,0,1],'add':[255,204,0,0]}
                if self.screen in ('deploy','deploy_picker') and name.startswith('info') and name[4:].isdigit():c['matrix'][5]=395 if self.screen=='deploy_picker' else 415
            c['_skip']=name in SKIP or (sid==2913 and name in ('health','aim','critical','mobility','aggro','$class','$status','missions','heroes','inventory','store','workshop'))
            if sid==2913 and self.screen=='heroes' and name in ('box_left','box_right'):
                # These two source panels are live UI; Menu.as slides their
                # containers in from x=-235/1050. Keeping them in the still
                # plate leaves duplicate headings fixed behind the motion.
                c['_skip']=True
            if sid==2913 and self.screen in ('inventory','heroesInv','workshopInv') and re.fullmatch(r'inv\d+',name):
                c['_skip']=True
            if sid==2913 and self.screen in ('inventory','heroesInv','workshopInv','store') and name=='cont':
                c['_skip']=True
            if sid==2913 and self.screen=='workshop' and name=='upgradebox':
                c['_skip']=True
            if sid==2913 and self.screen in ('deploy','deploy_picker') and name.startswith('info') and name[4:].isdigit():
                # Slot surfaces, equipment and XP are runtime state. Baking the
                # sample cards leaves reticles and full XP on empty slots.
                c['_skip']=True
            if sid==2913 and self.early and name in ('bt_inventory','bt_store','bt_workshop','bt_medals','bt_tips','bt_credits','bt_custom','bt_daily','mc_daily','bt_akq','bt_akqhero','adknight'):
                c['_skip']=True
            if sid==2913 and (name=='slotmachine' or self.screen=='workshop' and (name in ('weapon','upgradedisplay','scrollpane') or c.get('symbol')==2745)):
                c['_skip']=True
            if sid==2913 and self.screen=='store' and c.get('symbol')==2722:
                # Jackpot lamp decoration is a 19-frame source timeline,
                # rendered independently by the runtime instead of frozen here.
                c['_skip']=True
            if sid==2913 and name=='cont' and self.screen in ('missions','custom','custom_code'):c['_skip']=True
            if sid==2913 and name=='bt_start' and self.screen=='deploy_picker':c['_skip']=True
            if sid==2167 and self.screen=='extract' and c.get('symbol')==2160:
                # The selected dot's pulse (2160, 52 frames) is a runtime sheet.
                c['_skip']=True
            if sid==2913 and self.screen in ('deploy','deploy_picker') and c.get('symbol') in (2763,2764):
                # CAPTAIN text and arrow carry a black GlowFilter the plate
                # rasterizer drops; the runtime draws them between char2/char0.
                c['_skip']=True
            if sid==2913 and self.screen in ('options','optionsTut') and name in ('bt_deleteyes','bt_deleteno'):
                c['_skip']=True
            if sid==2913 and self.screen in ('options','optionsTut') and name in ('bt_missions','bt_heroes','bt_inventory','bt_store','bt_workshop','bt_medals','bt_tips','bt_credits'):
                c['_skip']=True
            if sid==2913 and self.screen=='medals' and name.startswith('ach') and name[3:].isdigit():
                # Medal cards are runtime state (icon, locked frame, progress bar).
                c['_skip']=True
            if sid==2855 and self.screen=='medal_card' and name in ('icon','mc_bar','mc_backbar','txt_name','txt_desc','txt_unlock'):
                c['_skip']=True
            if sid in (2167,2163) and name=='mc_beat':c['_skip']=True
            if sid==2470 and (name.startswith(('bar1_','bar2_','perk','col')) or name in ('bar','trait','traitbox','flaw','flawbox','streak','streakbox','mc_class','newskill','txt_newskill')):
                c['_skip']=True
            if sid==2380 and name in ('cont','stats','stars'):
                c['_skip']=True
            if self.screen=='extract' and sid==2377 and (name.startswith(('mc_','mc2_','ar_','star_'))):
                c['_skip']=True
            if sid==3715 and name in ('bloodyscreen','head0','head1','head2','head3','head4','mc_streakarrow','bt_select','debug','mc_speak','flag1','flag2','flag3','mc_class','mc_mode','mc_streak'):
                c['_skip']=True
            if sid==3715 and name in ('barCont','logo1','logo2'):
                c['_skip']=True
            if sid==2106 and (name=='levelup' or name.startswith('bar') or name.startswith('squad')):
                c['_skip']=True
            if sid==2106 and name=='bt_back' and not getattr(self,'show_postgame_back',False):
                c['_skip']=True
            if sid==2083 and name in ('icon','bar'):
                c['_skip']=True
            if sid==2675 and name in ('mc_map','item'):
                c['_skip']=True
            if self.screen!='extract' and ((sid==3576 and name=='bar') or (sid==3596 and name in ('bar','cap'))):
                c['_skip']=True
            if sid==232 and self.screen=='title' and c.get('symbol') in title_actor_symbols():
                # Logo_Splash heroes are looping source timelines, rendered
                # independently by the runtime instead of frozen in the plate.
                c['_skip']=True
            if sid==232 and c.get('clip_depth') and tuple(p.bounds(c['symbol']))==(0,800,0,600):
                # symbol174 masks exactly the 800x600 stage that every canvas
                # already crops to; resvg rejects its nested-group clipPath.
                c['_skip']=True
            # Explicit offline UI request: no publisher ads or social/media links.
            if name in PROMOTIONAL_NAMES or c.get('symbol')==2485:
                c['_skip']=True
        return children

    def render(self,sid,frame=1,**kwargs):
        code,_=p.LIB.definitions[sid]
        if code in (7,34,39):
            old_tint=self.text_tint
            selected={'heroesInv':'heroes','workshopInv':'workshop','deploy':'missions','deploy_picker':'missions','custom':'missions','custom_code':'missions'}.get(self.screen,self.screen)
            if sid=={'missions':2489,'heroes':2493,'inventory':2497,'store':2501,'workshop':2505}.get(selected):self.text_tint='#ffcc00'
            group=p.element('g'); clips=[]
            for c in self.children(sid,frame):
                if c.get('_skip') or c.get('visible') is False or c.get('symbol') not in p.LIB.definitions: continue
                ct=c.get('color_transform')
                # Alpha multiplier 0 without an alpha offset is invisible in
                # Flash; apply_color does not reach strokes, so skip it here.
                if ct and ct['mult'][3]==0 and ct['add'][3]<=0: continue
                old_path=self.node_path;name=c.get('name','')
                self.node_path=f'{old_path}.{name}' if old_path and name else name or old_path
                inner=self.render(c['symbol'],c.get('_frame',1),ratio=c.get('ratio',0))
                # Hud pause has an unnamed EditText (3683). Its authored
                # PAUSE label is fixed, unlike the named runtime fields.
                if (sid==3715 and c['symbol']==3683) or (code in (7,34) and p.LIB.definitions[c['symbol']][0]==37):
                    # A SimpleButton's authored EditText is a fixed label,
                    # including BACK2582 and DISMISS2441, not a runtime field.
                    inner=fixed_edit_text_art(c['symbol'])
                p.apply_color(inner,c.get('color_transform',p.IDENTITY_COLOR))
                inner=self.blur_wrapper(c,inner)
                wrap=p.element('g',transform='matrix('+ ' '.join(map(str,c['matrix']))+')'); wrap.append(inner)
                if p.LIB.definitions[c['symbol']][0] in (7,34):
                    wrap.set('data-ui-button',self.node_path)
                    self.button_colors[self.node_path]=c.get('color_transform',p.IDENTITY_COLOR)
                self.node_path=old_path
                clips=[(end,key) for end,key in clips if end>=c['depth']]
                if c.get('clip_depth'):
                    self.serial+=1;key=f'uiclip{self.serial}'
                    # resvg rejects nested groups in clipPath; an alpha mask
                    # preserves transformed source geometry and soft coverage.
                    b=ui_bounds(sid)
                    defs=p.element('defs');clip=p.element('mask',id=key,mask_type='alpha',maskUnits='userSpaceOnUse',x=b[0]-64,y=b[2]-64,width=b[1]-b[0]+128,height=b[3]-b[2]+128);clip.append(wrap);defs.append(clip);group.append(defs)
                    clips.append((c['clip_depth'],key));continue
                for _,key in clips:
                    clipped=p.element('g',mask=f'url(#{key})');clipped.append(wrap);wrap=clipped
                group.append(wrap)
            self.text_tint=old_tint
            return group
        if code==37: return p.element('g')
        if code in (11,33):
            return static_text_art(sid,LEGIBLE_TEXT.get(sid,self.text_tint))
        if code in (6,21,35,36,20,90):
            files=list((p.SOURCE/'images').glob(f'{sid}.*'))
            if not files:return p.element('g')
            im=p.Image.open(files[0])
            return p.element('image',width=im.width,height=im.height,href=p.image_data(files[0]))
        if code in (46,84):return self.leaf(sid,p.IDENTITY_COLOR,kwargs.get('ratio',0))
        if code in (2,22,32,83):return self.leaf(sid,p.IDENTITY_COLOR)
        return p.element('g')

    def nodes(self,sid,frame=1,parent=None,path='',depth=0):
        if depth>8:return []
        parent=parent or [1,0,0,1,0,0]
        result=[]
        code,_=p.LIB.definitions[sid]
        if code not in (7,34,39):return result
        for c in self.children(sid,frame):
            csid=c.get('symbol')
            if csid not in p.LIB.definitions:continue
            mat=compose(parent,c['matrix']);name=c.get('name','');full=f'{path}.{name}' if path and name else name or path
            childcode=p.LIB.definitions[csid][0]
            if name:
                b=p.transformed_bounds(ui_bounds(csid),mat)
                node={'name':full,'x':b[0],'y':b[2],'width':b[1]-b[0],'height':b[3]-b[2],'symbol':csid,'kind':'text' if childcode==37 else 'button' if childcode in (7,34) else 'sprite','matrix':mat,'hidden':c.get('_skip',False)}
                if childcode==37:node.update(text_info(csid)[1])
                result.append(node)
            if not c.get('_skip') or (sid==2106 and name.startswith('squad')) or (sid==2913 and (name=='cont' or name.startswith('info') and name[4:].isdigit())):
                result.extend(self.nodes(csid,c.get('_frame',1),parent=mat,path=full,depth=depth+1))
        return result


def extracted_piece(sid,frame,mat,filename,color=None):
    box=p.transformed_bounds(ui_bounds(sid),mat)
    width=max(1,math.ceil(box[1]-box[0]));height=max(1,math.ceil(box[3]-box[2]))
    content=UIScene('extract').render(sid,frame)
    if color:p.apply_color(content,color)
    wrapper=p.element('g',transform='matrix('+' '.join(map(str,mat))+')');wrapper.append(content)
    p.raster(p.svg_canvas(width,height,wrapper,offset=(-box[0],-box[2])),asset_path(filename))
    return {'image':asset_ref(filename),'x':box[0],'y':box[2],'width':width,'height':height,'source_symbol':sid,'source_frame':frame,'matrix':mat}

def dynamic_art():
    hud=p.frames(3715)[0][0];bg=next(c for c in hud if c.get('name')=='hud_bg');score=next(c for c in hud if c.get('name')=='scorebar')
    bars=[]
    for c in p.frames(bg['symbol'])[0][0]:
        if not c.get('name','').startswith('bar_'):continue
        ident=c['name'][4:];mat=compose(bg['matrix'],c['matrix'])
        bars.append({'id':ident,'fill_direction':'right_to_left' if mat[0]<0 else 'left_to_right',**extracted_piece(c['symbol'],1,mat,f'ui_bar_{ident}.png',c.get('color_transform'))})
    for number in (1,2):
        placement=next(c for c in p.frames(score['symbol'])[0][0] if c.get('name')==f'scorebar{number}')
        parent=compose(score['matrix'],placement['matrix'])
        children=p.frames(placement['symbol'])[0][0]
        for childname in ('bar','cap'):
            child=next(c for c in children if c.get('name')==childname);mat=compose(parent,child['matrix'])
            for team in (0,1,2):
                frame=1 if team==0 else team+2
                if childname=='cap':frame=1
                ident=f'scorebar{number}_{team}'+('_cap' if childname=='cap' else '')
                bars.append({'id':ident,'team':team,'fill_direction':'left_to_right',**extracted_piece(child['symbol'],frame,mat,f'ui_bar_{ident}.png')})
    previews=[]
    for label in p.frames(2634)[1]:
        record=extracted_piece(2634,label['frame'],[1,0,0,1,0,0],f'ui_map_{label["name"]}.png');previews.append({'id':label['name'],**record})
    # Head toolbar source sprite includes optional large hover graphics. The
    # actual click surface is its named bt child, not the all-timeline bounds.
    heads=[]
    for c in hud:
        if not c.get('name','').startswith('head'):continue
        children=p.frames(c['symbol'])[0][0];buttonchild=next((b for b in children if b.get('name')=='bt'),None)
        if buttonchild:
            mat=compose(c['matrix'],buttonchild['matrix']);b=p.transformed_bounds(ui_bounds(buttonchild['symbol']),mat)
            heads.append({'name':c['name'],'x':b[0],'y':b[2],'width':b[1]-b[0],'height':b[3]-b[2]})
    return bars,previews,heads


def item_art():
    """Original ItemBox backgrounds/stars, retained in local source units."""
    pieces=[]
    for rarity in range(6):
        scene=UIScene('extract');content=scene.render(2189,rarity+1)
        bounds=ui_bounds(2189);x,y=bounds[0],bounds[2]
        width=math.ceil(bounds[1]-x);height=math.ceil(bounds[3]-y)
        filename=f'ui_item_bg_{rarity}.png'
        p.raster(p.svg_canvas(width,height,content,offset=(-x,-y)),asset_path(filename))
        pieces.append({'id':f'item_bg_{rarity}','image':asset_ref(filename),'width':width,'height':height,'pivot':[-x,-y],'source_symbol':2189,'source_frame':rarity+1,'nodes':[]})
        # Original idle1 vector clipping surface is x[-71,71],y[-40,40].
        filename=f'ui_item_cell_{rarity}.png'
        p.raster(p.svg_canvas(142,80,copy.deepcopy(content),offset=(71,40)),asset_path(filename))
        pieces.append({'id':f'item_cell_{rarity}','image':asset_ref(filename),'width':142,'height':80,'pivot':[71,40],'source_symbol':2189,'source_frame':rarity+1,'nodes':[]})
        filename=f'ui_item_stars_{rarity}.png';content=UIScene('extract').render(2195,rarity+1)
        p.raster(p.svg_canvas(51,10,content),asset_path(filename))
        pieces.append({'id':f'item_stars_{rarity}','image':asset_ref(filename),'width':51,'height':10,'pivot':[0,0],'source_symbol':2195,'source_frame':rarity+1,'nodes':[]})
    # The source detail panel is dynamically filled by ItemBox.InitGun.
    scene=UIScene('extract');content=scene.render(2377,1)
    b=ui_bounds(2377);width=math.ceil(b[1]-b[0]);height=math.ceil(b[3]-b[2]);filename='ui_item_detail.png'
    p.raster(p.svg_canvas(width,height,content,offset=(-b[0],-b[2])),asset_path(filename))
    pieces.append({'id':'item_detail','image':asset_ref(filename),'width':width,'height':height,'pivot':[-b[0],-b[2]],'source_symbol':2377,'source_frame':1,'nodes':scene.nodes(2377,1)})
    for color in range(1,7):
        piece=extracted_piece(2469,color,[1,0,0,1,0,0],f'ui_color_swatch_{color}.png')
        pieces.append({'id':f'color_swatch_{color}',**piece,'pivot':[-piece['x'],-piece['y']],'nodes':[]})
    piece=extracted_piece(2368,1,[1,0,0,1,0,0],'ui_item_upgrade_star.png')
    pieces.append({'id':'item_upgrade_star',**piece,'pivot':[-piece['x'],-piece['y']],'nodes':[]})
    return pieces

def campaign_art():
    """Source placements and independent dynamic markers for Menu.as missions."""
    children=p.frames(2596)[0][0]
    missions=[c for c in children if c['symbol']==2167]
    ordered=list(missions)
    for c in children:
        if c['symbol']==2163:ordered.insert(int(c['name'][1:])-1,c)
    nodes=[{'index':i,'source_symbol':c['symbol'],'source_depth':c['depth'],'challenge':c['symbol']==2163,'x':c['matrix'][4],'y':c['matrix'][5],'prerequisite':i-1 if i else None} for i,c in enumerate(ordered)]
    pieces=[];images={}
    for kind,sid,count in [('mission_dot',2167,3),('challenge_dot',2163,3),('mission_shield',2152,7)]:
        images[kind]=[]
        boxes=[p.transformed_bounds(ui_bounds(c['symbol']),c['matrix']) for f in p.frames(sid)[0] for c in f]
        b=(min(x[0] for x in boxes),max(x[1] for x in boxes),min(x[2] for x in boxes),max(x[3] for x in boxes))
        for frame in range(1,count+1):
            ident=f'{kind}_{frame}';filename='ui_'+ident+'.png';w=math.ceil(b[1]-b[0]);h=math.ceil(b[3]-b[2])
            p.raster(p.svg_canvas(w,h,UIScene('extract').render(sid,frame),offset=(-b[0],-b[2])),asset_path(filename))
            pieces.append({'id':ident,'image':asset_ref(filename),'width':w,'height':h,'pivot':[-b[0],-b[2]],'source_symbol':sid,'source_frame':frame,'nodes':[]});images[kind].append(ident)
        if kind=='mission_dot':
            # Dot frame 2 places pulse 2160 at (0, 0.7); same canvas as the dot.
            images['mission_ring']=[]
            for frame in range(1,len(p.frames(2160)[0])+1):
                ident=f'mission_ring_{frame}';filename='ui_'+ident+'.png'
                p.raster(p.svg_canvas(w,h,UIScene('extract').render(2160,frame),offset=(-b[0],-b[2]+0.7)),asset_path(filename))
                pieces.append({'id':ident,'image':asset_ref(filename),'width':w,'height':h,'pivot':[-b[0],-b[2]],'source_symbol':2160,'source_frame':frame,'nodes':[]});images['mission_ring'].append(ident)
    for ident,sid in [('campaign_background',2593),('campaign_fog',2595)]:
        piece=extracted_piece(sid,1,[1,0,0,1,0,0],'ui_'+ident+'.png')
        pieces.append({'id':ident,**piece,'pivot':[-piece['x'],-piece['y']],'nodes':[]});images[ident]=ident
    size=next(c for c in children if c.get('name')=='sizebox')
    b=p.transformed_bounds(ui_bounds(size['symbol']),size['matrix'])
    return pieces,{'source_symbol':2596,'origin':[10.45,102.0],'size_width':b[1]-b[0],'nodes':nodes,'missions':[{'x':c['matrix'][4],'y':c['matrix'][5]} for c in missions],'images':images,'scroll_rule':'Selected x = clamp(275 - node.x, -size_width + 800, 1). Container y=102. Source mouse drag clamps against contbox.','state_rules':{'available':1,'selected':2,'locked':3,'shield_frame':'completion+1','shield_scale':0.3,'shield_offset':[-0.15,-7],'fog_offset':40,'challenge_line_color':'#ff9900'},'spline_note':'Menu.as supplies these48 mission controls to external SplineMethod.drawSpline at resolution10. Its implementation is not present in the source export.'}


TUTORIAL_HAND=2553


class OverlayScene(UIScene):
    def children(self,sid,frame):
        children=super().children(sid,frame)
        if sid==2408:
            for child in children:
                if child.get('name') in ('hitbox','item','item2'):child['_skip']=True
                if self.screen=='new_class_modal' and child.get('name')=='shine':child['_skip']=True
        if sid==3715:
            # Tutorial labels add display-list depths to the idle HUD. Export
            # those additions only so the active HUD remains live underneath.
            idle_depths={c['depth'] for c in p.frames(sid)[0][0]}
            children=[c for c in children if c['depth'] not in idle_depths]
        if sid==2561:
            # The pointing hands play their own timeline; the runtime draws them.
            for child in children:
                if child['symbol']==TUTORIAL_HAND:child['_skip']=True
        if sid==3731:
            for child in children:
                if child.get('name') in ('icon_class','icon_status'):child['_skip']=True
        return children


def class_large_art():
    """Rasterize class badge vectors for reward and class-unlock presentations."""
    pieces=[]
    for cls in ('eng','med','gun','sni','jug','mer','eli','nin'):
        frame=p.named_frame(2034,cls)
        boxes=[p.transformed_bounds(ui_bounds(c['symbol']),c['matrix']) for c in p.frames(2034)[0][frame-1] if c.get('symbol') in p.LIB.definitions]
        box=(min(b[0] for b in boxes),max(b[1] for b in boxes),min(b[2] for b in boxes),max(b[3] for b in boxes))
        scale=120/max(box[1]-box[0],box[3]-box[2])
        transform=[scale,0,0,scale,64-(box[0]+box[1])/2*scale,64-(box[2]+box[3])/2*scale]
        content=p.element('g',transform='matrix('+' '.join(map(str,transform))+')')
        content.append(UIScene('icon').render(2034,frame))
        svg=p.element('svg',width=384,height=384,viewBox='0 0 128 128');svg.append(content)
        filename='ui_class_large_'+cls+'.png';p.raster(p.ET.tostring(svg),asset_path(filename))
        record={'id':'class_large_'+cls,'image':asset_ref(filename),'width':128,'height':128,'density':3,'pixel_width':384,'pixel_height':384,'pivot':[64,64],'source_symbol':2034,'source_frame':frame,'source_bounds':list(box),'matrix':transform,'nodes':[]}
        pieces.append(record)
        if cls in ('mer','eli'):
            pieces.append(dict(record,id='class_large_'+{'mer':'merc','eli':'elite'}[cls],alias_of=record['id']))
    return pieces


MISSION_CARD_DENSITY=3
# Menu.as:691-760 selects these ItemContainer (symbol2345) labels for
# box_mission.item. gun/txt_title are runtime children and stay unpainted.
MISSION_ITEM_LABELS=('none','random','random2','gold','features')
MISSION_CLASSES=('eng','med','gun','sni','jug','mer','eli','nin')
MISSION_MODES=('dm','tdm','elim','telim','ctf','dom','one','zom','gg','tgg')


class MissionItemScene(UIScene):
    """box_mission.item children with Menu.as runtime selections applied."""
    def __init__(self,icon_frame=None,depths=None):
        super().__init__('extract');self.icon_frame=icon_frame;self.depths=depths

    def children(self,sid,frame):
        children=super().children(sid,frame)
        if sid==2345:
            for c in children:
                name=c.get('name','')
                if name=='classicon' and self.icon_frame:c['_frame']=self.icon_frame
                if name=='classicon' and self.icon_frame:
                    # mission_card_art composites this placement's source
                    # glow once with flash_filter_layer at stage density.
                    c.pop('filters',None)
                if name in ('gun','txt_title') or self.depths is not None and c['depth'] not in self.depths:
                    c['_skip']=True
        return children


def flash_filter_layer(image,flt,density):
    """Outer GlowFilter (type 2) / DropShadowFilter (type 0), one pass.

    Flash filters work in stage pixels and ignore the placement scale. A
    quality-1 blur is one box pass of blur_x by blur_y pixels; strength
    multiplies the blurred alpha before clamping. Not pixel-compared with Flash.
    """
    from PIL import ImageFilter
    if flt['type'] not in (0,2) or flt.get('inner') or flt.get('knockout'):
        raise ValueError(f"Unsupported mission card filter {flt}")
    alpha=image.getchannel('A')
    radius=(max(0,(flt['blur_x']*density-1)/2),max(0,(flt['blur_y']*density-1)/2))
    for _ in range(max(1,flt.get('passes',1))):
        alpha=alpha.filter(ImageFilter.BoxBlur(radius))
    r,g,b,a=flt['color_rgba']
    alpha=alpha.point(lambda v:min(255,round(v*flt['strength']*a/255)))
    layer=p.Image.new('RGBA',image.size,(r,g,b,0));layer.putalpha(alpha)
    if flt['type']==0:
        distance=flt['distance']*density;angle=flt['angle_radians']
        shifted=p.Image.new('RGBA',image.size,(r,g,b,0))
        shifted.paste(layer,(round(distance*math.cos(angle)),round(distance*math.sin(angle))))
        layer=shifted
    return layer


def _mission_raster(content,box,density):
    import tempfile
    width=math.ceil(box[1]-box[0]);height=math.ceil(box[3]-box[2])
    root=p.element('svg',width=width*density,height=height*density,viewBox=f'0 0 {width} {height}')
    group=p.element('g',transform=f'translate({-box[0]} {-box[2]})');group.append(copy.deepcopy(content));root.append(group)
    # resvg rejects groups inside SVG1 clipPath (the blueprint mask, symbol2056).
    # An alpha mask keeps the same SWF clip coverage in both rasterizers; the
    # only mission card clip shape is filled opaque white.
    for node in root.iter():
        if node.tag==f'{{{p.NS}}}clipPath':
            node.tag=f'{{{p.NS}}}mask';node.attrib.pop('clipPathUnits',None)
            node.attrib.update({'mask-type':'alpha','maskUnits':'userSpaceOnUse','x':'-10000','y':'-10000','width':'20000','height':'20000'})
        if 'clip-path' in node.attrib:
            node.set('mask',node.attrib.pop('clip-path'))
    # Cairo writes a PNG before Pillow composites its Flash filter. Keep that
    # scratch file on the workspace volume: restricted Windows Temp locations
    # can reject Cairo's write and even TemporaryDirectory cleanup.
    with tempfile.TemporaryDirectory(dir=scratch_dir()) as folder:
        target=Path(folder)/'piece.png';p.raster(p.ET.tostring(root),target)
        with p.Image.open(target) as image:
            return image.convert('RGBA')


def _mission_piece(ident,layers,box,density,**meta):
    """Composite [(content, filters)] bottom-up; filtered layers get outer filters."""
    width=math.ceil(box[1]-box[0]);height=math.ceil(box[3]-box[2])
    out=p.Image.new('RGBA',(width*density,height*density))
    for content,filters in layers:
        image=_mission_raster(content,box,density)
        for flt in filters:
            out=p.Image.alpha_composite(out,flash_filter_layer(image,flt,density))
        out=p.Image.alpha_composite(out,image)
    filename=f'ui_{ident}.png';out.save(asset_path(filename))
    return {'id':ident,'image':asset_ref(filename),'width':width,'height':height,'density':density,
            'pixel_width':width*density,'pixel_height':height*density,'pivot':[-box[0],-box[2]],'nodes':[],**meta}


def mission_blueprint_weapons():
    """Stats_Missions blueprint rewards: the rewards.push pool, in source order.

    Stats_Missions.setDefaultRewards gives these to empty (0) reward slots;
    explicit addItem reward arrays name classes, heroes, random2 or funds only.
    """
    text=(p.SOURCE/'scripts/Stats_Missions.as').read_text(encoding='utf8')
    return [name for line in text.splitlines() if line.strip().startswith('rewards.push(')
            for name in re.findall(r'"([^"]+)"',line)]


def mission_blueprint_art(density):
    """ItemContainer "blueprint" (frame 9) per pool weapon, Menu.as:744-760.

    Menu.as shows GunMC at the weapon frame with gun.x/y = -reg_menu*scale and
    sets txt_title to "BLUEPRINT " + Stats_Guns.i (index among type<11 guns).
    Depth19 repeats symbol2335 with blend mode 10 (INVERT) over every lower
    depth, which turns the yellow card, gun and black/white-glow title into the
    blue blueprint seen in the source frame export. All lower depths share the
    symbol2056 clip (clip_depth21).
    """
    from PIL import ImageDraw,ImageChops
    from prepare_catalog_weapons import catalog
    frame=p.named_frame(2345,'blueprint');children=p.frames(2345)[0][frame-1]
    depth={c.get('name') or f"d{c['depth']}":c for c in children}
    invert=next(c for c in children if c.get('blend_mode')==10)
    gun=depth['gun'];title=depth['txt_title']
    if invert['depth']<=max(gun['depth'],title['depth']) or invert['symbol']!=2335:
        raise ValueError('ItemContainer blueprint invert layer changed')
    below={c['depth'] for c in children if c['depth']<invert['depth'] and c.get('name') not in ('gun','txt_title')}
    boxes=[p.transformed_bounds(ui_bounds(c['symbol']),c['matrix']) for c in children if c.get('name') not in ('gun','txt_title')]
    box=(math.floor(min(b[0] for b in boxes))-2,math.ceil(max(b[1] for b in boxes))+2,
         math.floor(min(b[2] for b in boxes))-2,math.ceil(max(b[3] for b in boxes))+2)
    width=math.ceil(box[1]-box[0]);height=math.ceil(box[3]-box[2])
    background=_mission_raster(MissionItemScene(depths=below).render(2345,frame),box,density)
    clip_depth={c['depth'] for c in children if c.get('clip_depth')}
    coverage=_mission_raster(MissionItemScene(depths=clip_depth|{invert['depth']}).render(2345,frame),box,density).getchannel('A')
    field,info=text_info(title['symbol'])
    font=ImageFont.truetype(str(next((p.SOURCE/'fonts').glob(f"{info['font']}_*.ttf"))),round(info['font_size']*density))
    guns=[a[1] for a in catalog() if a[0]<11]
    def piece(ident,weapon=None):
        image=background.copy()
        if weapon:
            gframe=p.named_frame(844,weapon)
            reg=next(c for c in p.frames(844)[0][gframe-1] if c.get('name')=='reg_menu')['matrix']
            s=math.hypot(gun['matrix'][0],gun['matrix'][1])
            art=p.Scene(weapon=weapon,include_gun_parts=True).render(844,gframe,skin=True)
            p.apply_color(art,gun.get('color_transform',p.IDENTITY_COLOR))
            group=p.element('g',transform=f"matrix({s} 0 0 {s} {-reg[4]*s} {-reg[5]*s})");group.append(art)
            layer=_mission_raster(group,box,density)
            # Text field: two-pixel Flash gutter, right aligned, source colour.
            text=p.Image.new('RGBA',image.size);draw=ImageDraw.Draw(text)
            x=(title['matrix'][4]+field[1]-2-box[0])*density;y=(title['matrix'][5]+field[2]+2-box[2])*density
            draw.text((x,y),f'BLUEPRINT {guns.index(weapon)}',font=font,fill=info['color'],anchor='ra')
            for content in (layer,text):
                for flt in (title.get('filters',[]) if content is text else []):
                    glow=flash_filter_layer(content,flt,density)
                    glow.putalpha(ImageChops.multiply(glow.getchannel('A'),coverage));image=p.Image.alpha_composite(image,glow)
                content.putalpha(ImageChops.multiply(content.getchannel('A'),coverage))
                image=p.Image.alpha_composite(image,content)
        rgb=image.convert('RGB');inverted=ImageChops.invert(rgb)
        result=p.Image.composite(inverted,rgb,coverage).convert('RGBA');result.putalpha(image.getchannel('A'))
        filename=f'ui_{ident}.png';result.save(asset_path(filename))
        return {'id':ident,'image':asset_ref(filename),'width':width,'height':height,'density':density,
                'pixel_width':width*density,'pixel_height':height*density,'pivot':[-box[0],-box[2]],'nodes':[],
                'source_symbol':2345,'source_frame':frame,'source_label':'blueprint','weapon':weapon,
                'source_title':f'BLUEPRINT {guns.index(weapon)}' if weapon else None,
                'compositing':'depth19 symbol2335 blend mode 10 (INVERT) applied over clipped lower depths'}
    pieces=[piece('mission_item_blueprint')]
    for weapon in dict.fromkeys(mission_blueprint_weapons()):
        pieces.append(piece(f"mission_item_blueprint_{re.sub('[^a-z0-9]','',weapon.lower())}",weapon))
    return pieces


def mission_card_art():
    """Dynamic box_mission (symbol2675) art: item reward frames and mc_mode.

    Pieces are registered in their source local units: item pieces around the
    box_mission.item origin, mode pieces around mc_mode's origin at its x2 scale.
    Source filters are baked so the runtime draws no substitute boxes.
    """
    density=MISSION_CARD_DENSITY;pieces=[]
    item_frames=p.frames(2345)[0]
    def frame_box(frame,pad):
        boxes=[p.transformed_bounds(ui_bounds(c['symbol']),c['matrix']) for c in item_frames[frame-1]
               if c.get('symbol') in p.LIB.definitions and c.get('name') not in ('gun','txt_title')]
        return (math.floor(min(b[0] for b in boxes))-pad,math.ceil(max(b[1] for b in boxes))+pad,
                math.floor(min(b[2] for b in boxes))-pad,math.ceil(max(b[3] for b in boxes))+pad)
    for label in MISSION_ITEM_LABELS:
        frame=p.named_frame(2345,label)
        pieces.append(_mission_piece(f'mission_item_{label}',[(MissionItemScene().render(2345,frame),[])],
            frame_box(frame,2),density,source_symbol=2345,source_frame=frame,source_label=label))
    for label,role in (('class2','New Class'),('class3','Unique Hero')):
        frame=p.named_frame(2345,label)
        icon=next(c for c in item_frames[frame-1] if c.get('name')=='classicon')
        filters=icon.get('filters',[]);pad=math.ceil(max([f['blur_x'] for f in filters]+[0]))+2
        for cls in MISSION_CLASSES:
            icon_frame=p.named_frame(2034,cls)
            # Class icon frames differ from the default timeline frame bounds.
            box=frame_box(frame,pad)
            layers=[(MissionItemScene(icon_frame,{icon['depth']}).render(2345,frame),filters),
                    (MissionItemScene(icon_frame,{c['depth'] for c in item_frames[frame-1]}-{icon['depth']}).render(2345,frame),[])]
            pieces.append(_mission_piece(f'mission_item_{label}_{cls}',layers,box,density,source_symbol=2345,
                source_frame=frame,source_label=label,source_class_frame=icon_frame,source_role=role,
                source_filters=filters))
    pieces.extend(mission_blueprint_art(density))
    placement=next(c for c in p.frames(2675)[0][0] if c.get('name')=='mc_mode')
    filters=placement.get('filters',[]);scale=placement['matrix'][0]
    pad=math.ceil(max([f['blur_x']+f.get('distance',0) for f in filters]+[0]))+2
    for mode in MISSION_MODES:
        frame=p.named_frame(2034,mode)
        boxes=[p.transformed_bounds(ui_bounds(c['symbol']),compose([scale,0,0,scale,0,0],c['matrix'])) for c in p.frames(2034)[0][frame-1] if c.get('symbol') in p.LIB.definitions]
        box=(math.floor(min(b[0] for b in boxes))-pad,math.ceil(max(b[1] for b in boxes))+pad,
             math.floor(min(b[2] for b in boxes))-pad,math.ceil(max(b[3] for b in boxes))+pad)
        content=p.element('g',transform=f'matrix({scale} 0 0 {scale} 0 0)');content.append(UIScene('icon').render(2034,frame))
        pieces.append(_mission_piece(f'mission_mode_{mode}',[(content,filters)],box,density,source_symbol=2034,
            source_frame=frame,source_parent_symbol=2675,source_placement='box_mission.mc_mode',
            source_scale=scale,source_filters=filters))
    return pieces


def unlock_shine_art(placement):
    sid=placement['symbol']
    matrix=placement['matrix']
    piece=extracted_piece(sid,1,matrix,'ui_unlock_shine.png',placement.get('color_transform'))
    angles=[math.atan2(frame[0]['matrix'][1],frame[0]['matrix'][0]) for frame in p.frames(sid)[0]]
    return {'id':'unlock_shine',**piece,'pivot':[matrix[4]-piece['x'],matrix[5]-piece['y']],
            'angles':angles,'nodes':[]}


def overlay_plate(name,sid,frame):
    scene=OverlayScene(name);filename='ui_'+name+'.png'
    plate_raster(scene.render(sid,frame),filename)
    record={'id':name,'image':asset_ref(filename),**PLATE_META,'source_symbol':sid,'source_frame':frame,'nodes':scene.nodes(sid,frame)}
    if sid==2561:
        record['hands']=[c['matrix'] for c in p.frames(sid)[0][frame-1] if c['symbol']==TUTORIAL_HAND]
    return record


def getitem_spinner_art():
    """GetItem's waiting wheel (2390 turning shape 2389) at its placed size."""
    sid=2390;scale=next(c for c in p.frames(2408)[0][5] if c['symbol']==sid)['matrix'][0];density=3
    box=[v*scale for v in p.bounds(2389,1)];width=math.ceil(box[1]-box[0]);height=math.ceil(box[3]-box[2]);filename='ui_getitem_spinner.png'
    root=p.element('svg',width=width*density,height=height*density,viewBox=f'{box[0]} {box[2]} {width} {height}')
    wrapper=p.element('g',transform=f'scale({scale})');wrapper.append(UIScene('extract').render(sid,1));root.append(wrapper)
    p.raster(p.ET.tostring(root),asset_path(filename))
    return {'id':'getitem_spinner','image':asset_ref(filename),'width':width,'height':height,'density':density,
            'pixel_width':width*density,'pixel_height':height*density,'pivot':[-box[0],-box[2]],
            'angles':[math.atan2(f[0]['matrix'][1],f[0]['matrix'][0]) for f in p.frames(sid)[0]],
            'source_symbol':sid,'source_frame':1,'nodes':[]}


def tutorial_hand_art():
    """The hand of Menu.tutorial and how far it slides on each timeline frame."""
    timeline=p.frames(TUTORIAL_HAND)[0];box=p.bounds(TUTORIAL_HAND,1);density=3
    width=math.ceil(box[1]-box[0]);height=math.ceil(box[3]-box[2]);filename='ui_tutorial_hand.png'
    root=p.element('svg',width=width*density,height=height*density,viewBox=f'{box[0]} {box[2]} {width} {height}')
    root.append(UIScene('extract').render(TUTORIAL_HAND,1));p.raster(p.ET.tostring(root),asset_path(filename))
    first=timeline[0][0]['matrix'][4]
    return {'id':'tutorial_hand','image':asset_ref(filename),'width':width,'height':height,'density':density,
            'pixel_width':width*density,'pixel_height':height*density,'pivot':[-box[0],-box[2]],
            'slide':[round(frame[0]['matrix'][4]-first,2) for frame in timeline],
            'source_symbol':TUTORIAL_HAND,'source_frame':1,'nodes':[]}


def reference_art():
    """Source overlay states used by the welcome, recruit and tutorial flow."""
    pieces=[]
    scene=UIScene('missions');scene.hide_knight_claim=True
    box=(422.,501.,505.,572.)
    # Re-render the actual background under the conditional claim button.
    # Source hides the button after SD.gotAkq without removing the Knight ad.
    root=p.element('svg',width=(box[1]-box[0])*2,height=(box[3]-box[2])*2,
                   viewBox=f'{box[0]} {box[2]} {box[1]-box[0]} {box[3]-box[2]}')
    root.append(scene.render(2913,p.named_frame(2913,'missions')))
    filename='ui_mission_claimed_footer.png';p.raster(p.ET.tostring(root),asset_path(filename))
    pieces.append({'id':'mission_claimed_footer','image':asset_ref(filename),'width':box[1]-box[0],
                   'height':box[3]-box[2],'density':2,'pixel_width':(box[1]-box[0])*2,
                   'pixel_height':(box[3]-box[2])*2,'pivot':[-box[0],-box[2]],'nodes':[]})
    for name,sid,frame in [
        *[(f'menu_tutorial_{i}',2561,i) for i in range(1,7)],
        *[(f'hud_{label}',3715,p.named_frame(3715,label)) for label in ('tutmove','tutswitch','tutstreak','tutmember')],
        ('recruit_modal',2408,148),('recruit_modal_error',2408,149),('dismiss_modal',2408,171),('new_class_modal',2408,137),
    ]:
        record=overlay_plate(name,sid,frame)
        if name=='new_class_modal':
            shine=next(c for c in p.frames(2408)[0][frame-1] if c.get('name')=='shine')
            pieces.append(unlock_shine_art(shine))
            placement=next(c for c in p.frames(2408)[0][frame-1] if c.get('name')=='item2')
            icon=next(c for c in p.frames(2345)[0][14] if c.get('name')=='classicon')
            mat=compose(placement['matrix'],icon['matrix']);b=p.transformed_bounds(ui_bounds(2034),mat)
            record['nodes'].append({'name':'item2.classicon','x':b[0],'y':b[2],'width':b[1]-b[0],'height':b[3]-b[2],'symbol':2034,'kind':'sprite','matrix':mat,'hidden':True})
            source=(p.SOURCE/'scripts/Stats_Classes.as').read_text(encoding='utf8')
            record['class_text']={}
            for cls,title,desc in re.findall(r'addItem\("([^"\n]+)","([^"\n]+)"[^\n]*,"((?:[^"\\]|\\.)*)"\);',source):
                desc=desc.replace("\\'","'")
                record['class_text'][cls]={'name':title,'title':f'New Class: {title}!','description':f'{title}s can now be randomly recruited from the Heroes menu! {desc}'}
        pieces.append(record)
    pieces.extend((tutorial_hand_art(),getitem_spinner_art()))
    for name,sid,frame in [('options_back',2584,1),('options_confirm',2338,1)]:
        piece=extracted_piece(sid,frame,[1,0,0,1,0,0],'ui_'+name+'.png')
        pieces.append({'id':name,**piece,'pivot':[-piece['x'],-piece['y']],'nodes':[]})
    for label in p.frames(3731)[1]:
        name='score_row_'+label['name'];filename='ui_'+name+'.png';scene=OverlayScene(name)
        p.raster(p.svg_canvas(311,16,scene.render(3731,label['frame'])),asset_path(filename))
        pieces.append({'id':name,'image':asset_ref(filename),'width':311,'height':16,'pivot':[0,0],'source_symbol':3731,'source_frame':label['frame'],'nodes':scene.nodes(3731,label['frame'])})
    for frame in (1,2):
        name=f'postgame_squad_{frame}'
        record=extracted_piece(2083,frame,[1,0,0,1,0,0],f'ui_{name}.png')
        pieces.append({'id':name,**record,'pivot':[-record['x'],-record['y']],'nodes':[]})
    back=next(c for c in p.frames(2106)[0][0] if c.get('name')=='bt_back')
    record=extracted_piece(back['symbol'],1,back['matrix'],'ui_postgame_back.png',back.get('color_transform'))
    pieces.append({'id':'postgame_back',**record,'pivot':[-record['x'],-record['y']],'nodes':[]})
    for name,text,sid in [('result_victory','VICTORY',3711),('result_defeat','DEFEAT',3711),('result_draw','DRAW',3711),('postgame_title','BATTLE RESULTS',2054)]:
        box,info=text_info(sid);scale=3;width=math.ceil(box[1]-box[0]);height=math.ceil(box[3]-box[2])
        fontpath=next((p.SOURCE/'fonts').glob(f"{info['font']}_*.ttf"));font=ImageFont.truetype(str(fontpath),round(info['font_size']*scale))
        im=p.Image.new('RGBA',(width*scale,height*scale));draw=ImageDraw.Draw(im)
        # Dynamic Flash center-aligned text fields keep the source field width.
        color='#ffcc99' if name=='result_defeat' else '#ccffff' if name.startswith('result_') else info['color']
        draw.text((width*scale/2,-box[2]*scale),text,anchor='mt',font=font,fill=color)
        im=im.resize((width,height),p.Image.Resampling.LANCZOS)
        ink=im.getbbox() or (0,0,width,height);im=im.crop(ink)
        filename='ui_'+name+'.png';im.save(asset_path(filename))
        pieces.append({'id':name,'image':asset_ref(filename),'width':im.width,'height':im.height,'pivot':[-box[0]-ink[0],-box[2]-ink[1]],'source_field_bounds':box,'source_ink_bounds':list(ink),'source_symbol':sid,'source_frame':1,'nodes':[]})
    return pieces

def icon_art():
    # The source glyphs are only about 12 units wide but HUD.Init draws class
    # badges at 4.0769x. Rasterizing at 1x erased their negative spaces before
    # the runtime enlarged them (Domination became a solid two-color square).
    icons=[];density=4
    for label in p.frames(2034)[1]:
        name=label['name'];filename=f'ui_icon_{name}.png';scene=UIScene('icon')
        root=p.element('svg',width=64*density,height=64*density,viewBox='0 0 64 64')
        group=p.element('g',transform='translate(32 32)');group.append(scene.render(2034,label['frame']));root.append(group)
        p.raster(p.ET.tostring(root),asset_path(filename))
        im=p.Image.open(asset_path(filename)).convert('RGBA');box=im.getbbox() or (127,127,129,129)
        im=im.crop(box);im.save(asset_path(filename))
        icons.append({'id':name,'image':asset_ref(filename),'width':im.width,'height':im.height,'density':density,'pivot':[32*density-box[0],32*density-box[1]],'source_symbol':2034,'source_frame':label['frame']})
    return icons


def hud_objective_art():
    """Hud.flag1/2/3 symbol3609, including exact dynamic letter bounds."""
    pieces=[];sid=3609;density=3
    box=p.timeline_bounds(sid);width=math.ceil(box[1]-box[0]);height=math.ceil(box[3]-box[2])
    for frame in (1,2,3,5,6,10,11):
        scene=UIScene('extract');filename=f'ui_hud_flag_{frame}.png'
        root=p.element('svg',width=width*density,height=height*density,viewBox=f'0 0 {width} {height}')
        group=p.element('g',transform=f'translate({-box[0]} {-box[2]})');group.append(scene.render(sid,frame));root.append(group)
        p.raster(p.ET.tostring(root),asset_path(filename))
        pieces.append({'id':f'hud_flag_{frame}','image':asset_ref(filename),'width':width,'height':height,'density':density,'pixel_width':width*density,'pixel_height':height*density,'pivot':[-box[0],-box[2]],'source_symbol':sid,'source_frame':frame,'nodes':scene.nodes(sid,frame)})
    return pieces


def hud_extra_art():
    """Hud clips the HUD plate hides: mc_streakarrow (3570, with its
    #ffcc00/50% ColorTransform from the Hud display list), the start brush
    stroke (shape 227, Hud frames 9-68), mc_speak's bubble (shape 3618) and
    the bt_select button (3616). Registration is kept in `pivot`."""
    hud=p.frames(3715)[0][0]
    arrow=next(c for c in hud if c.get('name')=='mc_streakarrow')
    specs=[('hud_streakarrow',3570,1,arrow.get('color_transform')),
           ('hud_start_brush',227,1,None),
           ('hud_speak_bubble',3618,1,None),
           ('hud_select',3616,1,None)]
    pieces=[];density=3
    for ident,sid,frame,color in specs:
        box=p.timeline_bounds(sid) if p.LIB.definitions[sid][0]==39 else ui_bounds(sid)
        width=math.ceil(box[1]-box[0]);height=math.ceil(box[3]-box[2])
        scene=UIScene('extract');filename=f'ui_{ident}.png'
        content=scene.render(sid,frame)
        if color:p.apply_color(content,color)
        root=p.element('svg',width=width*density,height=height*density,viewBox=f'0 0 {width} {height}')
        group=p.element('g',transform=f'translate({-box[0]} {-box[2]})');group.append(content);root.append(group)
        p.raster(p.ET.tostring(root),asset_path(filename))
        pieces.append({'id':ident,'image':asset_ref(filename),'width':width,'height':height,'density':density,'pixel_width':width*density,'pixel_height':height*density,'pivot':[-box[0],-box[2]],'source_symbol':sid,'source_frame':frame,'nodes':[]})
    return pieces


def store_lamp_composite(plate, lamp, origin, density=2):
    """Bake source sRGB alpha on its static Store background.

    Bevy blends sprites in linear space; drawing the translucent lamp directly
    brightens its glows. An opaque local patch retains source-style sRGB alpha
    without changing the renderer's behavior for other sprites. Sample the
    background at the fractional source registration instead of rounding it.
    """
    x,y=origin
    background=plate.convert('RGBA').transform(lamp.size,p.Image.Transform.AFFINE,
        (1,0,x*density,0,1,y*density),resample=p.Image.Resampling.BICUBIC)
    return p.Image.alpha_composite(background,lamp.convert('RGBA'))


def store_timeline_art():
    """Store lamp symbol2722; common viewport bounds avoid jitter.

    Keep the historical store_keeper_* resource IDs for runtime compatibility;
    the shopkeeper is static art in the Store plate, not this animation.
    """
    sid=2722
    placement=next(c for c in p.frames(2913)[0][p.named_frame(2913,'store')-1] if c.get('symbol')==sid)
    mat=placement['matrix']
    boxes=[p.transformed_bounds(ui_bounds(c['symbol']),compose(mat,c['matrix']))
           for frame in p.frames(sid)[0] for c in frame if c.get('symbol') in p.LIB.definitions]
    box=(min(b[0] for b in boxes),max(b[1] for b in boxes),min(b[2] for b in boxes),max(b[3] for b in boxes))
    width=math.ceil(box[1]-box[0]);height=math.ceil(box[3]-box[2]);pieces=[]
    with p.Image.open(asset_path('ui_store.png')) as image:
        plate=image.convert('RGBA')
    for frame in range(1,len(p.frames(sid)[0])+1):
        filename=f'ui_store_keeper_{frame}.png'
        group=p.element('g',transform='matrix('+' '.join(map(str,mat))+')')
        group.append(UIScene('extract').render(sid,frame))
        root=p.element('svg',width=width*2,height=height*2,viewBox=f'0 0 {width} {height}')
        offset=p.element('g',transform=f'translate({-box[0]} {-box[2]})');offset.append(group);root.append(offset)
        lamp=p.Image.open(io.BytesIO(p.svg_to_png(bytestring=p.ET.tostring(root)))).convert('RGBA')
        store_lamp_composite(plate,lamp,(box[0],box[2])).save(asset_path(filename))
        pieces.append({'id':f'store_keeper_{frame}','image':asset_ref(filename),'width':width,'height':height,
                       'density':2,'pixel_width':width*2,'pixel_height':height*2,'pivot':[-box[0],-box[2]],
                       'source_symbol':sid,'source_frame':frame,'source_parent_symbol':2913,'source_parent_frame':26,
                       'source_matrix':mat,'fps':30,'loop':True,'source_role':'jackpot_lamp_animation',
                       'compositing':'sRGB alpha baked over ui_store.png; opaque patch avoids linear runtime glow brightening',
                       'nodes':[]})
    return pieces


TITLE_FRAME=13
TITLE_DENSITY=PLATE_DENSITY
TITLE_SHEET_COLUMNS=8


def title_actor_symbols():
    """Logo_Splash (symbol232) children with their own looping timeline."""
    return {c['symbol'] for c in p.frames(232)[0][TITLE_FRAME-1]
            if p.LIB.definitions.get(c.get('symbol'),(0,))[0]==39 and len(p.frames(c['symbol'])[0])>1}


def title_actor_layers():
    """Each hero is a rim-lit copy then a near-black copy of one symbol (depth order)."""
    actors=[c for c in p.frames(232)[0][TITLE_FRAME-1] if c.get('symbol') in title_actor_symbols()]
    layers=[]
    for c in actors:
        if layers and layers[-1][-1]['symbol']==c['symbol'] and len(layers[-1])==1:layers[-1].append(c)
        else:layers.append([c])
    return layers


class TitleActorScene(UIScene):
    """symbol232 reduced to one hero layer at a given child frame."""
    def __init__(self,layer,frame):
        super().__init__('extract');self.layer={c['depth'] for c in layer};self.actor_frame=frame

    def children(self,sid,frame):
        children=super().children(sid,frame)
        if sid==232:
            for c in children:
                if c['depth'] in self.layer:c['_frame']=self.actor_frame
                else:c['_skip']=True
        return children


def title_actor_art():
    """Logo_Splash heroes (symbols 186/195/203/210/221) as one frame sheet per layer.

    Frame 13 stops the splash timeline, but each hero child keeps looping its
    own 65-77 frame idle. Layers are cropped to the 800x600 stage (the
    symbol174 mask); cells share one viewport per layer so frames do not jitter.
    """
    import tempfile
    pieces=[]
    for index,layer in enumerate(title_actor_layers(),1):
        sid=layer[0]['symbol'];count=len(p.frames(sid)[0])
        boxes=[p.transformed_bounds(p.timeline_bounds(sid),c['matrix']) for c in layer]
        box=(max(0,math.floor(min(b[0] for b in boxes))),min(800,math.ceil(max(b[1] for b in boxes))),
             max(0,math.floor(min(b[2] for b in boxes))),min(600,math.ceil(max(b[3] for b in boxes))))
        width=box[1]-box[0];height=box[3]-box[2];cw=width*TITLE_DENSITY;ch=height*TITLE_DENSITY
        columns=min(TITLE_SHEET_COLUMNS,count);rows=math.ceil(count/columns)
        sheet=p.Image.new('RGBA',(columns*cw,rows*ch))
        with tempfile.TemporaryDirectory(dir=scratch_dir()) as tmp:
            for frame in range(1,count+1):
                root=p.element('svg',width=cw,height=ch,viewBox=f'{box[0]} {box[2]} {width} {height}')
                root.append(TitleActorScene(layer,frame).render(232,TITLE_FRAME))
                path=Path(tmp)/f'title_actor_{index}_{frame}.png';p.raster(p.ET.tostring(root),path)
                with p.Image.open(path) as image:
                    sheet.paste(image.convert('RGBA'),((frame-1)%columns*cw,(frame-1)//columns*ch))
        filename=f'ui_title_actor_{index}.png';sheet.save(asset_path(filename))
        pieces.append({'id':f'title_actor_{index}','image':asset_ref(filename),'width':width,'height':height,
                       'density':TITLE_DENSITY,'pixel_width':sheet.width,'pixel_height':sheet.height,
                       'cell_pixel_width':cw,'cell_pixel_height':ch,'pivot':[-box[0],-box[2]],
                       'frames':count,'columns':columns,'fps':30,'loop':True,
                       'source_symbol':sid,'source_parent_symbol':232,'source_parent_frame':TITLE_FRAME,
                       'source_depths':[c['depth'] for c in layer],'source_matrices':[c['matrix'] for c in layer],
                       'source_role':'title_hero_idle_loop','nodes':[]})
        print('UI title actor',index,sid,count,flush=True)
    return pieces


def hover_art(screens,tinted_only=False):
    """Raster exact SWF over/down states as small composited plate patches.

    `tinted_only` limits the work to buttons whose placement has its own tint.

    Replacing the up-state subtree before rasterizing also removes its pixels
    when the down state shrinks. Keeping the scene behind the button prevents
    the idle artwork from ghosting through transparent hover artwork.
    """
    pieces=[]
    for screen in screens:
        nodes=[n for n in screen.get('nodes',[]) if n.get('kind')=='button'
               and (not n.get('hidden') or screen['id']=='postgame' and n.get('name')=='bt_back') and 0<=n['x']<800 and 0<=n['y']<600
               and n['width']>0 and n['height']>0]
        if not nodes:continue
        scene=UIScene(screen['id']);scene.show_postgame_back=True
        content=scene.render(screen['source_symbol'],screen['source_frame'])
        for node in nodes:
            sid=node['symbol'];name=node['name'];mat=node['matrix']
            target=next((g for g in content.iter() if g.get('data-ui-button')==name),None)
            if target is None:continue
            tint=scene.button_colors.get(name,p.IDENTITY_COLOR)
            if tinted_only and tint==p.IDENTITY_COLOR:continue
            boxes=[p.transformed_bounds(ui_bounds(child['symbol']),compose(mat,child['matrix']))
                   for state in (1,2,4) for child in button(sid,state)]
            if not boxes:continue
            x=max(0,math.floor(min(b[0] for b in boxes))-2);y=max(0,math.floor(min(b[2] for b in boxes))-2)
            width=min(800,math.ceil(max(b[1] for b in boxes))+2)-x
            height=min(600,math.ceil(max(b[3] for b in boxes))+2)-y
            if width<=0 or height<=0:continue
            original=copy.deepcopy(list(target))
            record={'screen':screen['id'],'name':name,'source_symbol':sid,'source_matrix':mat,
                    'hit_rect':[node[k] for k in ('x','y','width','height')],
                    'rect':[x,y,width,height],'density':2}
            for state,label in ((2,'over'),(4,'down')):
                state_scene=UIScene(screen['id']);state_scene.button_states[sid]=state
                art=state_scene.render(sid)
                # The placement's own tint colors every SimpleButton state.
                p.apply_color(art,tint)
                # Menu.Init colors the current navigation tab gold. The same
                # inherited transform applies to every SimpleButton state.
                selected={'heroesInv':'heroes','workshopInv':'workshop','deploy':'missions',
                          'deploy_picker':'missions','custom':'missions','custom_code':'missions'}.get(scene.screen,scene.screen)
                if name=='bt_'+selected:p.apply_color(art,{'mult':[0,0,0,1],'add':[255,204,0,0]})
                target[:]=[art]
                root=p.element('svg',width=width*2,height=height*2,viewBox=f'{x} {y} {width} {height}')
                root.append(content)
                filename=f'ui_hover_{screen["id"]}_{name.replace(".","_")}_{label}.png'
                p.raster(p.ET.tostring(root),asset_path(filename));record[label]=asset_ref(filename)
            target[:]=original
            pieces.append(record)
        print('UI hover',screen['id'],flush=True)
    return pieces


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--overlays-only',action='store_true',help='Refresh HUD/PostGame plates and source overlay pieces in an existing catalog')
    parser.add_argument('--mission-card-only',action='store_true',help='Refresh source mission reward/icon pieces in an existing catalog')
    parser.add_argument('--menu-fixes-only',action='store_true',help='Refresh offline menu plates, fixed button labels and matching hover states')
    args=parser.parse_args()
    if args.menu_fixes_only:
        catalog=json.loads(asset_path('ui.json').read_text(encoding='utf8'))
        changed=[]
        for record in catalog['screens']:
            sid=record.get('source_symbol');frame=record.get('source_frame',1)
            if sid not in (2913,232,2675) or (record.get('width'),record.get('height'))!=(800,600):continue
            scene=UIScene(record['id'])
            plate_raster(scene.render(sid,frame),record['image'].split('/')[-1])
            record['nodes']=scene.nodes(sid,frame);changed.append(record)
            print('Offline menu',record['id'],flush=True)
        pieces=reference_art()
        ids={p['id'] for p in pieces}
        catalog['screens']=[p for p in catalog['screens'] if p['id'] not in ids]+pieces
        names={p['id'] for p in changed}|ids
        catalog['hover_buttons']=[b for b in catalog['hover_buttons'] if b['screen'] not in names]+hover_art(changed+[p for p in pieces if p['id'] in ('recruit_modal','recruit_modal_error','dismiss_modal','postgame','pause')])
        p.dump(asset_path('ui.json'),catalog)
        # Refresh the standalone Dismiss button without replacing unrelated
        # Heroes/ItemBox/match catalogs generated by their own converters.
        import prepare_ui_panels as panels
        pieces=[panels.symbol_piece('heroes_dismiss',2446),panels.symbol_piece('heroes_dismiss_over',2446,state=2)]
        piece=panels.symbol_piece('heroes_dismiss_source',2446)
        pieces.append(panels.stage_alias(piece,'hero_dismiss',[682.3,468.25]))
        scene=UIScene('heroes')
        footer=panels.raster_piece('menu_footer',scene.render(2913,p.named_frame(2913,'heroes')),(0,800,572,600))
        footer.update(id='menu_footer',nodes=[]);pieces.append(footer)
        data=json.loads(asset_path('ui_panels.json').read_text(encoding='utf8'));ids={p['id'] for p in pieces}
        data['screens']=[p for p in data['screens'] if p['id'] not in ids]+pieces
        p.dump(asset_path('ui_panels.json'),data)
        return
    if args.mission_card_only:
        catalog=json.loads(asset_path('ui.json').read_text(encoding='utf8'))
        pieces=mission_card_art();changed={piece['id'] for piece in pieces}
        catalog['screens']=[piece for piece in catalog['screens'] if piece['id'] not in changed]+pieces
        p.dump(asset_path('ui.json'),catalog)
        print('Refreshed mission card pieces',len(pieces),flush=True)
        return
    if args.overlays_only:
        catalog=json.loads(asset_path('ui.json').read_text(encoding='utf8'))
        pieces=[]
        for name,sid,frame in [('pause',3715,8),('end',3715,101),('postgame',2106,1)]:
            scene=UIScene(name);filename=f'ui_{name}.png'
            plate_raster(scene.render(sid,frame),filename)
            pieces.append({'id':name,'image':asset_ref(filename),**PLATE_META,'source_symbol':sid,'source_frame':frame,'nodes':scene.nodes(sid,frame)})
        pieces.extend(reference_art())
        changed={piece['id'] for piece in pieces}
        catalog['screens']=[piece for piece in catalog['screens'] if piece['id'] not in changed]+pieces
        hover_ids=('pause','end','postgame','recruit_modal','recruit_modal_error','dismiss_modal')
        hover_screens=[piece for piece in pieces if piece['id'] in hover_ids]
        catalog['hover_buttons']=[button for button in catalog.get('hover_buttons',[]) if button['screen'] not in hover_ids]+hover_art(hover_screens)
        p.dump(asset_path('ui.json'),catalog)
        print('Refreshed source overlays',len(pieces),flush=True)
        return
    screens=[]
    selected={'heroes','heroesInv','workshopInv','inventory','missions','store','workshop','deploy','options','optionsTut','medals','tips','credits'}
    for label in p.frames(2913)[1]:
        name=label['name']
        if name not in selected:continue
        scene=UIScene(name);content=scene.render(2913,label['frame'])
        filename=f'ui_{name.lower()}.png';plate_raster(content,filename)
        screens.append({'id':name,'image':asset_ref(filename),**PLATE_META,'source_symbol':2913,'source_frame':label['frame'],'nodes':scene.nodes(2913,label['frame'])})
        print('UI',name,flush=True)
    for name,frame in [('title',13),('hud',1),('pause',8),('end',101),('postgame',1)]:
        sid=232 if name=='title' else 2106 if name=='postgame' else 3715;scene=UIScene(name);filename=f'ui_{name}.png'
        plate_raster(scene.render(sid,frame),filename)
        screens.append({'id':name,'image':asset_ref(filename),**PLATE_META,'source_symbol':sid,'source_frame':frame,'nodes':scene.nodes(sid,frame)})
    mission_frame=p.named_frame(2913,'missions')
    for name,source_frame in [('custom',mission_frame),('custom_code',mission_frame),('deploy_picker',p.named_frame(2913,'deploy'))]:
        scene=UIScene(name);filename='ui_'+name+'.png'
        plate_raster(scene.render(2913,source_frame),filename)
        screens.append({'id':name,'image':asset_ref(filename),**PLATE_META,'source_symbol':2913,'source_frame':source_frame,'nodes':scene.nodes(2913,source_frame)})
    for base in ('missions','heroes','deploy','deploy_picker'):
        name='early_'+base;source_frame=p.named_frame(2913,'deploy' if base=='deploy_picker' else base)
        scene=UIScene(name);filename='ui_'+name+'.png'
        plate_raster(scene.render(2913,source_frame),filename)
        screens.append({'id':name,'image':asset_ref(filename),**PLATE_META,'source_symbol':2913,'source_frame':source_frame,'nodes':scene.nodes(2913,source_frame),'visibility_state':'Menu.as introductory progression: Missions/Heroes navigation; custom/daily, later tabs and external Knight ads hidden.'})
    screens.extend(item_art())
    screens.extend(reference_art())
    screens.extend(class_large_art())
    screens.extend(mission_card_art())
    screens.extend(hud_objective_art())
    screens.extend(hud_extra_art())
    screens.extend(store_timeline_art())
    screens.extend(title_actor_art())
    campaign_pieces,campaign=campaign_art();screens.extend(campaign_pieces)
    icons=icon_art()
    bars,previews,heads=dynamic_art()
    p.dump(asset_path('ui.json'),{'schema_version':1,'width':800,'height':600,'screens':screens,'icons':icons,'bars':bars,'map_previews':previews,'hero_heads':heads,'campaign':campaign,'hover_buttons':hover_art(screens),'fidelity_notes':['Original SWF vector/bitmap/button geometry. Menu.as settled background/panel transforms applied. Dynamic text fields are intentionally unpainted and retain exact bounds/style in nodes.','Static text raster uses original supplied TTF and exported strings; glyph placement, blur and blend filters have not been pixel-compared against Flash. Source hero character containers are left blank for runtime assembly.']})

if __name__=='__main__':main()

