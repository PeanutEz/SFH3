"""Source correspondence and saved-cosmetic coverage in combat rigs."""
import json
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT/'tools'))
from asset_layout import asset_path
import prepare_assets as p
import prepare_gameplay_actors as gameplay


class GameplayActorTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = json.loads((asset_path('gameplay_actors.json')).read_text(encoding='utf8'))
        cls.weapons = json.loads((asset_path('weapons.json')).read_text(encoding='utf8'))['weapons']

    def test_every_body_pose_keeps_original_source_matrix_and_depth(self):
        for frame, nodes in zip(self.data['source_frames'], self.data['body_frames']):
            self.assertEqual(nodes, gameplay.nodes(1970, frame))

    def test_every_runtime_weapon_name_has_both_independent_arm_timelines(self):
        for weapon in self.weapons:
            actual = self.data['weapons'][weapon['source_id']]
            for name, clip in weapon['animations'].items():
                for index, frame in enumerate(actual[name]):
                    front = clip['source_frames']
                    back = clip.get('back_source_frames', front)
                    self.assertEqual(frame['front'], gameplay.nodes(1965, front[min(index,len(front)-1)]))
                    self.assertEqual(frame['back'], gameplay.nodes(928, back[min(index,len(back)-1)]))
                    self.assertEqual(frame['hidden_clip'], gameplay.hidden_clip(1965,front[min(index,len(front)-1)]))
                    for node in frame['front'] + frame['back']:
                        if node.get('name') in ('gun','gun2','clip','part'):
                            for rarity in range(6):
                                hidden = int(node['symbol'] == 844 and frame['hidden_clip'])
                                key = f'{node["symbol"]}:{weapon["source_id"]}:{rarity}:{hidden}'
                                self.assertIn(key, self.data['weapon_parts'])

    def test_saved_palette_face_skin_and_hair_are_available_for_every_costume(self):
        frames = [base+alternate+color for _,base in gameplay.menu.CLASSES
                  for alternate in (0,10) for color in range(6)] + list(range(201,277))
        for frame in frames:
            for sid in gameplay.menu.BODY_SYMBOLS.values():
                for skin in range(1,9):
                    self.assertIn(f'{sid}:{frame}:{skin}',self.data['body_parts'])
            for node in self.data['heads'][str(frame)]:
                if node['kind'] == 'face':
                    for face in range(1,4):
                        for skin in range(1,9):
                            self.assertIn(f'{node["symbol"]}:{face}:{skin}',self.data['faces'])
                elif node['kind'] == 'hair':
                    for hair in range(1,14):
                        self.assertIn(f'{node["symbol"]}:{hair}',self.data['hairs'])
        self.assertNotEqual(self.data['body_parts']['588:83:1']['texture'],
                            self.data['body_parts']['588:83:2']['texture'])
        self.assertNotEqual(self.data['faces']['1742:3:1']['texture'],
                            self.data['faces']['1742:3:2']['texture'])

    def test_all_runtime_parts_exist_and_use_source_registration(self):
        for group in ('body_parts','faces','hairs','textures','weapon_parts','holster_parts'):
            for part in self.data[group].values():
                self.assertTrue((ROOT/'assets'/part['texture']).is_file(),part['texture'])
                self.assertEqual(len(part['pivot']),2)
                self.assertGreater(part['width'],0)
                self.assertGreater(part['height'],0)

    def test_secondary_holsters_use_source_mounts_and_gun_rarity(self):
        self.assertEqual(self.data['secondary_slots']['TAC 45'],'frontLeg')
        self.assertEqual(self.data['secondary_slots']['XM8A1'],'body')
        for slot,sid in [('body',1545),('frontLeg',1361),('backLeg',1361)]:
            for frame in map(int,self.data['heads']):
                source=p.frames(sid)[0][min(frame,len(p.frames(sid)[0]))-1]
                original=[gameplay.menu.node_record(node) for node in source if node.get('name')=='gun']
                actual=[{k:v for k,v in node.items() if k!='draw_before_parent'}
                        for node in self.data['holsters'][f'{frame}:{slot}']]
                self.assertEqual(actual,original)
        for name in self.data['weapons']:
            for rarity in range(6):
                self.assertIn(f'{name}:{rarity}:844',self.data['holster_parts'])

    def test_rappel_uses_original_rope_vector_and_gripping_arm_display_list(self):
        self.assertEqual(self.data['rappel_arms'], gameplay.nodes(1924, 1))
        rope = self.data['textures']['1967']
        self.assertEqual(rope['source_symbol'], 1967)
        self.assertEqual(rope, gameplay.menu.part_record(1967))
        # The rope extends from above the unit, expands on entry, then retracts
        # and is removed by the actual source timeline rather than by a timer.
        frames = p.frames(1970)[0]
        self.assertTrue(any(n.get('name') == 'rope' for n in frames[30]))
        self.assertFalse(any(n.get('name') == 'rope' for n in frames[62]))

    def test_unnamed_muzzle_shell_and_melee_nodes_have_all_original_frames(self):
        symbols = {node['symbol'] for weapon in self.data['weapons'].values()
                   for frames in weapon.values() for frame in frames
                   for node in frame['front'] + frame['back'] if not node.get('name')}
        self.assertIn(916, symbols)  # Rifle muzzle flash at the actual barrel.
        self.assertIn(848, symbols)  # Pistol muzzle clip.
        self.assertEqual(set(map(int, self.data['weapon_effects'])), symbols)
        for sid in symbols:
            count = len(p.frames(sid)[0]) if p.LIB.definitions[sid][0] == 39 else 1
            parts = self.data['weapon_effects'][str(sid)]
            self.assertEqual(len(parts), count)
            for index, part in enumerate(parts, 1):
                self.assertEqual(part, gameplay.menu.part_record(sid, index))
                self.assertTrue((ROOT/'assets'/part['texture']).is_file())


if __name__ == '__main__':
    unittest.main()
