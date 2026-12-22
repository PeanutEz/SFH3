"""Verify every runtime gun's combat constants against original AS literals."""
import json
from pathlib import Path
import re
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
from prepare_catalog_weapons import catalog


class CombatSourceCatalogTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        text = (ROOT / 'crates/sfh_core/src/catalog.rs').read_text(encoding='utf8')
        cls.records = {}
        for block in re.split(r'\n    SourceGun \{', text)[1:]:
            name = json.loads(re.search(r'\bname: ("[^"\n]+"),', block)[1])
            cls.records[name] = block
        cls.original = catalog()

    def test_every_runtime_gun_has_original_muzzle_offsets(self):
        self.assertEqual(set(self.records), {args[1] for args in self.original})
        for args in self.original:
            with self.subTest(gun=args[1]):
                block = self.records[args[1]]
                for field, source in [('muzzle_x', args[11]), ('muzzle_y', args[12])]:
                    value = float(re.search(rf'\b{field}: ([-\d.]+),', block)[1])
                    self.assertEqual(value, source)

    def test_basic_tracers_keep_source_dash_flag_and_all_layer_styles(self):
        checked = 0
        for args in self.original:
            if args[14].get('source_identifier') != 'Bullet_Line_Basic':
                continue
            checked += 1
            with self.subTest(gun=args[1]):
                block = self.records[args[1]]
                flag = re.search(r'\n        line_flag: (true|false),', block)[1] == 'true'
                self.assertEqual(flag, args[15][0])
                params = re.search(r'\n        params: &\[([^]]*)\]', block, re.S)[1]
                values = [float(value.strip()) for value in params.split(',') if value.strip()]
                self.assertEqual(values, args[15][1:])
        self.assertGreater(checked, 30)

    def test_all_damage_timing_projectiles_and_numeric_status_overrides(self):
        for args in self.original:
            with self.subTest(gun=args[1]):
                block = self.records[args[1]]
                for field, index in [('family',0),('damage',5),('capacity',6),
                                     ('aim',8),('fire_type',9),('rps',10)]:
                    self.assertEqual(float(re.search(rf'\b{field}: ([-\d.]+),',block)[1]),args[index])
                # Stats_Guns.prepareForGame converts range units to pixels.
                self.assertEqual(float(re.search(r'\n        range: ([-\d.]+),',block)[1]),args[7]*10)
                self.assertEqual(json.loads(re.search(r'\n        projectile: ("[^"]*"),',block)[1]),
                                 args[14]['source_identifier'].removeprefix('Bullet_'))
                params=args[15]
                prefix=[]
                for value in params:
                    if isinstance(value,(str,bool)):prefix.append(value)
                    else:break
                numbers=params[len(prefix):]
                values=[float(v.strip()) for v in re.search(r'\n        params: &\[([^]]*)\]',block,re.S)[1].split(',') if v.strip()]
                self.assertEqual(values,numbers)
                for field,index in [('extra',16),('perfect',18)]:
                    actual=dict((key,float(value)) for key,value in re.findall(r'\("([^"]+)", ([-\d.]+)\)',
                                re.search(rf'\n        {field}: &\[([^]]*)\]',block,re.S)[1]))
                    expected={k:float(v) for k,v in args[index].items() if isinstance(v,(bool,int,float))}
                    self.assertEqual(actual,expected)


if __name__ == '__main__':
    unittest.main()
