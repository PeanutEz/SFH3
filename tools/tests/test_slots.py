"""Source provenance contracts for slot presentation and GetItem controls."""
import json
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
from asset_layout import asset_path
import prepare_assets as p
import prepare_ui as ui
from PIL import Image


class SourceSlots(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.catalog = json.loads((asset_path('slots.json')).read_text())
        cls.screens = {screen['id']: screen for screen in cls.catalog['screens']}

    def test_every_original_parent_frame_and_icon_label_is_preserved(self):
        machine = [screen for screen in self.screens.values() if screen['source_symbol'] == 2742]
        self.assertEqual({screen['source_frame'] for screen in machine}, set(range(1, len(p.frames(2742)[0]) + 1)))
        expected = {label['name']: label['frame'] for label in p.frames(2736)[1]}
        actual = {screen['id'].removeprefix('slot_icon_'): screen['source_frame']
                  for screen in self.screens.values() if screen['source_symbol'] == 2736}
        self.assertEqual(actual, expected)
        for screen in self.screens.values():
            image = Image.open(ROOT / 'assets' / screen['image']).convert('RGBA')
            self.assertIsNotNone(image.getbbox(), screen['id'])
            self.assertAlmostEqual(image.width / screen['width'], 2, delta=.01)
            self.assertAlmostEqual(image.height / screen['height'], 2, delta=.01)

    def test_result_opacity_and_reel_stops_use_actual_swf_transforms(self):
        for frame, children in enumerate(p.frames(2742)[0], 1):
            key = 'slot_machine' if frame == 1 else f'slot_machine_{frame}'
            alpha = self.screens[key]['class_text']['slot_alpha']
            for child in children:
                if child.get('name', '').startswith('txt_'):
                    self.assertEqual(alpha[child['name']], child.get('color_transform', p.IDENTITY_COLOR)['mult'][3])
        self.assertEqual(self.catalog['reel_stop_ticks'], [30, 35, 40])
        self.assertEqual(len([screen for screen in self.screens.values() if screen['source_symbol'] == 2738]), 17)

    def test_acquire_capacity_junk_and_sell_confirmation_keep_source_buttons(self):
        for kind, frame in [('get', 2), ('full', 3), ('junk', 5), ('sell', 91)]:
            screen = self.screens[f'slot_prize_{kind}']
            self.assertEqual((screen['source_symbol'], screen['source_frame']), (2408, frame))
            expected = {node['name']: node for node in ui.UIScene('extract').nodes(2408, frame)}
            actual = {node['name']: node for node in screen['nodes']}
            for name in ['bt_take', 'bt_sell', 'bt_sellYes', 'bt_sellNo']:
                self.assertEqual(actual.get(name), expected.get(name))
        self.assertNotIn('bt_take', {node['name'] for node in self.screens['slot_prize_junk']['nodes']})
        self.assertNotIn('bt_take', {node['name'] for node in self.screens['slot_prize_full']['nodes']})


if __name__ == '__main__':
    unittest.main()
