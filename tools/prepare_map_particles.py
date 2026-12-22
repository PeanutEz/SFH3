"""Declarative original map emitter calls and their probability/tick contexts."""
from asset_layout import asset_path
import json
import re
import prepare_assets as p
from prepare_maps import source_settings

def closing(text,start,left='(',right=')'):
    depth=0;quoted=False;escape=False
    for i in range(start,len(text)):
        c=text[i]
        if escape:escape=False;continue
        if c=='\\' and quoted:escape=True;continue
        if c=='"':quoted=not quoted
        if quoted:continue
        if c==left:depth+=1
        if c==right:
            depth-=1
            if depth==0:return i
    raise ValueError('Unclosed source expression')

def split_args(text):
    values=[];start=0;stack=[];quote=False
    for i,c in enumerate(text):
        if c=='"' and (i==0 or text[i-1]!='\\'):quote=not quote
        if quote:continue
        if c in '({[':stack.append(c)
        elif c in ')}]':stack.pop()
        elif c==',' and not stack:values.append(text[start:i].strip());start=i+1
    values.append(text[start:].strip());return values

def numeric_range(expr):
    expr=expr.strip()
    if re.fullmatch(r'-?\d+(?:\.\d+)?',expr):return [float(expr),float(expr)]
    match=re.fullmatch(r'(?:(-?\d+(?:\.\d+)?)\s*\+\s*)?UT\.(i?rand)\(([^,]+),([^,]+)\)',expr)
    if match:
        offset=float(match[1] or 0);return sorted([offset+float(match[3]),offset+float(match[4])])
    return None

def extract(block,stage):
    contexts=[]
    for m in re.finditer(r'\b(if|while)\s*\(',block):
        start=block.index('(',m.start());end=closing(block,start);brace=block.find('{',end)
        if brace>=0:contexts.append((brace,closing(block,brace,'{','}'),m[1],block[start+1:end]))
    result=[]
    for m in re.finditer(r'this.game.create(Particle|Effect)\(',block):
        start=block.index('(',m.start());end=closing(block,start);args=split_args(block[start+1:end]);rules=[(kind,condition) for begin,finish,kind,condition in contexts if begin<m.start()<finish]
        record={'kind':m[1].lower(),'stage':stage,'source_args':args,'source_conditions':[c for _,c in rules],'x_range':numeric_range(args[0]),'y_range':numeric_range(args[1]),'probability':1,'every_source_ticks':1,'burst_range':[1,1]}
        # Calls inside one if(Math.random...) share its gate; equal-looking
        # conditions in separate blocks must remain independent.
        gates=[begin for begin,finish,kind,condition in contexts
               if begin<m.start()<finish and re.fullmatch(r'Math.random\(\)\s*<\s*([.\d]+)',condition)]
        if gates:record['probability_group']=gates[-1]
        for kind,condition in rules:
            probability=re.fullmatch(r'Math.random\(\)\s*<\s*([.\d]+)',condition)
            periodic=re.fullmatch(r'this.fc\s*%\s*(\d+)\s*==\s*0',condition)
            burst=re.fullmatch(r'i\s*<\s*(.+)',condition)
            if probability:record['probability']*=float(probability[1])
            if periodic:record['every_source_ticks']=int(periodic[1])
            if burst:record['burst_range']=numeric_range(burst[1])
        record['mode']=json.loads(args[2])
        if m[1]=='Particle':
            record['hit_test_after_ticks']=int(args[3]);record['effect']=json.loads(args[5]) if len(args)>5 else ''
            record['animation']=json.loads(args[6]) if len(args)>6 else 'idle'
            record['frame_range']=numeric_range(args[7]) if len(args)>7 else [0,0]
            record['force_spawn']=len(args)>8 and args[8]=='true'
            extra=args[4] if len(args)>4 else ''
            for speed in ('xSpd','ySpd'):
                speedmatch=re.search(r'"'+speed+r'"\s*:\s*(UT\.i?rand\([^)]*\)|-?[\d.]+)',extra)
                if speedmatch:record[speed+'_range']=numeric_range(speedmatch[1])
        else:record['effect']=record['mode']
        result.append(record)
    return result

def main():
    text=(p.SOURCE/'scripts/Stats_MapParticles.as').read_text();order,_=source_settings();records={ident:[] for ident in order}
    init=text.split('public function mapInit()',1)[1].split('public function EnterFrame()',1)[0];tick=text.split('public function EnterFrame()',1)[1]
    for stage,body in [('init',init),('tick',tick)]:
        matches=list(re.finditer(r'case "([^"]+)":',body))
        for i,m in enumerate(matches):
            block=body[m.end():matches[i+1].start() if i+1<len(matches) else body.rfind('}')]
            if m[1] in records:records[m[1]].extend(extract(block,stage))
    p.dump(asset_path('map_particles.json'),{'schema_version':1,'source_fps':30,'maps':[{'id':key,'emitters':value} for key,value in records.items()],'mode_defaults':{'rain':{'velocity_x_range':[0,1],'velocity_y_range':[30,38],'gravity_per_tick':0.5,'hold_frame_until_collision':True},'snow':{'velocity_x_range':[0,1],'velocity_y_range':[3,5],'gravity_per_tick':0,'remove_collision_every_ticks':3},'waterdrop':{'velocity_x_range':[-1,1],'velocity_y_range':[0,1],'gravity_per_tick':0.5,'hold_frame_until_collision':True},'spark':{'velocity_x_range':[-2,2],'velocity_y_range':[-1,3],'gravity_per_tick':0.5},'geiser':{'velocity_x_range':[-2,2],'velocity_y_range':[-1,0],'gravity_per_tick':0.5},'move':{'velocity_from_extra':True}},'fidelity_notes':['Positions, hit-test delay, probabilities, source tick intervals, bursts, frame selections and effect IDs are parsed from original Stats_MapParticles.','Particle movement behavior still follows original Particle.as mode handlers; random values are ranges, not pre-rolled fixtures.']})
    print('Map emitters',sum(map(len,records.values())))

if __name__=='__main__':main()
