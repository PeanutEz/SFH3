"""Heroes source panels: stage fields, native crop and authored icon states."""
import json
import sys
import unittest
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tools'))
from asset_layout import asset_path
import prepare_ui as ui
from PIL import Image


class HeroesPanels(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.screens={p['id']:p for p in json.loads(asset_path('ui_panels.json').read_text())['screens']}

    def test_stage_aliases_preserve_source_fields_and_panel_registration(self):
        for ident,sid,origin in [('heroes_left',2470,[0,136]),('heroes_right',2447,[800,136])]:
            screen=self.screens[ident]
            self.assertEqual(screen['source_symbol'],sid)
            raw=ui.UIScene('extract').nodes(sid)
            for expected in raw:
                if expected['kind']!='text' or '.' in expected['name']:
                    continue
                actual=next(n for n in screen['nodes'] if n['name']==expected['name'])
                self.assertAlmostEqual(actual['x'],expected['x']+origin[0])
                self.assertAlmostEqual(actual['y'],expected['y']+origin[1])
                self.assertEqual(actual['font'],expected['font'])
                self.assertEqual(actual['font_size'],expected['font_size'])
                self.assertEqual(actual['color'],expected['color'])
            # Tight sprites still have centres in their moving side columns.
            centre=-screen['pivot'][0]+screen['width']/2
            self.assertTrue(centre<230 if sid==2470 else centre>570)
            self.assertLess(screen['width'],260)

    def test_selected_tile_crops_source_radial_burst_to_mask(self):
        screen=self.screens['hero_selected_tile']
        self.assertEqual(screen['source_symbol'],2069)
        self.assertEqual((screen['width'],screen['height']),(40,40))
        with Image.open(ROOT/'assets'/screen['image']) as im:
            self.assertEqual(im.size,(80,80))
            self.assertEqual(im.convert('RGBA').getpixel((40,40))[3],0)
            self.assertIsNotNone(im.getbbox())

    def test_default_item_uses_its_own_frame_bounds_instead_of_gun_frame(self):
        screen=self.screens['hero_default_weapon']
        frame=ui.p.named_frame(2345,'default')
        self.assertEqual(screen['source_frame'],frame)
        self.assertGreater(screen['width'],190)
        self.assertEqual(self.screens['hero_empty_mod']['source_frame'],ui.p.named_frame(2345,'none'))

    def test_all_source_panel_piece_rasters_match_declared_density(self):
        for screen in self.screens.values():
            with Image.open(ROOT/'assets'/screen['image']) as image:
                self.assertEqual(image.size,(screen['pixel_width'],screen['pixel_height']),screen['id'])

    def test_item_weapon_layouts_follow_source_registration_for_every_rarity(self):
        from prepare_weapon_variants import menu_registration, GUN_MC
        catalog=json.loads(asset_path('weapon_variants.json').read_text())
        families={w['id']:w['type'] for w in catalog['weapons']}
        for variant in catalog['variants']:
            layers=variant['item_layers'];rx,ry=menu_registration(variant['source_frame'])
            self.assertEqual(len(layers),2 if families[variant['id']]==4 else 1)
            for layer in layers:
                matrix=layer['matrix']
                sx=(matrix[0]**2+matrix[1]**2)**0.5
                sy=(matrix[2]**2+matrix[3]**2)**0.5
                dx,dy=(0,0) if len(layers)==1 else ((15,-8) if layer['instance']=='gun2' else (-15,8))
                self.assertAlmostEqual(matrix[4],-rx*sx+dx,places=5)
                self.assertAlmostEqual(matrix[5],-ry*sy+dy,places=5)


if __name__=='__main__':
    unittest.main()
