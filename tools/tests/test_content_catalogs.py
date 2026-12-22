"""Verify original map/mission/weapon coverage against the read-only source."""
import json
import hashlib
import sys
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from asset_layout import asset_path
sys.path.insert(0, str(ROOT / ".tools/python"))
from PIL import Image
from swf_extract import Library
from prepare_missions import extract_missions
import prepare_assets as p


class OriginalCatalogTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lib = Library(ROOT / "SFH3_datas/scripts/_assets/assets.swf")
        cls.catalog = json.loads((asset_path('maps.json')).read_text())

    def test_all_maps_retain_original_nodes_and_objectives(self):
        source_frames, labels = self.lib.frames(3454)
        source_labels = {label["name"]: label["frame"] for label in labels}
        self.assertEqual(len(self.catalog["maps"]), 13)
        self.assertFalse(self.catalog["unavailable"])
        for entry in self.catalog["maps"]:
            with self.subTest(map=entry["id"]):
                manifest = json.loads((ROOT / "assets" / entry["manifest"]).read_text())
                self.assertEqual(manifest["source"]["frame"], source_labels[entry["id"]])
                source = source_frames[source_labels[entry["id"]] - 1]
                for key, sid in (("spawns", 3028), ("waypoints", 3025), ("actions", 3020), ("pickups", 3066), ("ctf_flags", 3057), ("holdpoints", 3041)):
                    originals = {(c["depth"], c.get("name", ""), *c["matrix"][4:6]) for c in source if c["symbol"] == sid}
                    derived = {(c["depth"], c["instance_name"], c["x"], c["y"]) for c in manifest[key]}
                    self.assertEqual(derived, originals, key)
                self.assertEqual({f["team"] for f in manifest["ctf_flags"]}, {1, 2})
                self.assertTrue(manifest["holdpoints"])
                with Image.open(ROOT / "assets" / manifest["mask"]) as mask:
                    self.assertEqual(mask.mode, "RGBA")
                    self.assertEqual(mask.size, (manifest["width"], manifest["height"]))
                    colors = mask.getcolors(mask.width * mask.height)
                    self.assertTrue(any(color == (255, 0, 0, 255) for _, color in colors))
                    self.assertTrue(any(color[3] == 0 for _, color in colors))

    def test_campaign_defaults_and_challenge_traits_come_from_source(self):
        catalog = extract_missions()
        self.assertEqual((catalog["mission_count"], catalog["challenge_count"]), (48, 12))
        first, second = catalog["missions"][:2]
        self.assertEqual((first["name"], first["map"], first["mode"], first["score"], first["team1"], first["team2"]), ("Mission 1", "factory", "tdm", 7, 1, 1))
        self.assertEqual((second["map"], second["mode"], second["score"]), ("frigate", "dom", 50))
        doctors = catalog["missions"][4]
        self.assertEqual(doctors["name"], "Doctors of Doom")
        self.assertEqual(len(doctors["units"]), 5)
        self.assertEqual(doctors["units"][0]["extra"]["permRegen"], 1)
        self.assertIn("enemy_presets_and_traits", doctors["unsupported_scripted_features"])
        self.assertEqual(catalog["missions"][-1]["name"], "Devs de la muerte")
        stored = json.loads((asset_path('missions.json')).read_text())
        self.assertEqual(stored, catalog)

    def test_weapon_labels_and_atlases_are_distinct_original_models(self):
        catalog = json.loads((asset_path('weapons.json')).read_text())
        _, labels = self.lib.frames(844)
        frames = {label["name"]: label["frame"] for label in labels}
        pixels = []
        for weapon in catalog["weapons"]:
            self.assertEqual(weapon["gun"]["source_frame"], frames[weapon["source_id"]])
            with Image.open(ROOT / "assets" / weapon["front_arm"]["atlas"]) as atlas:
                front=atlas.crop((0,0,128,128)).tobytes()
            with Image.open(ROOT / 'assets' / weapon['back_arm']['atlas']) as atlas:
                pixels.append(front+atlas.crop((0,0,128,128)).tobytes())
            reload = weapon["animations"]["reload"]["source_frames"]
            self.assertTrue(reload)
            self.assertEqual(len(reload), len(weapon["animations"]["reload"]["frames"]))
        self.assertEqual(len(set(pixels)), len(catalog['weapons']), "Every gun must have distinct embedded original geometry")
        self.assertGreaterEqual(len(catalog['weapons']),55)

    def test_original_ui_title_and_buttons_preserve_source_hit_geometry(self):
        from prepare_ui import button, text_info
        ui=json.loads((asset_path('ui.json')).read_text())
        title=next(s for s in ui['screens'] if s['id']=='title')
        self.assertEqual((title['source_symbol'],title['source_frame']),(232,13))
        play=next(n for n in title['nodes'] if n['name']=='bt_play')
        self.assertEqual(play['symbol'],229)
        self.assertTrue(button(229))
        self.assertAlmostEqual(play['x'],315.1)
        for screen in ui['screens']:
            with Image.open(ROOT/'assets'/screen['image']) as image:
                self.assertEqual(image.size,(screen.get('pixel_width',screen.get('width',800)),screen.get('pixel_height',screen.get('height',600))))
        box,info=text_info(2475)
        self.assertEqual(info['color'],'#ffcc00')
        self.assertEqual(info['font_size'],16)

    def test_all_class_costumes_are_distinct_source_frames(self):
        catalog=json.loads((asset_path('characters.json')).read_text())
        expected={'eng':81,'eli':21,'jug':121,'mer':141,'sni':101,'nin':61,'med':1,'gun':41}
        self.assertTrue(set(expected)<={c['id'] for c in catalog['characters']})
        pixels=[]
        for c in catalog['characters']:
            if c['id'] not in expected:continue
            manifest=json.loads((ROOT/'assets'/c['manifest']).read_text())
            self.assertEqual(manifest['source']['body_frame'],expected[c['id']])
            self.assertEqual(len(manifest['frames']),325)
            with Image.open(ROOT/'assets'/manifest['atlas']) as atlas:
                pixels.append(atlas.crop((0,0,256,256)).tobytes())
        self.assertEqual(len(set(pixels)),8)

    def test_match_music_is_unmodified_source_audio_and_source_order(self):
        music=json.loads((asset_path('music.json')).read_text())
        self.assertEqual([t['id'] for t in music['tracks']],['M_Rush','M_Rocket','M_Rage','M_Action','M_Epic','M_Speed'])
        for track in [music['menu'],*music['tracks'],*music['special']]:
            source=(ROOT/'SFH3_datas'/track['source']).read_bytes()
            self.assertEqual(hashlib.sha256(source).hexdigest(),track['sha256'])
            self.assertEqual((ROOT/'assets'/track['path']).read_bytes(),source)

    def test_class_weapon_arms_retain_source_catalog_and_distinct_costumes(self):
        path=asset_path('class_weapons.json')
        if not path.exists():self.skipTest('Class arms conversion has not completed')
        data=json.loads(path.read_text())
        self.assertGreaterEqual(len(data['classes']),8)
        pixels=[]
        source_ids={w['source_id'] for w in json.loads((asset_path('weapons.json')).read_text())['weapons']}
        for cls in data['classes']:
            if cls['id'] not in {'eng','eli','jug','mer','sni','nin','med','gun'}:continue
            self.assertEqual({w['source_id'] for w in cls['weapons']},source_ids)
            weapon=next(w for w in cls['weapons'] if w['source_id']=='XM8A1')
            with Image.open(ROOT/'assets'/weapon['front_arm']['atlas']) as atlas:
                pixels.append(atlas.crop((0,0,128,128)).tobytes())
        self.assertEqual(len(set(pixels)),8)

    def test_original_objective_and_ragdoll_source_contracts(self):
        objective=json.loads((asset_path('objectives.json')).read_text())
        self.assertEqual([o['team'] for o in objective['ctf']],[1,2])
        self.assertEqual([o['team'] for o in objective['holdpoints']],[0,1,2])
        self.assertEqual(objective['capture_rules']['hold_flag_y_min'],-65)
        for piece in objective['ctf']+objective['holdpoints']:
            self.assertEqual(len(piece['rim']['frames']),96)
        skeleton=json.loads((asset_path('ragdolls.json')).read_text())
        self.assertEqual((len(skeleton['parts']),len(skeleton['joints'])),(14,13))
        body=next(p for p in skeleton['parts'] if p['id']=='body')
        self.assertEqual((body['position'],body['width'],body['height']),([0,0],24,36))
        self.assertEqual(skeleton['spawn_anchor_offset'],[0,-40])

    def test_original_map_emitters_keep_frame_selection_and_source_rates(self):
        data=json.loads((asset_path('map_particles.json')).read_text())
        factory=next(m for m in data['maps'] if m['id']=='factory')['emitters'][0]
        self.assertEqual(factory['effect'],'snowFall')
        self.assertEqual(factory['frame_range'],[1,3])
        self.assertEqual(factory['probability'],0.3)
        self.assertEqual(factory['x_range'],[345,2750])
        runtime=json.loads((asset_path('map_runtime.json')).read_text())
        self.assertEqual(len(runtime['maps']),13)
        self.assertFalse(any(m['water'] or m['killboxes'] for m in runtime['maps']))

    def test_source_wesley_starter_appearance_is_not_default_engineer(self):
        path=asset_path('character_eng_color3.json')
        data=json.loads(path.read_text())
        self.assertEqual(tuple(data['source'][k] for k in ('body_frame','head_frame','face','skin','hair')),(83,83,3,2,13))
        with Image.open(ROOT/'assets'/data['head']['texture']) as head:
            source=head.tobytes()
        with Image.open(asset_path('head_frame_83.png')) as head:
            self.assertNotEqual(source,head.tobytes())

    def test_source_hud_dynamic_bars_and_map_previews_are_separate(self):
        ui=json.loads((asset_path('ui.json')).read_text())
        self.assertEqual({p['id'] for p in ui['map_previews']},{m['id'] for m in self.catalog['maps']})
        bars={b['id']:b for b in ui['bars']}
        self.assertTrue({'hp','ar','ammo','streak','scorebar1_0','scorebar1_1','scorebar1_2','scorebar2_0','scorebar2_1','scorebar2_2'}<=set(bars))
        self.assertEqual(bars['ammo']['fill_direction'],'right_to_left')
        self.assertEqual(bars['hp']['fill_direction'],'left_to_right')
        self.assertEqual(len(ui['hero_heads']),5)
        self.assertAlmostEqual(ui['hero_heads'][0]['width'],39.9)
        for piece in ui['map_previews']+ui['bars']:
            with Image.open(ROOT/'assets'/piece['image']) as im:
                self.assertEqual(im.size,(piece['width'],piece['height']))


