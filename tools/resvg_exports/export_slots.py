"""Slot machine plates, icons and reel frames (prepare_slots.main) through resvg.

Reels now carry the source BlurFilter on the spinning strip (SlotScene.blur_wrapper).
"""
import sys, types
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_slots
prepare_slots.main()
