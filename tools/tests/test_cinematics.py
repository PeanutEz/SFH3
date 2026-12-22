"""Regression checks against original cinematic SWF display lists and scripts."""
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from asset_layout import asset_path
import prepare_cinematics as c


class CinematicsTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.catalog = json.loads((asset_path('cinematics.json')).read_text(encoding='utf-8'))

    def test_dialogue_retains_original_swf_paragraph_breaks_and_entities(self):
        self.assertEqual(c.dialogue(3815), 'GlobeX Headquarters\nUnknown Location')
        self.assertEqual(c.dialogue(3831), 'SFH Base\nSouth America')
        self.assertIn("weren't", c.dialogue(3872))
        self.assertEqual(c.dialogue(3887), '')

    def test_scene_camera_timing_flags_match_swf_and_cutscene_script(self):
        self.assertEqual(len(self.catalog['scenes']), 20)
        for index, scene in enumerate(self.catalog['scenes']):
            children = c.p.frames(3899)[0][index]
            named = {child.get('name'): child for child in children if child.get('name')}
            self.assertEqual(scene['camera_start'], named['cut1']['matrix'])
            self.assertEqual(scene['camera_end'], named['cut2']['matrix'])
            for key, value in c.timings(named).items():
                self.assertEqual(scene[key], value)
            self.assertEqual(scene['dialogue'], c.dialogue(named['txt_word']['symbol']))
        self.assertEqual(self.catalog['scenes'][5]['duration'], 290)
        self.assertEqual(self.catalog['scenes'][5]['fade_at'], 230)
        self.assertEqual(self.catalog['scenes'][13]['duration'], 70)

    def test_all_credits_frames_preserve_every_original_placement(self):
        credits = self.catalog['credits']
        source = c.p.frames(3806)[0]
        self.assertEqual(len(source), 1821)
        self.assertEqual(len(credits['frames']), len(source))
        self.assertLess(len(credits['pieces']), 50)
        for expected, actual in zip(source, credits['frames']):
            self.assertEqual(len(expected), len(actual))
            for original, placement in zip(expected, actual):
                piece = credits['pieces'][placement['piece']]
                self.assertEqual(piece['symbol'], original['symbol'])
                self.assertEqual(piece['ratio'], original.get('ratio', 0))
                self.assertEqual(placement['matrix'], original['matrix'])
                self.assertEqual(placement['depth'], original['depth'])
                self.assertEqual(placement['color'], original.get('color_transform', c.p.IDENTITY_COLOR))
                self.assertEqual(original['matrix'][1:3], [0., 0.])

    def test_source_art_exists_at_authored_density_with_transparent_top_window(self):
        catalog = self.catalog
        art = [catalog['top'], catalog['skip']]
        art.extend(catalog['credits']['pieces'])
        art.extend(catalog['scene_pieces'])
        for scene in catalog['scenes']:
            art.extend([scene, scene['words']])
        for piece in art:
            with c.p.Image.open(c.p.ROOT / 'assets' / piece['image']) as image:
                self.assertEqual(image.size, (round(piece['bounds'][2] * 2), round(piece['bounds'][3] * 2)))
        with c.p.Image.open(asset_path('cinematic_top.png')) as image:
            self.assertEqual(image.getpixel((800, 500))[3], 0)
            self.assertEqual(image.getpixel((800, 1050))[3], 255)

    def test_every_nested_scene_timeline_frame_is_retained(self):
        catalog = self.catalog
        self.assertEqual(set(catalog['scene_timelines']), {'3869', '3875', '3881', '3886'})
        for key, timeline in catalog['scene_timelines'].items():
            source_frames = c.p.frames(int(key))[0]
            self.assertEqual(len(timeline['frames']), len(source_frames))
            for source, converted in zip(source_frames, timeline['frames']):
                self.assertEqual(len(source), len(converted))
                for original, placement in zip(source, converted):
                    piece = catalog['scene_pieces'][placement['piece']]
                    self.assertEqual(piece['symbol'], original['symbol'])
                    self.assertEqual(placement['matrix'], original['matrix'])
                    self.assertEqual(placement['color'], original.get('color_transform', c.p.IDENTITY_COLOR))
        self.assertEqual([scene['frame'] for scene in catalog['scenes'] if scene.get('layers')], [11, 13, 14, 19])


if __name__ == '__main__':
    unittest.main()
