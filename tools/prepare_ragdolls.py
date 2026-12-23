"""Source PhysActor skeleton, constraints and eight class corpse-part textures."""
from asset_layout import asset_path, asset_ref
import ast
import math
import json
import re
import prepare_assets as p
import prepare_menu_actors as menu
from prepare_characters import CLASSES

def number(source):
    node=ast.parse(source.strip(),mode='eval').body
    if isinstance(node,ast.Constant) and isinstance(node.value,(int,float)):return node.value
    if isinstance(node,ast.UnaryOp) and isinstance(node.op,ast.USub):return -number(ast.unparse(node.operand))
    if isinstance(node,ast.BinOp) and isinstance(node.op,ast.Sub):return number(ast.unparse(node.left))-number(ast.unparse(node.right))
    raise ValueError(source)

def main():
    source=(p.SOURCE/'scripts/PhysActor.as').read_text(encoding='utf8');parts=[];joints=[]
    for m in re.finditer(r'var (\w+):b2Body = this.createPart\(([^;]+)\);',source):
        args=[s.strip() for s in m[2].split(',')];parts.append({'id':m[1],'position':[number(args[0]),number(args[1])],'rotation_pi':number(args[2]),'width':number(args[3]),'height':number(args[4]),'source_class':args[5],'shape':'box' if args[6]=='true' else 'circle'})
    for m in re.finditer(r'this.createJoint\((\w+),(\w+),this.createVec\(([^,]+),([^)]+)\),([^,]+),([^)]+)\)',source):
        joints.append({'parent':m[1],'child':m[2],'anchor':[number(m[3]),number(m[4])],'lower_angle_pi':number(m[5]),'upper_angle_pi':number(m[6]),'max_motor_torque':0.02,'motor_speed':0,'enable_motor':True})
    order=[]
    for m in re.finditer(r'this.parts.push\(([^)]+)\)',source):order.extend(m[1].split(','))
    classes=[]
    for cls,skin in CLASSES:
        textures={}
        for part in parts:
            name=part['source_class']
            if name in textures:continue
            script=(p.SOURCE/f'scripts/{name}.as').read_text();sid=int(re.search(r'symbol="symbol(\d+)"',script)[1])
            box=p.bounds(sid,skin);width=math.ceil(box[1]-box[0]+4);height=math.ceil(box[3]-box[2]+4);pivot=[2-box[0],2-box[2]]
            filename=f'ragdoll_{cls}_{name.lower()}.png';content=p.Scene(skin_frame=skin,skip_names=('gun','gun2')).render(sid,skin,skin=True)
            p.raster_seamless(p.svg_canvas(width,height,content,offset=pivot),asset_path(filename))
            textures[name]={'texture':asset_ref(filename),'width':width,'height':height,'pivot':pivot,'source_symbol':sid,'source_frame':skin}
        classes.append({'id':cls,'parts':textures})
    # Keep PhysActor's own display lists, rather than freezing UnitMC's last
    # aiming pose. Leaves are shared/deduplicated with menu/gameplay cosmetics.
    rigs={};cosmetic_parts={}
    for name in dict.fromkeys(part['source_class'] for part in parts):
        sid=int(re.search(r'symbol="symbol(\d+)"',(p.SOURCE/f'scripts/{name}.as').read_text())[1])
        frames=[]
        for children in p.frames(sid)[0]:
            nodes=[]
            for child in children:
                node=menu.node_record(child);symbol=child['symbol'];kind=child.get('name','')
                if kind in ('gun','gun2'):
                    node['kind']='holster';nodes.append(node);continue
                node['kind']=kind if kind in ('face','hair') else 'texture'
                selectors=range(1,4) if kind=='face' else range(1,14) if kind=='hair' else (1,)
                skins=range(1,9) if kind!='hair' else (1,)
                for selector in selectors:
                    for skin_tone in skins:
                        key=f'{symbol}:{selector}:{skin_tone}'
                        if key not in cosmetic_parts:
                            selected=selector if kind in ('face','hair') else skin_tone if kind in ('skin','part') else 1
                            frame=min(selected,len(p.frames(symbol)[0])) if p.LIB.definitions[symbol][0]==39 else 1
                            cosmetic_parts[key]=menu.part_record(symbol,frame,skin=skin_tone,face=selector if kind=='face' else 1,hair=selector if kind=='hair' else 1)
                nodes.append(node)
            frames.append(nodes)
        rigs[name]=frames
    menu.draw_pending()
    gameplay=json.loads((asset_path('gameplay_actors.json')).read_text(encoding='utf8'))
    p.dump(asset_path('ragdolls.json'),{'schema_version':2,'parts':parts,'joints':joints,'draw_order':order,'classes':classes,'rigs':rigs,'cosmetic_parts':cosmetic_parts,'holster_parts':gameplay.get('holster_parts',{}),'secondary_slots':gameplay.get('secondary_slots',{}),'world_units_per_pixel':1/30,'spawn_anchor_offset':[0,-40],'lifetime_source_ticks':150,'fixture':{'density':1,'friction':0.5,'restitution':0.2,'group_index':-1},'fidelity_notes':['Exact PhysActor createPart/createJoint declarations and original class corpse textures. Rotation_pi and constraint limits multiply by pi; spawn x/y positions multiply by unit class scale and mirror by facing.','Phys display lists retain saved body/head/color/face/hair/skin selectors and holster placements. Runtime uses an articulated constraint solver; original Box2D numerical parity remains unverified.']})
    print('Ragdoll source',len(parts),'parts',len(joints),'joints',len(classes),'classes')

if __name__=='__main__':main()
