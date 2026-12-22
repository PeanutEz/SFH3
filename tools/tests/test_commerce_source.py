"""Source category art, ItemBox clipping and Workshop blueprint states."""
import json
import sys
import unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tools'))
from asset_layout import asset_path
import prepare_ui as ui
from PIL import Image


class CommerceSource(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.screens={s['id']:s for s in json.loads(asset_path('ui_panels.json').read_text())['screens']}

    def test_categories_keep_both_source_frames_and_typography(self):
        for frame in (1,2):
            piece=self.screens[f'inventory_category_{frame}']
            self.assertEqual((piece['source_symbol'],piece['source_frame']),(2580,frame))
            node=next(n for n in piece['nodes'] if n['name']=='txt_type')
            self.assertEqual(node['font'],20)
            self.assertEqual(node['font_size'],14.)
            self.assertAlmostEqual(node['matrix'][4],-37.75)

    def test_workshop_has_all_four_conditional_source_states(self):
        for frame in range(1,5):
            self.assertEqual(self.screens[f'workshop_upgrade_{frame}']['source_frame'],frame)
        live=self.screens['workshop_upgrade_1']
        self.assertTrue({'txt_cost','txt_updesc','bt'}<={n['name'] for n in live['nodes']})
        self.assertEqual(self.screens['workshop_bench']['source_symbol'],2745)

    def test_every_weapon_rarity_keeps_native_art_inside_the_idle_source_mask(self):
        pieces=[p for name,p in self.screens.items() if name.startswith('commerce_item_')]
        self.assertEqual(len(pieces),342)
        mask=next(c for c in ui.p.frames(2380)[0][0] if c.get('clip_depth')==12)
        self.assertEqual(mask['symbol'],2170)
        for piece in pieces:
            with Image.open(ROOT/'assets'/piece['image']) as image:
                self.assertEqual(image.size,(286,160))
                self.assertIsNotNone(image.getbbox(),piece['id'])

    def test_blueprints_have_owned_built_missing_art_for_all_fifty_five_weapons(self):
        for mode,label in [(1,'blueprint1'),(2,'blueprint2'),(0,'blueprint3')]:
            pieces=[p for name,p in self.screens.items() if name.startswith(f'workshop_bp_{mode}_')]
            self.assertEqual(len(pieces),55)
            self.assertTrue(all(p['source_frame']==ui.p.named_frame(2345,label) for p in pieces))
        with Image.open(ROOT/'assets'/self.screens['workshop_bp_1_0']['image']) as owned,\
             Image.open(ROOT/'assets'/self.screens['workshop_bp_2_0']['image']) as built:
            self.assertNotEqual(owned.tobytes(),built.tobytes())


if __name__=='__main__':unittest.main()
