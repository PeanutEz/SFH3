"""Derive Radar.as terrain, source mask/backing and BH radar0 bitmap glyphs.

No ActionScript is executed and SFH3_datas is never modified. Run after maps.
"""
from asset_layout import asset_path, asset_ref
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

import prepare_assets as p
from prepare_maps import MapScene, source_settings


def raster(svg, filename):
    # Keep intermediate SVGs out of the asset catalog.
    with tempfile.TemporaryDirectory(prefix="sfh_radar_", dir=p.ROOT / "target") as temp:
        source = Path(temp) / "radar.svg"
        source.write_bytes(svg)
        subprocess.run([str(p.ROOT / "target/debug/sfh_tools.exe"), "rasterize",
                        str(source), str(asset_path(filename))], check=True, capture_output=True)


def main():
    p.OUT.mkdir(parents=True, exist_ok=True)
    # The source backing/mask extends above and below the 160x120 dot bitmap.
    origin = [0, -1]
    size = [160, 125]
    raster(p.svg_canvas(*size, p.Scene().render(3565), offset=(0, 1)), "radar_backing.png")
    mask = p.Scene().render(3566, color={"mult": [0, 0, 0, 0], "add": [255, 255, 255, 255]})
    raster(p.svg_canvas(*size, mask, offset=(0, 1)), "radar_clip.png")
    glyphs = []
    bh_frame = p.named_frame(4189, "radar")
    placement = next(c for c in p.frames(4189)[0][bh_frame - 1] if c.get("name") == "MC")
    box = p.bounds(4189, bh_frame)
    width, height = int(box[1] - box[0]), int(box[3] - box[2])
    for label in p.frames(placement["symbol"])[1]:
        if label["name"] not in ("player", "ally", "allyskull", "flag0", "flag1", "flag2"):
            continue
        group = p.element("g", transform="matrix(" + " ".join(map(str, placement["matrix"])) + ")")
        group.append(p.Scene(svg_filters=True).render(placement["symbol"], label["frame"]))
        filename = f"radar_glyph_{label['name']}.png"
        raster(p.svg_canvas(width, height, group), filename)
        glyphs.append({"id": label["name"], "texture": asset_ref(filename),
                       "width": width, "height": height, "source_frame": label["frame"]})
    maps = []
    order, _ = source_settings()
    for map_id in order:
        arena = p.frames(3454)[0][p.named_frame(3454, map_id) - 1]
        wall = next(c for c in arena if c.get("name") == "wallMC")
        wall_symbol = wall["symbol"]
        box = p.bounds(wall_symbol)
        # BitmapData dimensions are computed before gotoAndStop(50); draw uses
        # local coordinates (never translate by negative bounds or Arena matrix).
        width, height = int((box[1] - box[0]) * .1), int((box[3] - box[2]) * .1)
        frame = min(50, len(p.frames(wall_symbol)[0]))
        scene = MapScene(svg_filters=True, skip_names=("box",))
        group = p.element("g", transform="scale(0.1)")
        group.append(scene.render(wall_symbol, frame))
        filename = f"radar_{map_id}.png"
        raster(p.svg_canvas(width, height, group), filename)
        with p.Image.open(asset_path(filename)) as image:
            image = image.convert("RGBA")
            alpha = image.getchannel("A").point(lambda a: round(a * .69921875))
            image = p.Image.new("RGBA", image.size, "white")
            image.putalpha(alpha)
            image.save(asset_path(filename))
        maps.append({"id": map_id, "visual": asset_ref(f'{map_id}_visual.png'),
                     "texture": asset_ref(filename), "width": width, "height": height,
                     "wall_symbol": wall_symbol, "requested_frame": 50, "resolved_frame": frame,
                     "wall_bounds": list(box), "draw_origin": [0, 0]})
        print("Radar", map_id, width, height, flush=True)
    p.dump(asset_path('radar.json'), {"schema_version": 1, "source": "scripts/Radar.as; BH radar0",
           "source_hashes": {name: hashlib.sha256((p.SOURCE / name).read_bytes()).hexdigest()
                             for name in ("scripts/Radar.as", "scripts/BH.as", "scripts/_assets/assets.swf")},
           "screen_origin": [640, 0], "dot_size": [160, 120], "world_scale": .1,
           "terrain_offset": [1.75, -.05], "canvas_origin": origin, "canvas_size": size,
           "backing": asset_ref('radar_backing.png'), "clip": asset_ref('radar_clip.png'),
           "glyphs": glyphs, "maps": maps,
           "fidelity_notes": ["Source wall gotoAndStop(50) clamps to last frame; raster registration remains wall-local, including negative-bound clipping.",
                              "Terrain uses original radarcont white transform and alpha; source mask and backing extend beyond the 160x120 dot bitmap.",
                              "Original BH bitmap canvas and MC placement retained. Flash glow-filter pixel parity remains unverified."]})


if __name__ == "__main__":
    main()
