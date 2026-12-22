"""Provenance traversal must never turn ordinary numeric fields into usage claims."""
from pathlib import Path
import sys
import struct
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_source_coverage import button_symbols, closure, lexical_sites, script_kind, symbol_declarations


class SourceCoverageTests(unittest.TestCase):
    def test_button_graph_includes_down_and_hover_shapes(self):
        records = b"".join(bytes([state]) + struct.pack("<HH", sid, 1) + b"\0\0"
                           for state, sid in [(1, 101), (2, 102), (4, 103)])
        data = struct.pack("<HBH", 10, 0, 0) + records + b"\0"
        self.assertEqual(button_symbols(34, data), {101, 102, 103})

    def test_recursive_timeline_closure_handles_shared_nodes_and_cycles(self):
        edges = {2913: {2742, 2102}, 2742: {99}, 2102: {99, 2098}, 99: {2913}}
        self.assertEqual(closure({2913}, edges), {2913, 2742, 2102, 99, 2098})
        self.assertEqual(closure({9000}, edges), {9000})
        self.assertEqual(closure(set(), edges), set())

    def test_catalog_symbols_do_not_include_frames_dimensions_or_boolean(self):
        catalog = {"source_symbol": 2913, "source_frame": 1, "width": 800,
                   "nested": [{"symbol": 2098, "head_symbol": 3},
                              {"symbol": True}, {"source_symbol": "2742"}]}
        self.assertEqual(symbol_declarations(catalog), {2913, 2098, 3})

    def test_script_reference_evidence_is_line_numbered_and_token_exact(self):
        sites = lexical_sites("# UnitMC\nclass Unit:\n    UnitInfo()", {"Unit", "UnitInfo"})
        self.assertEqual([s["line"] for s in sites], [2, 3])
        self.assertEqual(sites[0]["names"], ["Unit"])

    def test_dependencies_and_audio_wrappers_are_separate_from_game_logic(self):
        self.assertEqual(script_kind("scripts/Box2D/Dynamics/Body.as", ""), "box2d_dependency")
        self.assertEqual(script_kind("scripts/S_Ammo.as", "public class S_Ammo extends Sound {}"),
                         "embedded_audio_wrapper")
        self.assertEqual(script_kind("scripts/MBFZ3_Mar23MERGED__fla/Actor.as", ""),
                         "generated_timeline_script")
        self.assertEqual(script_kind("scripts/Menu.as", "function tick(){} function init(){}"),
                         "game_or_display_logic")


if __name__ == "__main__":
    unittest.main()
