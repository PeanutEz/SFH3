"""Guard the actual ItemBox display list, not a substitute card design."""
import json
import sys
import unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tools'))
import prepare_assets as p
import prepare_ui as ui
from asset_layout import asset_path
from PIL import Image


class ItemBoxSource(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data=json.loads(asset_path('itembox.json').read_text())

    def test_every_frame_preserves_both_masks_and_all_placement_and_alpha(self):
        source=p.frames(2380)[0]
        self.assertEqual(len(source),47)
        self.assertEqual(len(self.data['frames']),len(source))
        for actual,original in zip(self.data['frames'],source):
            self.assertEqual(actual,[{k:c[k] for k in ('symbol','depth','name','matrix','clip_depth','color_transform','filters') if k in c} for c in original])

    def test_vector_mask_uses_geometry_even_though_source_hit_fill_is_transparent(self):
        record=self.data['parts']['mask']
        with Image.open(ROOT/'assets'/record['texture']) as mask:
            self.assertEqual(mask.getchannel('A').getextrema(),(0,255))
            self.assertEqual(mask.getpixel((mask.width//2,mask.height//2))[3],255)
        # A transparent mask was the regression that hid every runtime card.
        self.assertEqual(next(c for c in p.frames(2170)[0][0])['symbol'],224)

    def test_all_hero_boxes_keep_parent_scale_and_stage_registration(self):
        expected={}
        for sid,origin in [(2470,[0,136]),(2447,[800,136])]:
            for c in p.frames(sid)[0][0]:
                if c.get('symbol')==2380:
                    m=c['matrix'][:];m[4]+=origin[0];m[5]+=origin[1];expected[c['name']]=m
        self.assertEqual(self.data['heroes'],expected)
        self.assertEqual(len(expected),13)

    def test_dynamic_fields_keep_source_typography_and_glyph_coverage(self):
        for frame in (1,2):
            expected={n['name']:n for n in ui.UIScene('extract').nodes(2377,frame) if n['name'].startswith('txt_')}
            for field in self.data['fields'][str(frame)]:
                for key in ('x','y','width','height','font','font_size','align'):
                    self.assertEqual(field[key],expected[field['name']][key])
                font=self.data['fonts'][field['glyph_font']]
                self.assertTrue(set('ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789$%')<=set(font['glyphs']))
                with Image.open(ROOT/'assets'/font['texture']) as image:
                    for glyph in font['glyphs'].values():
                        x,y,w,h=glyph['rect'];self.assertLessEqual(x+w,image.width);self.assertLessEqual(y+h,image.height)

    def test_footer_and_infobox_use_original_menu_symbols(self):
        screens={s['id']:s for s in json.loads(asset_path('ui_panels.json').read_text())['screens']}
        self.assertEqual(screens['menu_footer']['pivot'],[0,-572])
        self.assertEqual((screens['menu_footer']['width'],screens['menu_footer']['height']),(800,28))
        for frame in (1,3,5):
            item=screens[f'source_info_{frame}'];self.assertEqual((item['source_symbol'],item['source_frame']),(2547,frame))
            self.assertEqual(next(n for n in item['nodes'] if n['name']=='txt_desc')['font_size'],12.)


if __name__=='__main__':unittest.main()
