"""Live Arena scenery (prepare_map_decor.py) on a machine without Cairo.

python tools/resvg_exports/export_map_decor.py . [--map MAP]
"""
import sys, types
from pathlib import Path
root = Path(sys.argv.pop(1))
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_map_decor
from asset_layout import write_index

prepare_map_decor.main()
write_index()
