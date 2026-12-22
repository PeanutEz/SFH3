"""Add source PostGame's unarmed idle pose without rerasterizing actor parts.

UNIT_new_305.frame3 hides the gun, then enters the regular idle loop. This is
invoked after prepare_menu_actors.py so the full source conversion retains it.
"""
from asset_layout import asset_path
import copy
import json

import prepare_assets as p


def main():
    path=asset_path('menu_actors.json')
    catalog=json.loads(path.read_text(encoding='utf8'))
    frames=[]
    for index in range(4,62):
        nodes=[]
        for child in p.frames(2090)[0][index-1]:
            name=child.get('name','')
            if name in ('gun','gun2'):continue
            if name in ('head','body','waist','backArm','backForearm','backHand','backLeg','backShin','backFoot','frontArm','frontForearm','frontHand','frontLeg','frontShin','frontFoot'):
                nodes.append({key:copy.deepcopy(child[key]) for key in ('name','symbol','matrix','depth','color_transform','visible') if key in child})
            elif child.get('symbol')==2089:
                nodes.append(dict({key:copy.deepcopy(child[key]) for key in ('symbol','matrix','depth','color_transform','visible') if key in child},name='shadow',kind='texture',part_id='2089'))
        frames.append({'source_frame':index,'nodes':nodes})
    catalog['poses']['idle_post']={'fps':30,'loop':True,'unarmed':True,'frames':frames}
    note='PostGame idle_post follows UNIT_new_305.frame3: regular idle frames4..61 with primary gun/gun2 hidden.'
    if note not in catalog['fidelity_notes']:catalog['fidelity_notes'].append(note)
    p.dump(path,catalog)
    print('MENU unarmed PostGame pose:',len(frames),'source frames')


if __name__=='__main__':main()
