"""Re-render the Deploy plates: hangar bg spot for the picker, no baked CAPTAIN."""
import sys, types
from pathlib import Path
root = Path(sys.argv[1])
sys.path.insert(0, str(root / "tools"))
sys.modules["cairosvg"] = types.ModuleType("cairosvg")
import prepare_assets as p
_raster = p.raster
p.raster = lambda svg, path, resvg=False: _raster(svg, path, True)
import prepare_ui as u

frame = p.named_frame(2913, "deploy")
for name in ("deploy", "deploy_picker", "early_deploy", "early_deploy_picker"):
    scene = u.UIScene(name)
    u.plate_raster(scene.render(2913, frame), f"ui_{name}.png")
    print(name)
