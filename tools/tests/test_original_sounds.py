"""Source-to-asset links for original sounds, including unused scripted cues."""
import hashlib
import json
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from asset_layout import asset_path
from prepare_sounds import catalog


class OriginalSoundTests(unittest.TestCase):
    def test_catalog_tracks_every_source_class_and_exact_embedded_bytes(self):
        stored = json.loads((asset_path('sounds.json')).read_text())
        self.assertEqual(stored, catalog())
        self.assertEqual(len(stored["sounds"]), len(list((ROOT / "SFH3_datas/scripts").glob("S_*.as"))))
        for sound in stored["sounds"]:
            with self.subTest(sound=sound["id"]):
                original = (ROOT / "SFH3_datas" / sound["source"]).read_bytes()
                self.assertEqual((ROOT / "assets" / sound["path"]).read_bytes(), original)
                self.assertEqual(sound["sha256"], hashlib.sha256(original).hexdigest())
                for link in sound["references"]:
                    line = (ROOT / "SFH3_datas" / link["source"]).read_text().splitlines()[link["line"] - 1]
                    self.assertEqual(link["code"], line.strip())
                    self.assertIn(sound["id"], line)

    def test_pickup_and_skill_sounds_have_real_gameplay_source_links(self):
        sounds = {s["id"]: s for s in catalog()["sounds"]}
        for identifier in ("S_Heal", "S_Ammo", "S_Equip"):
            self.assertTrue(any(r["source"] == "scripts/NodePickup.as" for r in sounds[identifier]["references"]))
        for identifier in ("S_Radar", "S_Skill", "S_Powerup", "S_AcidHit"):
            self.assertTrue(any(r["source"] == "scripts/Unit.as" for r in sounds[identifier]["references"]))


if __name__ == "__main__":
    unittest.main()
