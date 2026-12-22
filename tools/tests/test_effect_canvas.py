"""Original animation poses must fit a shared atlas cell without pivot drift."""
import io
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import prepare_assets as p
from prepare_effects import effect_canvas, weapon_effects, effect_art
from prepare_ui import UIScene


class EffectCanvasTests(unittest.TestCase):
    def placement(self,name):
        frame=p.named_frame(4189,name)
        return frame,next(c for c in p.frames(4189)[0][frame-1] if c.get('name')=='MC')

    def test_bh_buff_filters_preserve_source_order_colours_and_inner_glow(self):
        expected={'healthPickup':([1,6,2],[0,255,0,255]),'armorPickup':([1,6],None),
                  'shieldHex':([2],[255,255,153,255]),'surgeGreen':([1,2],[102,255,0,255]),
                  'critBoost':([2],[102,255,0,255]),'aimBoost':([2],[102,255,0,255]),
                  'healthRegen':([2],[102,255,0,255]),'tankFire':([1,2,2],[204,204,204,255])}
        for name,(kinds,colour) in expected.items():
            _,placement=self.placement(name)
            self.assertEqual([f['type'] for f in placement['filters']],kinds,name)
            if colour:self.assertEqual(placement['filters'][-1]['color_rgba'],colour,name)
            art=effect_art(UIScene('extract'),placement,1)
            # The single placement graph must keep the source list order;
            # grayscale may not move ahead of the preceding blur.
            graphs=[f for f in art.iter(f'{{{p.NS}}}filter') if f.get('id','').startswith('bhplacement')]
            self.assertEqual(len(graphs),1)
            passes=[node for node in graphs[0] if node.get('result','').endswith('out')]
            self.assertEqual([n.get('result') for n in passes],[f'pass{i}out' for i in range(len(kinds))])
            if name=='tankFire':
                self.assertTrue(any(n.tag.endswith('feFuncA') and n.get('tableValues')=='1 0' for n in graphs[0].iter()))

    def test_source_boost_filter_recovers_green_halo_without_clipping_or_pivot_shift(self):
        frame,placement=self.placement('critBoost')
        width,height,offset,pivot=effect_canvas(frame,placement)
        filtered=effect_art(UIScene('extract'),placement,7)
        raw_placement={**placement,'filters':[]}
        raw=effect_art(UIScene('extract'),raw_placement,7)
        def raster(node):
            return p.Image.open(io.BytesIO(p.svg_to_png(bytestring=p.svg_canvas(width,height,node,offset)))).convert('RGBA')
        actual,plain=raster(filtered),raster(raw)
        self.assertNotEqual(actual.tobytes(),plain.tobytes())
        self.assertTrue(any(g>r and a>0 for r,g,b,a in actual.get_flattened_data()),'source green glow must survive around the red crit sprite')
        self.assertFalse(any(g>r and a>0 for r,g,b,a in plain.get_flattened_data()))
        alpha=actual.getchannel('A')
        self.assertIsNone(alpha.crop((0,0,width,1)).getbbox())
        self.assertIsNone(alpha.crop((0,height-1,width,height)).getbbox())
        self.assertIsNone(alpha.crop((0,0,1,height)).getbbox())
        self.assertIsNone(alpha.crop((width-1,0,width,height)).getbbox())
        before=p.bounds(4189,frame)
        self.assertEqual([pivot[i]-offset[i] for i in range(2)],[int(before[1]-before[0])/2,int(before[3]-before[2])/2])

    def test_runtime_weapon_effects_resolve_original_defaults_and_overrides(self):
        import json
        exported = json.loads((p.ROOT / 'assets/derived/scripts/effects.json').read_text(encoding='utf8'))
        self.assertEqual(exported['weapon_effects'], weapon_effects())
        effects = {record['id']: record for record in exported['weapon_effects']}
        for gun, shoot, hit, no_blood in [
            ('XM8A1', 'smoke', 'bulletspark', False),
            ('Intervention', 'bigsmoke', 'bulletspark', False),
            ('R870', 'bigsmoke', 'bulletspark', False),
            ('SMAWG', 'bigsmoke', 'explosionSmall', False),
            ('Knife', '', 'bulletspark', False),
            ('Tesla', '', 'lightningPurple', True),
            ('Freeze Ray', 'shard', 'bulletsparkIce', True),
            ('Ion Cannon', 'beam', 'bulletsparkAcid', True),
            ('turret', 'smoke', 'bulletspark', False),
        ]:
            with self.subTest(gun=gun):
                self.assertEqual((effects[gun]['shoot'], effects[gun]['hit'], effects[gun]['no_blood']),
                                 (shoot, hit, no_blood))
        available = {clip['id'] for clip in exported['effects']} | {''}
        for record in effects.values():
            self.assertIn(record['shoot'], available, record['id'])
            self.assertIn(record['hit'], available, record['id'])

    def test_every_source_effect_timeline_fits_and_keeps_bh_registration(self):
        for label in p.frames(4189)[1]:
            if label['name'] in {'nothing', 'bigText', 'expText', 'pickups', 'radar'}:
                continue
            frame = label['frame']
            placement = next(c for c in p.frames(4189)[0][frame-1] if c.get('name') == 'MC')
            width, height, offset, pivot = effect_canvas(frame, placement)
            full = p.transformed_bounds(p.timeline_bounds(placement['symbol']), placement['matrix'])
            self.assertGreaterEqual(full[0]+offset[0], 1, label['name'])
            self.assertGreaterEqual(full[2]+offset[1], 1, label['name'])
            self.assertLessEqual(full[1]+offset[0], width-1, label['name'])
            self.assertLessEqual(full[3]+offset[1], height-1, label['name'])
            original = p.bounds(4189, frame)
            self.assertAlmostEqual(pivot[0]-offset[0], int(original[1]-original[0])/2)
            self.assertAlmostEqual(pivot[1]-offset[1], int(original[3]-original[2])/2)

    def test_acid_spark_pixels_outside_old_canvas_are_preserved(self):
        frame = p.named_frame(4189, 'bulletsparkAcid')
        placement = next(c for c in p.frames(4189)[0][frame-1] if c.get('name') == 'MC')
        sid = placement['symbol']
        width, height, offset, _ = effect_canvas(frame, placement)
        recovered = 0
        first = p.bounds(4189, frame)
        for index in range(1, len(p.frames(sid)[0])+1):
            wrapper = p.element('g', transform='matrix('+' '.join(map(str, placement['matrix']))+')')
            wrapper.append(UIScene('extract').render(sid, index))
            image = p.Image.open(io.BytesIO(p.cairosvg.svg2png(bytestring=p.svg_canvas(width, height, wrapper, offset)))).convert('RGBA')
            alpha = image.getchannel('A')
            self.assertIsNone(alpha.crop((0, 0, width, 1)).getbbox())
            self.assertIsNone(alpha.crop((0, height-1, width, height)).getbbox())
            old_width, old_height = int(first[1]-first[0]), int(first[3]-first[2])
            old_crop = alpha.crop((offset[0], offset[1], offset[0]+old_width, offset[1]+old_height))
            recovered += sum(v*n for v, n in enumerate(alpha.histogram())) - sum(v*n for v, n in enumerate(old_crop.histogram()))
        self.assertGreater(recovered, 0, 'Regression fixture must contain pixels the first-frame canvas lost')


if __name__ == '__main__':
    unittest.main()
