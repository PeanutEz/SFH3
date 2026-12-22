"""Original random if scopes must survive emitter conversion."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import prepare_map_particles as particles


class MapParticleGates(unittest.TestCase):
    def test_caves_shines_share_one_if_while_junkyard_sparks_have_separate_ifs(self):
        text = (particles.p.SOURCE / 'scripts/Stats_MapParticles.as').read_text()
        tick = text.split('public function EnterFrame()', 1)[1]
        caves = tick.split('case "cavesb":', 1)[1].split('break;', 1)[0]
        effects = [e for e in particles.extract(caves, 'tick') if e['kind'] == 'effect']
        self.assertEqual(len(effects), 4)
        self.assertEqual(len({e['probability_group'] for e in effects}), 1)
        junkyard = tick.split('case "junkyard":', 1)[1].split('break;', 1)[0]
        sparks = particles.extract(junkyard, 'tick')
        self.assertEqual(len(sparks), 3)
        self.assertEqual(len({e['probability_group'] for e in sparks}), 3)
        self.assertTrue(all('i < UT.irand(3,10)' in e['source_conditions'] for e in sparks))


if __name__ == '__main__':
    unittest.main()
