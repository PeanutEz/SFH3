"""Exercise every original bitmap fill and decoded source filter family."""
import base64
import copy
import io
from pathlib import Path
import struct
import sys
import unittest
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import prepare_assets as p
from swf_extract import filters, shape_bitmap_dependencies


def decode(href):
    return p.Image.open(io.BytesIO(base64.b64decode(href.split(",", 1)[1]))).convert("RGBA")


class BitmapRenderingTests(unittest.TestCase):
    def setUp(self):
        self.unsupported = set(p.UNSUPPORTED)

    def tearDown(self):
        p.UNSUPPORTED.clear()
        p.UNSUPPORTED.update(self.unsupported)

    def test_every_original_bitmap_renders_with_native_dimensions(self):
        images = sorted((p.SOURCE / "images").iterdir())
        self.assertEqual(len(images), 35)
        for path in images:
            sid = int(path.stem)
            self.assertIn(p.LIB.definitions[sid][0], (6, 20, 21, 35, 36, 90))
            rendered = p.Scene().render(sid)
            actual = decode(rendered.get(f"{{{p.XLINK}}}href"))
            with p.Image.open(path) as original:
                self.assertEqual(actual.size, original.size)
                self.assertEqual(actual.tobytes(), original.convert("RGBA").tobytes())
                self.assertEqual(p.bounds(sid), (0, original.width, 0, original.height))
        self.assertEqual(p.UNSUPPORTED, self.unsupported)

    def test_all_47_embedded_bitmap_fills_receive_rgba_transform(self):
        count = 0
        tint = {"mult": [0, 0, 0, .5], "add": [17, 31, 63, 0]}
        for path in sorted((p.SOURCE / "shapes").glob("*.svg")):
            root = ET.parse(path).getroot()
            for source in root.iter(f"{{{p.NS}}}image"):
                count += 1
                node = copy.deepcopy(source)
                original = decode(node.get(f"{{{p.XLINK}}}href"))
                attributes = dict(node.attrib)
                p.apply_color(node, tint)
                actual = decode(node.get(f"{{{p.XLINK}}}href"))
                self.assertEqual(actual.size, original.size, path.name)
                self.assertEqual(actual.getextrema()[:3], ((17, 17), (31, 31), (63, 63)), path.name)
                self.assertEqual(actual.getchannel("A").tobytes(), original.getchannel("A").point([round(v*.5) for v in range(256)]).tobytes())
                for key, value in attributes.items():
                    if key != f"{{{p.XLINK}}}href":
                        self.assertEqual(node.get(key), value)
        self.assertEqual(count, 47)
        self.assertEqual(p.UNSUPPORTED, self.unsupported)

    def test_identity_preserves_original_image_bytes_and_plain_href_works(self):
        node = p.Scene().render(18)
        original = node.get(f"{{{p.XLINK}}}href")
        p.apply_color(node, p.IDENTITY_COLOR)
        self.assertEqual(node.get(f"{{{p.XLINK}}}href"), original)
        node.set("href", node.attrib.pop(f"{{{p.XLINK}}}href"))
        p.apply_color(node, {"mult": [1, 1, 1, 0], "add": [0, 0, 0, 255]})
        self.assertEqual(decode(node.get("href")).getextrema()[3], (255, 255))

    def test_original_stun_baton_custom_frame_tints_bitmap_green(self):
        placement = next(child for child in p.frames(844)[0][279] if child["symbol"] == 837)
        self.assertEqual(placement["color_transform"]["add"], [102, 255, 153, 0])
        rendered = p.Scene().render(844, 280)
        images = list(rendered.iter(f"{{{p.NS}}}image"))
        self.assertTrue(images)
        for node in images:
            image = decode(node.get(f"{{{p.XLINK}}}href", node.get("href")))
            self.assertEqual(image.getextrema()[:3], ((102, 102), (255, 255), (153, 153)))

    def test_missing_external_image_is_reported_without_reading_it(self):
        node = p.element("image", href="file:///unrelated/image.png")
        p.apply_color(node, {"mult": [0, 0, 0, 1], "add": [255, 0, 0, 0]})
        self.assertIn("bitmap color transform not applied: expected an embedded base64 image", p.UNSUPPORTED)
        self.assertEqual(node.get("href"), "file:///unrelated/image.png")


class SourceFilterTests(unittest.TestCase):
    def test_all_3019_shape_records_resolve_all_35_bitmap_ids(self):
        dependencies = {sid: shape_bitmap_dependencies(code, data)
                        for sid, (code, data) in p.LIB.definitions.items()
                        if code in (2, 22, 32, 83)}
        self.assertEqual(len(dependencies), 3019)
        self.assertEqual(sum(bool(ids) for ids in dependencies.values()), 42)
        exported = {int(path.stem) for path in (p.SOURCE / "images").iterdir()}
        self.assertEqual(set().union(*dependencies.values()), exported)
        # Original gun-art shapes use bitmap834 and unavailable0xffff styles;
        # the latter must never become an unresolved dependency or fake file.
        code, data = p.LIB.definitions[835]
        self.assertEqual(shape_bitmap_dependencies(code, data), {834})
        self.assertEqual(shape_bitmap_dependencies(code, data, include_unavailable=True), {834, 65535})
        self.assertEqual(dependencies[3810], {3808, 3809})

    def test_every_source_filter_decodes_parameters_and_preserves_bytes(self):
        kinds, count = set(), 0
        for sid, (code, _) in p.LIB.definitions.items():
            if code != 39:
                continue
            for frame in p.frames(sid)[0]:
                for child in frame:
                    for item in child.get("filters", []):
                        kinds.add(item["type"])
                        count += 1
                        if item["type"] == 6:
                            self.assertEqual(len(item["matrix"]), 20)
                            continue
                        self.assertGreaterEqual(item["blur_x"], 0)
                        self.assertGreaterEqual(item["blur_y"], 0)
                        self.assertGreaterEqual(item["passes"], 0)
                        raw = bytes.fromhex(item["raw_hex"])
                        decoded, end = filters(bytes([1, item["type"]]) + raw, 0)
                        self.assertEqual(end, 2+len(raw))
                        self.assertEqual(decoded, [item])
                        if item["type"] != 1:
                            self.assertGreaterEqual(item["strength"], 0)
                            self.assertIs(type(item["inner"]), bool)
        self.assertEqual(kinds, {0, 1, 2, 3, 6})
        self.assertEqual(count, 5840)

    def test_fixed_signed_fields_and_packed_flags_do_not_shift_next_filter(self):
        shadow = bytes([12, 34, 56, 78]) + struct.pack("<iiiiH", 2*65536, 3*65536, -32768, -2*65536, 384) + bytes([0x80 | 0x40 | 0x20 | 7])
        blur = struct.pack("<iiB", 4*65536, 5*65536, 3 << 3)
        decoded, end = filters(bytes([2, 0]) + shadow + bytes([1]) + blur, 0)
        self.assertEqual(end, 35)
        self.assertEqual(decoded[0]["color_rgba"], [12, 34, 56, 78])
        self.assertEqual(decoded[0]["angle_radians"], -.5)
        self.assertEqual(decoded[0]["distance"], -2)
        self.assertEqual(decoded[0]["strength"], 1.5)
        self.assertEqual(decoded[0]["passes"], 7)
        self.assertTrue(decoded[0]["inner"] and decoded[0]["knockout"] and decoded[0]["composite_source"])
        self.assertEqual((decoded[1]["blur_x"], decoded[1]["blur_y"], decoded[1]["passes"]), (4, 5, 3))


if __name__ == "__main__":
    unittest.main()
