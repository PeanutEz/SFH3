"""Contracts for the box_mission (symbol2675) reward and mode art."""
import json
import re
import sys
import unittest
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tools'))
sys.path.insert(0,str(ROOT/'.tools'/'python'))
from asset_layout import asset_path
from PIL import Image

CLASSES=('eng','med','gun','sni','jug','mer','eli','nin')
MODES=('dm','tdm','elim','telim','ctf','dom','one','zom','gg','tgg')


def pool():
    text=(ROOT/'SFH3_datas/scripts/Stats_Missions.as').read_text(encoding='utf8')
    return [n for line in text.splitlines() if line.strip().startswith('rewards.push(') for n in re.findall(r'"([^"]+)"',line)]


class MissionCard(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.screens={s['id']:s for s in json.loads(asset_path('ui.json').read_text(encoding='utf8'))['screens']}

    def image(self,ident):
        piece=self.screens[ident]
        image=Image.open(ROOT/'assets'/piece['image']).convert('RGBA')
        self.assertEqual(image.size,(piece['pixel_width'],piece['pixel_height']),ident)
        return piece,image

    def test_every_menu_item_label_and_mode_icon_is_exported(self):
        for label in ('none','random','random2','gold','features','blueprint'):
            piece,_=self.image(f'mission_item_{label}')
            self.assertEqual((piece['source_symbol'],piece['source_label']),(2345,label))
        for mode in MODES:
            piece,image=self.image(f'mission_mode_{mode}')
            self.assertEqual(piece['source_scale'],2.0)
            # DropShadowFilter: black, offset down-right, no backing box.
            self.assertEqual(image.getpixel((0,0))[3],0)
            self.assertEqual(piece['source_filters'][0]['type'],0)

    def test_class_rewards_keep_source_glow_and_caption_colours(self):
        for cls in CLASSES:
            new,new_image=self.image(f'mission_item_class2_{cls}')
            unique,unique_image=self.image(f'mission_item_class3_{cls}')
            self.assertEqual(new['source_filters'][0]['color_rgba'],[0,0,0,255])
            self.assertEqual(unique['source_filters'][0]['color_rgba'],[255,153,0,255])
            orange=lambda im:sum(1 for r,g,b,a in im.getdata() if a>200 and r>200 and 100<g<190 and b<80)
            self.assertGreater(orange(unique_image),200,cls)
            self.assertEqual(orange(new_image),0,cls)
            self.assertEqual(new_image.getpixel((0,0))[3],0)

    def test_blueprint_rewards_cover_the_source_pool_and_are_inverted(self):
        weapons=list(dict.fromkeys(pool()))
        self.assertEqual(len(weapons),44)
        for weapon in weapons:
            ident='mission_item_blueprint_'+re.sub('[^a-z0-9]','',weapon.lower())
            piece,image=self.image(ident)
            self.assertEqual(piece['weapon'],weapon)
            self.assertTrue(piece['source_title'].startswith('BLUEPRINT '))
            # Depth19 INVERT turns the yellow card into a blue blueprint.
            d=piece['density'];x,y=piece['pivot']
            r,g,b,a=image.getpixel((round((x-74)*d),round((y-29)*d)))
            self.assertEqual(a,255,ident)
            self.assertGreater(b,r+40,ident)


class MissionCardConverter(unittest.TestCase):
    def setUp(self):
        try:
            import prepare_ui
        except OSError as error:
            self.skipTest(f'native Cairo unavailable: {error.__class__.__name__}')
        self.ui=prepare_ui

    def test_pool_and_filter_follow_source(self):
        self.assertEqual(self.ui.mission_blueprint_weapons(),pool())
        dot=Image.new('RGBA',(9,9));dot.putpixel((4,4),(255,255,255,255))
        glow=self.ui.flash_filter_layer(dot,{'type':2,'blur_x':1,'blur_y':1,'strength':1,'color_rgba':[255,153,0,255]},3)
        self.assertEqual(glow.getpixel((4,4))[:3],(255,153,0))
        self.assertGreater(glow.getpixel((5,4))[3],0)

    def test_class_icon_glow_is_applied_once_by_the_manual_compositor(self):
        frame=self.ui.p.named_frame(2345,'class3')
        icon=next(c for c in self.ui.p.frames(2345)[0][frame-1] if c.get('name')=='classicon')
        self.assertTrue(icon['filters'])
        scene=self.ui.MissionItemScene(self.ui.p.named_frame(2034,'eng'),{icon['depth']})
        content=scene.render(2345,frame)
        self.assertFalse(any(node.tag.endswith('feGaussianBlur') for node in content.iter()))


if __name__=='__main__':
    unittest.main()
