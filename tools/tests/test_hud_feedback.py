import json
import sys
import unittest
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tools'))
import prepare_hud_feedback as feedback
from asset_layout import asset_path

class HudFeedbackTests(unittest.TestCase):
    def test_score_atlases_include_source_masks_at_all_fractional_widths(self):
        data=json.loads(asset_path('hud_feedback.json').read_text())
        self.assertEqual(len(data['score_fills']),6)
        for fill in data['score_fills']:
            self.assertEqual(fill['source_mask'],3588)
            with feedback.p.Image.open(ROOT/'assets'/fill['atlas']) as image:
                self.assertEqual(image.size,(fill['cell_width']*fill['columns'],
                    fill['cell_height']*((fill['frames']+fill['columns']-1)//fill['columns'])))
            for width in (0,17.25,65,130):
                scene=feedback.ScoreScene(width,3)
                children=scene.children(3596,1)
                nodes={n.get('name'):n for n in children}
                self.assertAlmostEqual(nodes['bar']['matrix'][0]*6,width)
                self.assertAlmostEqual(nodes['cap']['matrix'][4],8.95+width)
                self.assertTrue(any(n.get('clip_depth')==7 for n in children))

    def test_headshot_uses_actual_bh_label_and_nonempty_original_art(self):
        data=json.loads(asset_path('hud_feedback.json').read_text())
        effect=next(item for item in data['effects'] if item['id']=='headshot')
        self.assertEqual((effect['source_symbol'],effect['source_frame']),(4054,2))
        self.assertEqual(feedback.p.named_frame(4054,'headshot'),2)
        with feedback.p.Image.open(ROOT/'assets'/effect['atlas']) as image:
            self.assertTrue(image.getbbox())
            self.assertEqual(image.size,(effect['cell_width'],effect['cell_height']))

    def test_start_flash_has_the_source_white_frame_and_end_frame(self):
        data=json.loads(asset_path('hud_feedback.json').read_text())['start']
        frames={frame['source_frame']:frame for frame in data['frames']}
        self.assertEqual(data['starts_at_frame'],70)
        self.assertEqual(frames[74]['text']['mult'][:3],[0,0,0])
        self.assertEqual(frames[74]['text']['add'][:3],[255,255,255])
        with feedback.p.Image.open(ROOT/'assets'/frames[74]['text']['texture']) as image:
            rgba=image.convert('RGBA').tobytes()
            pixels=[rgba[i:i+4] for i in range(0,len(rgba),4) if rgba[i+3]>250]
            self.assertTrue(pixels)
            self.assertTrue(all(pixel[:3]==b'\xff\xff\xff' for pixel in pixels))
        self.assertIsNone(frames[100].get('text'))

if __name__=='__main__':unittest.main()