class CompositingTests(unittest.TestCase):
    def render(self, children):
        class Shapes(p.Scene):
            def leaf(self, sid, color):
                return p.element("rect", width={9001: 20, 9002: 5, 9003: 10}[sid], height=10, fill={9001: "#ff0000", 9002: "#0000ff", 9003: "#ffffff"}[sid])
        fake = type("Library", (), {"definitions": {9000: (39, b""), 9001: (2, b""), 9002: (2, b""), 9003: (2, b"")}})()
        with patch.object(p, "LIB", fake), patch.object(p, "frames", return_value=([children], [])), patch.object(p, "bounds", return_value=(0, 20, 0, 10)):
            svg = p.svg_canvas(20, 10, Shapes(svg_filters=True).render(9000))
        with tempfile.TemporaryDirectory(dir=ROOT / "tools/tests") as temporary:
            assert Path(temporary).resolve().is_relative_to((ROOT / "tools/tests").resolve())
            path = Path(temporary) / "test.png"
            p.raster(svg, path, resvg=True)
            self.assertEqual(path.with_suffix('.svg').read_bytes(), svg)
            with Image.open(path) as image:
                return image.convert("RGBA").copy()

    def test_clip_depth_only_affects_covered_siblings(self):
        image = self.render([
            {"depth": 1, "symbol": 9003, "clip_depth": 2, "matrix": [1, 0, 0, 1, 0, 0]},
            {"depth": 2, "symbol": 9001, "matrix": [1, 0, 0, 1, 0, 0]},
            {"depth": 3, "symbol": 9002, "matrix": [1, 0, 0, 1, 15, 0]},
        ])
        self.assertEqual(image.getpixel((3, 5)), (255, 0, 0, 255))
        self.assertEqual(image.getpixel((12, 5))[3], 0)
        self.assertEqual(image.getpixel((17, 5)), (0, 0, 255, 255))

    def test_erase_preserves_fractional_alpha_and_later_siblings(self):
        image = self.render([
            {"depth": 1, "symbol": 9001, "matrix": [1, 0, 0, 1, 0, 0]},
            {"depth": 2, "symbol": 9003, "blend_mode": 13, "color_transform": {"mult": [1, 1, 1, 0.5], "add": [0, 0, 0, 0]}, "matrix": [1, 0, 0, 1, 0, 0]},
            {"depth": 3, "symbol": 9002, "matrix": [1, 0, 0, 1, 15, 0]},
        ])
        self.assertIn(image.getpixel((3, 5))[3], (127, 128))
        self.assertEqual(image.getpixel((12, 5)), (255, 0, 0, 255))
        self.assertEqual(image.getpixel((17, 5)), (0, 0, 255, 255))


if __name__ == "__main__":
    unittest.main()
