"""Exact static physics boxes, source environment selectors and hazard evidence."""
from asset_layout import asset_path
import math
import re
import prepare_assets as p
from prepare_maps import source_settings,PHYSICS_SYMBOLS

def main():
    order,settings=source_settings();records=[]
    particles=(p.SOURCE/'scripts/Stats_MapParticles.as').read_text(encoding='utf8')
    tick=particles.split('public function EnterFrame()',1)[1]
    blocks={m[1]:m[2] for m in re.finditer(r'case "([^"]+)":(.*?)(?:\n\s*break;|\n\s*}\n\s*})',tick,re.S)}
    for ident in order:
        boxes=[];frame=p.named_frame(3454,ident)
        for c in p.frames(3454)[0][frame-1]:
            if c['symbol'] not in PHYSICS_SYMBOLS:continue
            a,b,cc,d,x,y=c['matrix'];local=p.bounds(c['symbol'])
            boxes.append({'x':x,'y':y,'width':(local[1]-local[0])*math.hypot(a,b),'height':(local[3]-local[2])*math.hypot(cc,d),'rotation_degrees':math.degrees(math.atan2(b,a)),'matrix':c['matrix'],'source_symbol':c['symbol'],'source_depth':c['depth'],'visible':False,'body_type':'static','friction':0.3,'density':0})
        records.append({'id':ident,'static_physics_boxes':boxes,'water':[],'killboxes':[],'physics_profile':settings[ident]['phys'],'camera_extra':settings[ident]['extra'],'particle_profile':settings[ident]['particles'],'particle_source':blocks.get(ident,''),'source_frame':frame})
    p.dump(asset_path('map_runtime.json'),{'schema_version':1,'maps':records,'physics_world':{'gravity':[0,10],'world_units_per_pixel':1/30,'timestep':1/30,'velocity_iterations':10,'position_iterations':10},'hazard_evidence':['All13 Stats_Maps.getMap source records set water=0 and extra="". No calls to Water.setWater/disableWater exist in supplied source.','All13 Arena source display lists contain no named water/killbox placements. NodePhysBox/NodePhysBox_ are invisible static corpse-physics boxes, not dynamic props.','Map corpse physics profiles canyon/frigate/cqc are retained as selectors; full PhysActor runtime remains separate.'],'unsupported':['Water wave solver and hardlight drawing are unused by supplied original map records.','Map particle source expressions are retained verbatim; random particle spawning runtime is not executed by this converter.','Animated scenery, source Box2D corpses and lighting are not part of the static map art.']})

if __name__=='__main__':main()
