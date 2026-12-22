"""Original capture flag and holdpoint pieces, including animated source rims."""
from asset_layout import asset_path, asset_ref
import io
import math
import prepare_assets as p

def texture(content,filename,size=(160,160),pivot=(80,130)):
    p.raster(p.svg_canvas(*size,content,offset=pivot),asset_path(filename))
    return {'texture':asset_ref(filename),'width':size[0],'height':size[1],'pivot':list(pivot)}

def rim(c,stem):
    sid=c['symbol'];count=len(p.frames(sid)[0]);cols=16;cell=160;pivot=(80,130)
    atlas=p.Image.new('RGBA',(cols*cell,math.ceil(count/cols)*cell))
    for i in range(count):
        content=p.Scene().render(sid,i+1);p.apply_color(content,c.get('color_transform',p.IDENTITY_COLOR))
        a,b,cc,d,_,_=c['matrix'];wrapper=p.element('g',transform=f'matrix({a} {b} {cc} {d} 0 0)');wrapper.append(content)
        data=p.svg_to_png(bytestring=p.svg_canvas(cell,cell,wrapper,offset=pivot));atlas.alpha_composite(p.Image.open(io.BytesIO(data)).convert('RGBA'),((i%cols)*cell,(i//cols)*cell))
    filename=f'objective_{stem}_rim.png';atlas.save(asset_path(filename))
    return {'atlas':asset_ref(filename),'cell_width':cell,'cell_height':cell,'columns':cols,'rows':atlas.height//cell,'pivot':list(pivot),'frames':list(range(count)),'fps':30}

def main():
    ctf=[];hold=[];carried=[]
    for sid,kind,teams in [(3057,'ctf',[1,2]),(3041,'hold',[0,1,2])]:
        for team in teams:
            frame=team if kind=='ctf' else team+1;stem=f'{kind}{team}'
            children=p.frames(sid)[0][frame-1];flag=next(c for c in children if c.get('name')=='flag');rimchild=next(c for c in children if c.get('name')=='rim')
            base=texture(p.Scene(skip_names=('flag','rim')).render(sid,frame),f'objective_{stem}_base.png')
            flagframe=p.named_frame(3055,'flag'+str(team)) if kind=='ctf' else team+1
            icon_art=p.Scene().render(flag['symbol'],flagframe)
            if kind=='ctf':p.hide_radial_fills(icon_art)
            icon=texture(icon_art,f'objective_{stem}_flag.png')
            record={'team':team,'base':base,'flag':icon,'flag_anchor':flag['matrix'][4:6],'rim':rim(rimchild,stem),'rim_anchor':rimchild['matrix'][4:6],'source_symbol':sid,'source_frame':frame}
            (ctf if kind=='ctf' else hold).append(record)
            if kind=='ctf':carried.append({'team':team,**icon})
    p.dump(asset_path('objectives.json'),{'schema_version':1,'ctf':ctf,'holdpoints':hold,'carried_flags':carried,'capture_rules':{'hold_flag_y_min':-65,'hold_flag_y_max':-10,'hold_speed_per_source_tick':1,'hold_capture_reset_y':-15},'fidelity_notes':['Original NodeCtfFlag/NodeHoldpoint source pieces and96-frame rim animation. Runtime must select team and apply capture flag vertical position.','CTF flag artwork is source3055 flag1/flag2; holdpoint flags use source3032frames1-3.']})

if __name__=='__main__':main()
