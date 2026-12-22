"""Regression contracts for the original tutorial and modal source states."""
import json
import sys
import unittest
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tools'))
from asset_layout import asset_path
import prepare_ui as ui
from PIL import Image, ImageChops


class ReferenceUI(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.screens={s['id']:s for s in json.loads((asset_path('ui.json')).read_text())['screens']}

    def test_postgame_has_source_active_empty_rows_and_conditional_back_art(self):
        for frame in (1,2):
            piece=self.screens[f'postgame_squad_{frame}']
            self.assertEqual((piece['source_symbol'],piece['source_frame']),(2083,frame))
            image=Image.open(ROOT/'assets'/piece['image']).convert('RGBA')
            self.assertTrue(image.getbbox())
        children=ui.UIScene('postgame').children(2106,1)
        self.assertTrue(next(c for c in children if c.get('name')=='bt_back')['_skip'])
        button=self.screens['postgame_back']
        self.assertEqual(button['source_symbol'],2087)
        self.assertAlmostEqual(button['matrix'][4],341.1)
        # The button vector extends 0.038px left of its registration point.
        self.assertLessEqual(-button['pivot'][0],341.1)
        self.assertLess(341.1+button['pivot'][0],0.1)
        self.assertTrue(Image.open(ROOT/'assets'/button['image']).getbbox())

    def test_rich_text_preserves_source_baselines_advances_and_styles(self):
        runs=ui.static_text_runs(2555)
        self.assertEqual(''.join(r['text'] for r in runs),'To add or change your team, visit HEROES')
        self.assertEqual([r['font'] for r in runs],[20,2053])
        self.assertEqual([r['color'] for r in runs],['#999999','#ffffff'])
        self.assertEqual((runs[0]['x'],runs[0]['y']),(57,17))
        self.assertAlmostEqual(runs[1]['x'],57+sum(runs[0]['advances']))
        self.assertEqual(ui.static_text_runs(2403)[0]['matrix'][4],-48.95)
        # All static strings must match their independent SWF glyph counts.
        for sid,(code,_) in ui.p.LIB.definitions.items():
            if code in (11,33):
                for run in ui.static_text_runs(sid):
                    self.assertEqual(len(run['text']),len(run['advances']))

    def test_tutorials_are_overlays_with_source_welcome_and_hand(self):
        for index in range(1,7):
            screen=self.screens[f'menu_tutorial_{index}']
            self.assertEqual((screen['source_symbol'],screen['source_frame']),(2561,index))
            image=Image.open(ROOT/'assets'/screen['image']).convert('RGBA')
            self.assertEqual(image.size,(1600,1200))
            self.assertEqual((screen['width'],screen['height']),(800,600))
            self.assertLess(image.getpixel((800,600))[3],255)
        screen=self.screens['hud_tutmove']
        image=Image.open(ROOT/'assets'/screen['image']).convert('RGBA')
        self.assertIsNone(image.crop((0,1000,1600,1200)).getbbox())
        self.assertIsNotNone(image.crop((0,340,390,660)).getbbox())

    def test_modal_uses_source_silhouettes_and_exact_confirm_hitbox(self):
        screen=self.screens['recruit_modal']
        self.assertEqual((screen['source_symbol'],screen['source_frame']),(2408,148))
        button=next(n for n in screen['nodes'] if n['name']=='bt_hire')
        self.assertAlmostEqual(button['x'],285.56184,places=3)
        self.assertAlmostEqual(button['y'],448.35)
        self.assertAlmostEqual(button['width'],108.23688,places=3)
        image=Image.open(ROOT/'assets'/screen['image']).convert('RGBA')
        # Original three-hero silhouette group differs from its gray panel.
        self.assertNotEqual(image.getpixel((780,600)),image.getpixel((200,600)))
        icon=next(n for n in self.screens['new_class_modal']['nodes'] if n['name']=='item2.classicon')
        self.assertAlmostEqual(icon['matrix'][4],390.74015,places=4)
        self.assertAlmostEqual(icon['matrix'][5],238.73194,places=4)

    def test_pause_retains_unnamed_source_title(self):
        box,info=ui.text_info(3683)
        self.assertEqual(info['text'],'PAUSE')
        scene=ui.UIScene('pause')
        title=next(c for c in scene.children(3715,8) if c.get('symbol')==3683)
        self.assertFalse(title.get('name'))
        b=ui.p.transformed_bounds(box,title['matrix'])
        screen=self.screens['pause'];density=screen['density']
        with Image.open(ROOT/'assets'/screen['image']) as image:
            pixels=image.convert('RGBA').crop(tuple(round(v*density) for v in (b[0],b[2],b[1],b[3])))
            self.assertGreater(sum(1 for r,g,b,a in pixels.get_flattened_data()
                                   if r>200 and 140<g<230 and b<70 and a>200),100)

    def test_heroes_plate_leaves_sliding_panels_to_runtime(self):
        for name in ('heroes','early_heroes'):
            scene=ui.UIScene(name)
            children=scene.children(2913,ui.p.named_frame(2913,'heroes'))
            panels={c['name']:c for c in children if c.get('name') in ('box_left','box_right')}
            self.assertTrue(panels['box_left']['_skip'])
            self.assertTrue(panels['box_right']['_skip'])

    def test_postgame_pose_hides_weapons_and_preserves_body_rig(self):
        pose=json.loads((asset_path('menu_actors.json')).read_text())['poses']['idle_post']
        self.assertEqual([f['source_frame'] for f in pose['frames']],list(range(4,62)))
        self.assertTrue(pose['unarmed'])
        for frame in pose['frames']:
            names={n['name'] for n in frame['nodes']}
            self.assertFalse({'gun','gun2'}&names)
            self.assertTrue({'head','body','frontHand','backHand'}<=names)

    def test_early_progression_hides_later_navigation_and_source_ads(self):
        for base in ('missions','heroes','deploy','deploy_picker'):
            nodes={n['name']:n for n in self.screens['early_'+base]['nodes']}
            for name in ('bt_inventory','bt_store','bt_workshop','bt_medals','bt_tips','bt_credits'):
                self.assertTrue(nodes[name]['hidden'])
            self.assertFalse(nodes['bt_missions']['hidden'])
            self.assertFalse(nodes['bt_heroes']['hidden'])
        mission={n['name']:n for n in self.screens['early_missions']['nodes']}
        for name in ('bt_daily','bt_custom','mc_daily'):
            self.assertTrue(mission[name]['hidden'])

    def test_original_button_states_cover_title_navigation_and_keep_native_bounds(self):
        catalog=json.loads(asset_path('ui.json').read_text())
        buttons=catalog['hover_buttons']
        for screen,name in [('title','bt_play'),('missions','bt_heroes'),('store','bt_inventory')]:
            matching=[b for b in buttons if b['screen']==screen and b['name']==name]
            self.assertEqual(len(matching),1,(screen,name))
            button=matching[0]
            node=next(n for n in self.screens[screen]['nodes'] if n['name']==name)
            self.assertEqual(button['hit_rect'],[node[k] for k in ('x','y','width','height')])
            self.assertEqual(button['source_symbol'],node['symbol'])
            states=[]
            for state in ('over','down'):
                with Image.open(ROOT/'assets'/button[state]) as image:
                    self.assertEqual(image.size,tuple(round(v*2) for v in button['rect'][2:]))
                    states.append(image.convert('RGBA'))
            self.assertIsNotNone(ImageChops.difference(states[0],states[1]).convert('RGB').getbbox())
        self.assertFalse(any(b['screen']=='early_missions' and b['name']=='bt_inventory' for b in buttons))

    def test_options_retains_mission_backdrop_and_hides_navigation(self):
        scene=ui.UIScene('options')
        children=scene.children(2913,ui.p.named_frame(2913,'options'))
        by_name={c.get('name'):c for c in children}
        self.assertEqual(by_name['bg']['matrix'][4],1295.55)
        for name in ('bt_missions','bt_heroes','bt_inventory','bt_store','bt_workshop','bt_medals','bt_tips','bt_credits'):
            self.assertTrue(by_name[name]['_skip'])
        self.assertFalse(by_name['bt_options']['_skip'])
        self.assertFalse(by_name['txt_day']['_skip'])
        self.assertFalse(by_name['txt_funds']['_skip'])
        self.assertEqual((by_name['_logo1']['_frame'],by_name['_logo2']['_frame']),(2,1))

    def test_large_class_badges_are_source_vectors_at_presentation_resolution(self):
        for cls in ('eng','med','gun','sni','jug','mer','eli','nin'):
            piece=self.screens['class_large_'+cls]
            self.assertEqual((piece['source_symbol'],piece['source_frame']),(2034,ui.p.named_frame(2034,cls)))
            self.assertEqual((piece['width'],piece['height'],piece['density']),(128,128,3))
            image=Image.open(ROOT/'assets'/piece['image']).convert('RGBA')
            self.assertEqual(image.size,(384,384))
            bounds=image.getbbox()
            self.assertTrue(bounds)
            # Source class frames share registration bounds; individual silhouettes
            # retain their original transparent padding instead of being stretched.
            self.assertGreater(max(bounds[2]-bounds[0],bounds[3]-bounds[1]),250)

    def test_hud_icon_rasters_keep_source_negative_spaces_when_enlarged(self):
        icons={i['id']:i for i in json.loads((asset_path('ui.json')).read_text())['icons']}
        dom=icons['dom']
        self.assertEqual(dom['density'],4)
        self.assertEqual(dom['source_frame'],ui.p.named_frame(2034,'dom'))
        image=Image.open(ROOT/'assets'/dom['image']).convert('RGBA')
        self.assertEqual(image.size,(dom['width'],dom['height']))
        self.assertGreaterEqual(min(image.size),44)
        # At the old 12x12 raster every pixel had alpha, losing all five gaps.
        self.assertGreater(sum(alpha==0 for alpha in image.getchannel('A').get_flattened_data()),300)

    def test_objective_flags_export_original_dom_and_ctf_frames(self):
        for frame in (1,2,3,5,6,10,11):
            piece=self.screens[f'hud_flag_{frame}']
            self.assertEqual((piece['source_symbol'],piece['source_frame']),(3609,frame))
            image=Image.open(ROOT/'assets'/piece['image']).convert('RGBA')
            self.assertEqual(image.size,(piece['width']*3,piece['height']*3))
            self.assertTrue(image.getbbox())
            letter=next(n for n in piece['nodes'] if n['name']=='txt_letter')
            self.assertEqual((letter['font'],letter['font_size']),(3602,10))
            self.assertAlmostEqual(letter['y'],13 if frame==1 else 12.85)


if __name__=='__main__':unittest.main()
