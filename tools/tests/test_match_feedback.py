"""End timeline layers and killstreak surfaces read from the original SWF."""
import json
from pathlib import Path
import sys
import unittest

ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tools'))
import prepare_match_feedback as feedback
from asset_layout import asset_path


class MatchFeedbackTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.records={r['id']:r for r in json.loads(asset_path('ui_panels.json').read_text(encoding='utf8'))['screens']}

    def test_every_end_frame_preserves_source_layer_order(self):
        for frame in range(101,252):
            for layer,allowed in [('under',{3709,3710,3712}),('over',{3713,3714})]:
                record=self.records[f'match_end_{frame}_{layer}']
                self.assertEqual((record['source_symbol'],record['source_frame']),(3715,frame))
                self.assertTrue((ROOT/'assets'/record['image']).is_file())
                children=feedback.MatchScene(layer).children(3715,frame)
                actual=[c['symbol'] for c in children if not c.get('_skip')]
                source=[c['symbol'] for c in feedback.p.frames(3715)[0][frame-1] if c['symbol'] in allowed]
                self.assertEqual(actual,source)

    def test_all_sixteen_streaks_have_native_hud_scale_and_registration(self):
        perks=json.loads(asset_path('perks.json').read_text(encoding='utf8'))['perks']
        streaks=[p for p in perks if p['type']==6]
        self.assertEqual(len(streaks),16)
        for perk in streaks:
            record=self.records['match_streak_'+perk['id']]
            self.assertEqual(self.records['match_streak_text_'+perk['id']]['text'],perk['name']+' ready!')
            self.assertEqual(record['source_symbol'],2034)
            self.assertEqual(record['source_frame'],feedback.p.named_frame(2034,perk['id']))
            with feedback.p.Image.open(ROOT/'assets'/record['image']) as image:
                self.assertTrue(image.getbbox(),perk['id'])
                self.assertEqual(image.width,record['pixel_width'])
        for ident in ['match_hud_static','match_hud_shadow','match_hud_ready']:
            record=self.records[ident]
            self.assertEqual((record['width'],record['height']),(800,600))
        self.assertEqual(self.records['match_streak_text_active']['text'],'In Progress!')

    def test_end_dim_has_no_opacity_jump_when_the_morph_becomes_static(self):
        alpha=[]
        for frame in [101,108,115,125,135,143,144]:
            record=self.records[f'match_end_{frame}_under']
            with feedback.p.Image.open(ROOT/'assets'/record['image']) as image:
                alpha.append(image.getpixel((600,1000))[3])
        self.assertEqual(alpha[0],0)
        self.assertEqual(alpha,sorted(alpha))
        self.assertLess(abs(alpha[-1]-alpha[-2]),8,'the old exact-black-only transfer jumped by 64 alpha levels')


if __name__=='__main__':unittest.main()
