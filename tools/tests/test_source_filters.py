"""Raster checks for source blur/glow/shadow, using the actual resvg path."""
import io
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import prepare_assets as p


class SourceFilterTests(unittest.TestCase):
    def setUp(self):
        self.unsupported = set(p.UNSUPPORTED)

    def tearDown(self):
        p.UNSUPPORTED.clear()
        p.UNSUPPORTED.update(self.unsupported)

    def render(self, effect):
        content = p.element('rect', x=24, y=24, width=16, height=16, fill='#ff0000')
        content = p.Scene().blur_wrapper({'filters': [effect]}, content)
        data = p.svg_to_png(bytestring=p.svg_canvas(64, 64, content))
        return p.Image.open(io.BytesIO(data)).convert('RGBA')

    @staticmethod
    def glow(**extra):
        return dict(type=2, blur_x=12, blur_y=12, passes=1,
                    color_rgba=[0, 0, 255, 255], strength=2,
                    inner=False, knockout=False, composite_source=True, **extra)

    def test_outer_glow_keeps_original_center_and_adds_source_colour_outside(self):
        image = self.render(self.glow())
        self.assertEqual(image.getpixel((32, 32)), (255, 0, 0, 255))
        red, green, blue, alpha = image.getpixel((20, 32))
        self.assertEqual((red, green, blue), (0, 0, 255))
        self.assertGreater(alpha, 0)
        self.assertLess(alpha, 255)
        self.assertEqual(image.getpixel((0, 0))[3], 0)

    def test_drop_shadow_follows_source_angle_and_distance(self):
        effect = self.glow()
        effect.update(type=0, angle_radians=0, distance=16, blur_x=2, blur_y=2)
        image = self.render(effect)
        self.assertGreater(image.getpixel((50, 32))[3], 0)
        self.assertEqual(image.getpixel((14, 32))[3], 0)
        self.assertEqual(image.getpixel((32, 32)), (255, 0, 0, 255))

    def test_blur_softens_both_sides_of_the_source_edge(self):
        image = self.render(dict(type=1, blur_x=12, blur_y=12, passes=1))
        self.assertGreater(image.getpixel((22, 32))[3], 0)
        self.assertLess(image.getpixel((25, 32))[3], 255)
        self.assertEqual(image.getpixel((22, 32))[:3], (255, 0, 0))

    def test_unimplemented_inner_filter_stays_explicit_in_audit(self):
        effect = self.glow()
        effect['inner'] = True
        image = self.render(effect)
        self.assertEqual(image.getpixel((20, 32))[3], 0)
        self.assertTrue(any('filter type 2 inner=True' in s for s in p.UNSUPPORTED))


if __name__ == '__main__':
    unittest.main()
