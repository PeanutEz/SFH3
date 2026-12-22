"""Real-export regressions for morph geometry, ratio, gradients and registration."""
import copy
import io
import math
from pathlib import Path
import struct
import sys
import unittest
from unittest.mock import patch
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import prepare_assets as p
from prepare_ui import UIScene


def tag(code, data=b""):
    return struct.pack("<H", code << 6 | len(data)) + data


def paths(node):
    return [n for n in node.iter() if n.tag == f"{{{p.NS}}}path"]


def png(sid, ratio):
    box = p.bounds(sid)
    w, h = box[1]-box[0]+4, box[3]-box[2]+4
    svg = p.svg_canvas(w, h, p.Scene().render(sid, ratio=ratio), offset=(2-box[0], 2-box[2]))
    scale = min(1, 256 / max(w, h))
    data = p.cairosvg.svg2png(bytestring=svg, output_width=max(1, math.ceil(w*scale)), output_height=max(1, math.ceil(h*scale)))
    return p.Image.open(io.BytesIO(data)).convert("RGBA")


class MorphShapeTests(unittest.TestCase):
    def setUp(self):
        self.unsupported = set(p.UNSUPPORTED)

    def tearDown(self):
        p.UNSUPPORTED.clear()
        p.UNSUPPORTED.update(self.unsupported)

    def test_all_49_exports_freeze_endpoints_and_midpoint_without_diagnostics(self):
        files = sorted((p.SOURCE / "morphshapes").glob("*.svg"))
        self.assertEqual(len(files), 49)
        self.assertEqual({p.LIB.definitions[int(f.stem)][0] for f in files}, {46, 84})
        before = set(p.UNSUPPORTED)
        animations = 0
        for file in files:
            original = ET.parse(file).getroot()
            animations += sum(n.tag.rsplit("}", 1)[-1].startswith("animate") for n in original.iter())
            for ratio in (0, 32768, 65535):
                rendered = p.Scene().render(int(file.stem), ratio=ratio)
                self.assertTrue(paths(rendered), file.name)
                self.assertFalse(any(n.tag.rsplit("}", 1)[-1].startswith("animate") for n in rendered.iter()))
                for source_path, result_path in zip(paths(original), paths(rendered)):
                    animation = next(n for n in source_path if n.get("attributeName") == "d")
                    start, end = animation.get("values").split(";")
                    actual = list(map(float, p.SVG_NUMBER.findall(result_path.get("d"))))
                    first, last = [list(map(float, p.SVG_NUMBER.findall(value))) for value in (start, end)]
                    expected = [a+(b-a)*ratio/65535 for a, b in zip(first, last)]
                    for a, b in zip(actual, expected):
                        self.assertAlmostEqual(a, b, places=7, msg=file.name)
        self.assertEqual(animations, 847)
        self.assertEqual(p.UNSUPPORTED, before)

    def test_all_exports_produce_visible_midpoint_pixels(self):
        for file in (p.SOURCE / "morphshapes").glob("*.svg"):
            self.assertIsNotNone(png(int(file.stem), 32768).getbbox(), file.name)

    def test_representative_raster_changes_geometry_gradient_and_alpha(self):
        for sid in (2153, 2098, 3215, 4148):
            images = [png(sid, ratio) for ratio in (0, 32768, 65535)]
            self.assertNotEqual(images[0].tobytes(), images[1].tobytes(), sid)
            self.assertNotEqual(images[1].tobytes(), images[2].tobytes(), sid)
        start, middle, end = [png(2153, ratio) for ratio in (0, 32768, 65535)]
        self.assertIsNotNone(start.getbbox())
        self.assertIsNotNone(middle.getbbox())
        self.assertIsNone(end.getbbox())  # Source ring fades fully to zero.

    def test_union_bounds_and_raw_registration_do_not_shift_expanding_ring(self):
        info = p.LIB.symbol_info(2153)
        self.assertEqual(info["start_bounds"], [-14.35, 14.35, -8.2, 8.2])
        self.assertEqual(info["end_bounds"], [-28.8, 28.8, -16.5, 16.5])
        self.assertEqual(info["bounds"], info["end_bounds"])
        rendered = p.Scene().render(2153)
        self.assertEqual(rendered.attrib, {})
        self.assertEqual(list(rendered)[0].attrib, {})  # No canvas-normalizing translation.
        self.assertEqual(paths(rendered)[0].get("d").split()[:2], ["M-14.35", "0.05"])
        im = png(2153, 0)
        left, top, right, bottom = im.getbbox()
        self.assertAlmostEqual((left+right)/2, im.width/2, delta=1)
        self.assertAlmostEqual((top+bottom)/2, im.height/2, delta=1)

    def test_original_gradient_transform_and_color_stop_interpolate(self):
        rendered = p.Scene().render(2098, ratio=32768)
        gradient = next(n for n in rendered.iter() if n.tag.endswith("linearGradient"))
        values = list(map(float, p.SVG_NUMBER.findall(gradient.get("gradientTransform"))))
        t = 32768/65535
        expected = [0, -(.078+(.1905-.078)*t), .0024, 0, 178.75, -38.2+(-136.3+38.2)*t]
        for a, b in zip(values, expected):
            self.assertAlmostEqual(a, b, places=8)
        original = ET.parse(p.SOURCE / "morphshapes/2153.svg").getroot()
        p.freeze_morph(original, 32768, 2153)
        ring = paths(original)[0]
        self.assertEqual(ring.get("fill"), "#5ebeef")
        self.assertAlmostEqual(float(ring.get("fill-opacity")), 1-t)

    def test_original_effect_and_lamp_timeline_pass_placement_ratio_through_both_scenes(self):
        for sid, frame in ((2160, 26), (3224, 6), (4153, 3), (2102, 6)):
            placement = next(c for c in p.frames(sid)[0][frame-1] if p.LIB.definitions[c['symbol']][0] in (46, 84))
            expected = paths(p.Scene().render(placement['symbol'], ratio=placement.get('ratio', 0)))[0].get('d')
            for scene in (p.Scene(), UIScene('extract')):
                actual = [n.get('d') for n in paths(scene.render(sid, frame))]
                self.assertIn(expected, actual, (sid, frame, type(scene)))

    def test_move_without_ratio_inherits_previous_ratio_until_explicit_update(self):
        initial = bytes([2|16]) + struct.pack('<HHH', 1, 2153, 12345)
        move = bytes([1|4]) + struct.pack('<H', 1) + b'\x00'
        ratio = bytes([1|16]) + struct.pack('<HH', 1, 65535)
        payload = struct.pack('<HH', 60000, 3) + tag(26, initial)+tag(1)+tag(26, move)+tag(1)+tag(26, ratio)+tag(1)+tag(0)
        lib = copy.copy(p.LIB)
        lib.definitions = {**lib.definitions, 60000: (39, payload)}
        display, _ = lib.frames(60000)
        self.assertEqual([frame[0]['ratio'] for frame in display], [12345, 12345, 65535])
        p.frames.cache_clear()
        try:
            with patch.object(p, 'LIB', lib):
                for scene in (p.Scene(), UIScene('extract')):
                    outputs = [paths(scene.render(60000, frame))[0].get('d') for frame in (1, 2, 3)]
                    self.assertEqual(outputs[0], outputs[1])
                    self.assertNotEqual(outputs[1], outputs[2])
        finally:
            p.frames.cache_clear()

    def test_mismatched_paths_report_diagnostic_and_remove_animation(self):
        root = ET.fromstring(f'<svg xmlns="{p.NS}"><path d="M0 0 L1 1"><animate attributeName="d" values="M0 0 L1 1;M0 0 Q1 1 2 2"/></path></svg>')
        p.freeze_morph(root, 32768, 99999)
        self.assertEqual(paths(root)[0].get('d'), 'M0 0 L1 1')
        self.assertEqual(len(list(paths(root)[0])), 0)
        self.assertIn('morph 99999 d: incompatible morph endpoint structure', p.UNSUPPORTED)
        for ratio in (-1, 65536, 0.5):
            with self.assertRaises(ValueError):
                p.freeze_morph(copy.deepcopy(root), ratio, 99999)


if __name__ == '__main__':
    unittest.main()
