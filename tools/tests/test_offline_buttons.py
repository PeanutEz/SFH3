"""Source-authored button text survives; removed promotions have no hover hits."""
import json,math,sys,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tools'))
import prepare_ui as ui
from asset_layout import asset_path

class OfflineButtons(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data=json.loads(asset_path('ui.json').read_text(encoding='utf8'))
        cls.records={r['id']:r for name in ['ui.json','ui_panels.json'] for r in json.loads(asset_path(name).read_text(encoding='utf8'))['screens']}

    def test_back_and_dismiss_have_actual_glyph_pixels_in_the_source_text_region(self):
        for ident,symbol,origin in [('hero_dismiss',2446,[682.3,468.25]),('options_back',2584,[0,0])]:
            with self.subTest(button=ident):
                record=self.records[ident]
                child=next(c for c in ui.button(symbol) if ui.p.LIB.definitions[c['symbol']][0]==37)
                bounds=ui.p.transformed_bounds(ui.ui_bounds(child['symbol']),child['matrix'])
                with ui.p.Image.open(ROOT/'assets'/record['image']) as image:
                    density=image.width/record['width']
                left=(bounds[0]+origin[0]+record['pivot'][0])*density
                top=(bounds[2]+origin[1]+record['pivot'][1])*density
                right=(bounds[1]+origin[0]+record['pivot'][0])*density
                bottom=(bounds[3]+origin[1]+record['pivot'][1])*density
                with ui.p.Image.open(ROOT/'assets'/record['image']) as image:
                    crop=image.convert('RGBA').crop((math.floor((left+right)/2),math.floor(top),math.ceil(right),math.ceil(bottom)))
                    self.assertGreater(sum(a>20 for *_,a in crop.getdata()),20,'the old button had only its icon, with an empty text region')

    def test_publisher_social_and_knight_ads_have_no_visible_nodes_or_hover_targets(self):
        screens=[r for r in self.data['screens'] if r.get('source_symbol')==2913]
        self.assertGreater(len(screens),10)
        for screen in screens:
            for node in screen.get('nodes',[]):
                if node['name'].split('.')[0] in ui.PROMOTIONAL_NAMES:
                    self.assertTrue(node.get('hidden'),(screen['id'],node['name']))
        for button in self.data['hover_buttons']:
            self.assertNotIn(button['name'].split('.')[0],ui.PROMOTIONAL_NAMES)

if __name__=='__main__':unittest.main()
