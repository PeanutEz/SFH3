"""Verify layout migrations preserve media and reject unsafe/ambiguous moves."""
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from asset_layout import (asset_ref, check_layout, migrate, normalize_references,
                          relative_path)


TEST_TMP = Path(__file__).resolve().parents[2] / "artifacts" / "layout-test-temp"
TEST_TMP.mkdir(parents=True, exist_ok=True)


class AssetLayoutTests(unittest.TestCase):
    def test_source_categories_and_idempotent_references(self):
        examples = {"ui_store.png": "frames/ui_store.png",
                    "ui_icon_eng.png": "images/ui_icon_eng.png",
                    "ui_store_keeper_1.png": "sprites/ui_store_keeper_1.png",
                    "character_atlas.png": "sprites/character_atlas.png",
                    "weapon_variants_ak12_r1_native.png": "sprites/weapon_variants_ak12_r1_native.png",
                    "factory_mask.png": "images/factory_mask.png",
                    "factory_mask.svg": "shapes/factory_mask.svg",
                    "ui.json": "scripts/ui.json", "death.mp3": "sounds/death.mp3",
                    "QTypeSquare-Bold.ttf": "fonts/QTypeSquare-Bold.ttf"}
        for old, new in examples.items():
            with self.subTest(old=old):
                self.assertEqual(relative_path(old).as_posix(), new)
                self.assertEqual(asset_ref(new), "derived/" + new)
                self.assertEqual(asset_ref(asset_ref(old)), asset_ref(old))

    def test_unsafe_paths_and_colliding_dictionary_keys_are_rejected(self):
        for name in ("../secret.png", "/outside.png", "C:/outside.png", "derived/../../x.json"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                relative_path(name)
        with self.assertRaises(ValueError):
            normalize_references({"derived/a.png": 1, "derived/images/a.png": 2})

    def test_migration_preserves_media_rewrites_shared_links_and_refreshes_hashes(self):
        with tempfile.TemporaryDirectory(dir=TEST_TMP) as temp:
            output = Path(temp)
            media = b"unmodified binary media\x00\xff"
            (output / "factory_mask.png").write_bytes(media)
            original = {"visual": "derived/factory_mask.png",
                        "source": "scripts/Arena.as", "source_symbol": 3454}
            (output / "factory.json").write_text(json.dumps(original), encoding="utf8")
            maps = {"maps": [{"manifest": "derived/factory.json", "manifest_sha256": "old"}]}
            (output / "maps.json").write_text(json.dumps(maps), encoding="utf8")
            (output / "shared.json").write_text(json.dumps({"derived/factory_mask.png":
                                                          ["derived/factory_mask.png"]}), encoding="utf8")
            result = migrate(output)
            self.assertEqual(result["moved"], 4)
            self.assertEqual((output / "images/factory_mask.png").read_bytes(), media)
            factory = json.loads((output / "scripts/factory.json").read_text(encoding="utf8"))
            self.assertEqual(factory["source"], original["source"])
            self.assertEqual(factory["visual"], "derived/images/factory_mask.png")
            stored = json.loads((output / "scripts/maps.json").read_text(encoding="utf8"))
            self.assertEqual(stored["maps"][0]["manifest_sha256"],
                             hashlib.sha256((output / "scripts/factory.json").read_bytes()).hexdigest())
            self.assertEqual(check_layout(output)["errors"], [])
            index = (output / "symbolClass/asset-layout.json").read_bytes()
            self.assertEqual(migrate(output)["moved"], 0)
            self.assertEqual((output / "symbolClass/asset-layout.json").read_bytes(), index)

    def test_conflict_or_malformed_json_fails_before_any_move(self):
        for conflict in (True, False):
            with self.subTest(conflict=conflict), tempfile.TemporaryDirectory(dir=TEST_TMP) as temp:
                output = Path(temp)
                (output / "a.png").write_bytes(b"keep me")
                if conflict:
                    (output / "images").mkdir()
                    (output / "images/a.png").write_bytes(b"existing")
                else:
                    (output / "z.json").write_text("invalid json", encoding="utf8")
                with self.assertRaises(ValueError):
                    migrate(output)
                self.assertEqual((output / "a.png").read_bytes(), b"keep me")

    def test_layout_check_reports_dangling_references(self):
        with tempfile.TemporaryDirectory(dir=TEST_TMP) as temp:
            output = Path(temp)
            (output / "scripts").mkdir()
            (output / "scripts/ui.json").write_text('{"image":"derived/images/missing.png"}', encoding="utf8")
            errors = check_layout(output)["errors"]
            self.assertTrue(any("missing.png" in error for error in errors))

    def test_missing_map_manifest_fails_before_moves(self):
        with tempfile.TemporaryDirectory(dir=TEST_TMP) as temp:
            output = Path(temp)
            (output / "a.png").write_bytes(b"keep me")
            (output / "maps.json").write_text(
                '{"maps":[{"manifest":"derived/missing.json","manifest_sha256":"old"}]}',
                encoding="utf8")
            with self.assertRaises(ValueError):
                migrate(output)
            self.assertTrue((output / "a.png").exists())

    def test_layout_check_rejects_wrong_categories_and_missing_root(self):
        with tempfile.TemporaryDirectory(dir=TEST_TMP) as temp:
            output = Path(temp)
            self.assertTrue(check_layout(output / "absent")["errors"])
            (output / "fonts").mkdir()
            (output / "fonts/death.mp3").write_bytes(b"audio")
            self.assertTrue(any("Incorrect asset category" in error
                                for error in check_layout(output)["errors"]))


if __name__ == "__main__":
    unittest.main()
