"""Run prepare_pickups (already resvg-based) without importing CairoSVG."""
import sys, types
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_pickups
prepare_pickups.main()
