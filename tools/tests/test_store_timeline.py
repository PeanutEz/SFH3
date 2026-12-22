"""Keep the Store decoration's source frames and source viewport registration."""
import hashlib
import json
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from asset_layout import asset_path
sys.path.insert(0, str(ROOT / ".tools/python"))
from PIL import Image
import prepare_ui as ui
import prepare_assets as p


class OriginalStoreTimelineTests(unittest.TestCase):
    def test_lamp_is_detached_from_plate_and_all_frames_have_stable_registration(self):
        store_frame = p.named_frame(2913, "store")
        children = ui.UIScene("store").children(2913, store_frame)
        self.assertTrue(next(c for c in children if c.get("symbol") == 2722)["_skip"])
        screens = json.loads((asset_path('ui.json')).read_text())["screens"]
        frames = sorted([s for s in screens if s["id"].startswith("store_keeper_")], key=lambda s: s["source_frame"])
        self.assertEqual(len(frames), len(p.frames(2722)[0]))
        self.assertEqual([f["source_frame"] for f in frames], list(range(1, 20)))
        first = frames[0]
        self.assertAlmostEqual(-first["pivot"][0], 29.3)
        self.assertAlmostEqual(-first["pivot"][1], 49.0)
        hashes = set()
        for frame in frames:
            self.assertEqual(frame["source_symbol"], 2722)
            self.assertEqual((frame["fps"], frame["loop"]), (30, True))
            self.assertEqual((frame["width"], frame["height"], frame["pivot"]), (first["width"], first["height"], first["pivot"]))
            path = ROOT / "assets" / frame["image"]
            with Image.open(path) as image:
                self.assertEqual(image.size, (frame["width"] * 2, frame["height"] * 2))
                self.assertGreater(image.getbbox()[2], 0)
                self.assertEqual(image.convert('RGBA').getextrema()[3], (255,255),
                                 'opaque patch prevents linear-space glow blending, including every edge')
            self.assertEqual(frame['source_role'],'jackpot_lamp_animation')
            hashes.add(hashlib.sha256(path.read_bytes()).hexdigest())
        self.assertGreater(len(hashes), 1, "timeline must not freeze every frame at source frame1")

    def test_lamp_patch_bakes_srgb_alpha_and_preserves_background_at_edges(self):
        # A half-transparent red lamp over dark scenery must use source sRGB
        # channel interpolation, not the brighter linear-space result.
        plate=Image.new('RGBA',(8,8),(10,20,30,255))
        lamp=Image.new('RGBA',(4,4),(0,0,0,0))
        lamp.putpixel((2,2),(200,30,10,128))
        patch=ui.store_lamp_composite(plate,lamp,(1.3,1.0))
        self.assertEqual(patch.getpixel((2,2)),(105,25,20,255))
        self.assertEqual(patch.getpixel((0,0)),(10,20,30,255))
        self.assertEqual(patch.getpixel((3,3)),(10,20,30,255))


if __name__ == "__main__":
    unittest.main()
