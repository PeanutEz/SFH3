"""Check display-list inheritance and concrete original-data conversion contracts."""
import json
import struct
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from asset_layout import asset_path
sys.path.insert(0, str(ROOT / ".tools" / "python"))
from swf_extract import Library, placement
from PIL import Image


def tag(code, payload=b""):
    if len(payload) < 63:
        return struct.pack("<H", (code << 6) | len(payload)) + payload
    return struct.pack("<HI", (code << 6) | 63, len(payload)) + payload


class DisplayListTests(unittest.TestCase):
    def test_move_retains_symbol_name_and_matrix_then_remove_clears_depth(self):
        first = bytes([2 | 4 | 32]) + struct.pack("<HH", 7, 123) + b"\x00" + b"shoulder\0"
        update = bytes([1 | 8]) + struct.pack("<H", 7) + b"\x00"
        payload = struct.pack("<HH", 10, 3) + tag(26, first) + tag(1) + tag(26, update) + tag(1) + tag(28, struct.pack("<H", 7)) + tag(1) + tag(0)
        lib = Library.__new__(Library)
        lib.definitions = {10: (39, payload)}
        frames, _ = lib.frames(10)
        self.assertEqual(frames[1][0]["symbol"], 123)
        self.assertEqual(frames[1][0]["name"], "shoulder")
        self.assertEqual(frames[1][0]["matrix"], [1, 0, 0, 1, 0, 0])
        self.assertEqual(frames[2], [])
        self.assertNotIn("color_transform", frames[0][0])

    def test_placeobject3_color_matrix_and_bitmap_cache_are_decoded(self):
        identity = [1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0]
        payload = bytes([2 | 4, 1 | 4]) + struct.pack("<HH", 1, 3118) + b"\x00" + bytes([1, 6]) + struct.pack("<20f", *identity) + b"\x01"
        item = placement(70, payload)
        self.assertEqual(item["filters"], [{"type": 6, "matrix": identity}])
        self.assertEqual(item["cache_as_bitmap"], 1)
        self.assertNotIn("extension_hex", item)


class SourceSliceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lib = Library(ROOT / "SFH3_datas/scripts/_assets/assets.swf")
        cls.factory = json.loads((asset_path('factory.json')).read_text(encoding="utf8"))
        cls.character = json.loads((asset_path('character.json')).read_text(encoding="utf8"))

    def test_factory_spawn_and_navigation_preserve_original_coordinates(self):
        source, labels = self.lib.frames(3454)
        self.assertEqual(next(x["frame"] for x in labels if x["name"] == "factory"), 3)
        original = [c for c in source[2] if c.get("symbol") == 3028]
        self.assertEqual(len(self.factory["spawns"]), len(original))
        first = self.factory["spawns"][0]
        self.assertEqual((first["id"], first["team"], first["x"], first["y"]), ("a", 1, 92.75, 707.15))
        graph = {w["id"]: w for w in self.factory["waypoints"]}
        self.assertEqual(graph["a"]["connectors"], ["q"])
        for wp in graph.values():
            self.assertTrue(set(wp["connectors"]) <= graph.keys())

    def test_collision_retains_color_and_nonbinary_alpha(self):
        im = Image.open(asset_path('factory_mask.png')).convert("RGBA")
        self.assertEqual(im.size, (2872, 1148))
        self.assertEqual(im.getpixel((100, 750)), (255, 0, 0, 255))
        self.assertEqual(im.getpixel((1300, 100)), (0, 0, 0, 0))
        pit = im.getpixel((1300, 1100))
        self.assertEqual(pit[3], 204)
        self.assertGreater(pit[0], 0)
        self.assertLess(pit[0], 255)

    def test_character_anchors_match_original_holders_without_preview_parts(self):
        first = self.character["frames"][0]
        self.assertEqual(first["head"], [3.2, -61.15])
        self.assertEqual(first["shoulder"], [1.9, -52.05])
        self.assertIn("headhold", self.character["body_excludes"])
        self.assertEqual(self.character["source"]["body_frame"], 81)
        body = Image.open(asset_path('character_atlas.png')).convert("RGBA")
        cell = body.crop((0, 0, 256, 256))
        self.assertIsNone(cell.crop((0, 0, 256, 100)).getbbox())
        self.assertIsNotNone(cell.crop((95, 140, 165, 200)).getbbox())

    def test_arm_reload_matches_source_callback_range(self):
        reload = self.character["arm_animations"]["reload"]["source_frames"]
        self.assertEqual((reload[0], reload[-1], len(reload)), (315, 356, 42))
        events = {e["source_frame"]: e["event"] for e in self.character["arm_events"]}
        self.assertEqual(events[356], "doneReload")
        secondary = self.character["secondary_arm_animations"]["reload"]["source_frames"]
        self.assertEqual((secondary[0], secondary[-1], len(secondary)), (8, 36, 29))


if __name__ == "__main__":
    unittest.main()
