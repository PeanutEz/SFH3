"""Direct source correspondence for original menu poses and UI pieces."""
import json
import sys
import unittest
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tools'))
from asset_layout import asset_path
import prepare_assets as p
import prepare_menu_actors as menu
import prepare_ui as ui


class SourceMenuActorTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data=json.loads((asset_path('menu_actors.json')).read_text(encoding='utf8'))

    def test_menu_rigs_copy_original2090_affines_for_all_animation_frames(self):
        self.assertEqual(self.data['source_symbol'],2090)
        for name,pose in self.data['poses'].items():
            start,end=menu.POSES[name]
            self.assertEqual([frame['source_frame'] for frame in pose['frames']],list(range(start,end+1)))
            for frame in pose['frames']:
                original={node.get('name','shadow'):node for node in p.frames(2090)[0][frame['source_frame']-1]}
                for node in frame['nodes']:
                    source=original[node['name']]
                    self.assertEqual(node['matrix'],source['matrix'])
                    self.assertEqual(node['depth'],source['depth'])
        critical=self.data['poses']['critical']['frames'][0]['nodes']
        idle=self.data['poses']['idle']['frames'][0]['nodes']
        self.assertNotEqual(next(n for n in critical if n['name']=='body')['matrix'],next(n for n in idle if n['name']=='body')['matrix'])

    def test_source_status_and_weapon_pose_overrides_are_not_gameplay_idle(self):
        rules=self.data['status_rules']
        self.assertEqual([(r['min'],r['label'],r['pose']) for r in rules],[(301,'','weapon.frameMenu'),(201,'TIRED','injured'),(101,'INJURED','tired'),(0,'CRITICAL','critical')])
        self.assertEqual(self.data['weapon_rules']['BM9']['pose'],'idle_akimbo')
        self.assertEqual(self.data['weapon_rules']['HMG50']['pose'],'idle')
        self.assertEqual(self.data['weapon_rules']['TAC 45']['secondary_slot'],'frontLeg')
        self.assertEqual(self.data['weapon_rules']['Vector']['secondary_slot'],'frontLeg')

    def test_body_palette_and_skin_variants_keep_independent_original_art(self):
        self.assertEqual(len(self.data['body_parts']),6144)
        keys=[f'357:{frame}:1' for frame in (81,82,83,84,85,86)]
        self.assertEqual(len({self.data['body_parts'][key]['texture'] for key in keys}),6)
        self.assertNotEqual(self.data['body_parts']['588:83:1']['texture'],self.data['body_parts']['588:83:2']['texture'])
        for slot in ('body','frontLeg','backLeg'):
            nodes=self.data['holsters'][f'83:{slot}']
            self.assertTrue(nodes)
            self.assertEqual(nodes[0]['symbol'],1362 if slot=='body' else 844)
            self.assertEqual(nodes[0]['draw_before_parent'],slot=='body')

    def test_roster_icons_are_source_head_only_clipped_with_opaque_mask(self):
        icon=self.data['roster_icons']['Wesley:4']
        self.assertEqual(icon['source_symbol'],2076)
        self.assertEqual(self.data['roster_layers']['mask_bounds'],[-19.3,19.6,-19.95,19.95])
        mask=menu.MenuScene().leaf(2060,p.IDENTITY_COLOR)
        fills=[n for n in mask.iter() if n.get('fill','none')!='none']
        self.assertTrue(fills)
        self.assertTrue(all(n.get('fill')=='#ffffff' and n.get('fill-opacity')=='1' for n in fills))

    def test_dynamic_source_ui_is_not_baked_with_sample_weapons_or_white_scrollpane(self):
        heroes=ui.UIScene('heroes')
        self.assertTrue(next(c for c in heroes.children(2913,p.named_frame(2913,'heroes')) if c.get('name')=='heroCont')['_skip'])
        self.assertTrue(all(c['_skip'] for c in heroes.children(2470,1) if c.get('name','').startswith(('bar1_','bar2_','perk','col'))))
        store=ui.UIScene('store')
        self.assertTrue(next(c for c in store.children(2913,p.named_frame(2913,'store')) if c.get('name')=='slotmachine')['_skip'])
        workshop=ui.UIScene('workshop')
        self.assertTrue(next(c for c in workshop.children(2913,p.named_frame(2913,'workshop')) if c.get('name')=='scrollpane')['_skip'])
        assets=json.loads((asset_path('ui.json')).read_text())['screens']
        for rarity in range(6):
            cell=next(s for s in assets if s['id']==f'item_cell_{rarity}')
            self.assertEqual((cell['width'],cell['height']),(142,80))
        self.assertTrue(any(s['id']=='item_upgrade_star' for s in assets))

    def test_campaign_markers_retain_source_order_coordinates_and_three_states(self):
        data=json.loads((asset_path('ui.json')).read_text(encoding='utf8'))
        campaign=data['campaign'];children=p.frames(2596)[0][0]
        expected=[c for c in children if c['symbol']==2167]
        self.assertEqual(len(expected),48)
        for c in children:
            if c['symbol']==2163:expected.insert(int(c['name'][1:])-1,c)
        self.assertEqual(len(campaign['nodes']),60)
        for node,source in zip(campaign['nodes'],expected):
            self.assertEqual((node['source_symbol'],node['source_depth'],node['x'],node['y']),(source['symbol'],source['depth'],*source['matrix'][4:]))
        for key in ('mission_dot','challenge_dot'):self.assertEqual(len(campaign['images'][key]),3)
        self.assertEqual(len(campaign['images']['mission_shield']),7)

    def test_custom_panel_and_deploy_picker_use_original_timeline_states(self):
        data=json.loads((asset_path('ui.json')).read_text(encoding='utf8'));screens={s['id']:s for s in data['screens']}
        custom={n['name']:n for n in screens['custom']['nodes']}
        self.assertIn('box_mission.bt_enemynext',custom)
        self.assertIn('box_mission.txt_moddesc',custom)
        self.assertAlmostEqual(custom['box_mission.txt_score']['y'],177.9)
        self.assertTrue(custom['cont']['hidden'])
        for name,y in [('deploy',415),('deploy_picker',395)]:
            children=ui.UIScene(name).children(2913,p.named_frame(2913,'deploy'))
            self.assertEqual(next(c for c in children if c.get('name')=='info0')['matrix'][5],y)
            self.assertTrue(all(c['_skip'] for c in children if c.get('name','').startswith('info') and c['name'][4:].isdigit()))
            nodes={n['name']:n for n in ui.UIScene(name).nodes(2913,p.named_frame(2913,'deploy'))}
            self.assertTrue(nodes['info0']['hidden'])
            self.assertIn('info0.txt_primary',nodes)
            self.assertIn('info0.bar',nodes)
            if name=='deploy_picker':self.assertTrue(next(c for c in children if c.get('name')=='bt_start')['_skip'])

if __name__=='__main__':unittest.main()
