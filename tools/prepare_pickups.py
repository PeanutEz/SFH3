"""Derive original floating pickup glyphs from BH's pickups0 display list."""
from asset_layout import asset_path, asset_ref
import prepare_assets as p


def node_art():
    """NodePickup (symbol 3066): pad, light beams and glow per colour frame
    (rim excluded), plus the white rim ring 3033 that the runtime tints and
    spins (sprite 3034: one turn over 96 frames, squashed by the placement)."""
    nodes = {}
    for label in ("green", "yellow", "white"):
        frame = p.named_frame(3066, label)
        box = p.bounds(3066, frame)
        width, height = int(-(-(box[1] - box[0]) // 1)), int(-(-(box[3] - box[2]) // 1))
        content = p.Scene(svg_filters=True, skip_names={"rim"}).render(3066, frame)
        texture = f"pickup_node_{label}.png"
        p.raster(p.svg_canvas(width, height, content, offset=(-box[0], -box[2])), asset_path(texture), resvg=True)
        nodes[label] = {"texture": asset_ref(texture), "width": width, "height": height, "pivot": [-box[0], -box[2]], "source_symbol": 3066, "source_frame": frame}
    rim = next(c for c in p.frames(3066)[0][p.named_frame(3066, "yellow") - 1] if c.get("name") == "rim")
    ring = next(c for c in p.frames(3034)[0][0])
    box = p.bounds(3033)
    width, height = int(-(-(box[1] - box[0]) // 1)), int(-(-(box[3] - box[2]) // 1))
    white = {"mult": [0, 0, 0, 1], "add": [255, 255, 255, 0]}
    content = p.Scene(svg_filters=True).render(3033, color=white)
    p.raster(p.svg_canvas(width, height, content, offset=(-box[0], -box[2])), asset_path("pickup_rim.png"), resvg=True)
    colors = {label: next(c for c in p.frames(3066)[0][p.named_frame(3066, label) - 1] if c.get("name") == "rim")["color_transform"]["add"][:3] for label in ("green", "yellow", "white")}
    return {"nodes": nodes, "rim": {"texture": asset_ref("pickup_rim.png"), "width": width, "height": height, "pivot": [-box[0], -box[2]], "placement": rim["matrix"], "ring_offset": ring["matrix"][4:6], "frames": len(p.frames(3034)[0]), "colors": colors, "source_symbol": 3034}}


def main():
    bh_frame = p.named_frame(4189, "pickups")
    children = p.frames(4189)[0][bh_frame - 1]
    placement = next(child for child in children if child.get("name") == "MC")
    assert placement["symbol"] == 3055
    box = p.bounds(4189, bh_frame)
    width, height = int(box[1] - box[0]), int(box[3] - box[2])
    # Flash width is 71.9998 from quantized placement; BitmapData uses uint,
    # matching its 71px allocation rather than rounding up to a guessed size.
    records = []
    for kind in ("health", "healthbig", "armor", "armorbig", "ammo", "ammobig"):
        frame = p.named_frame(3055, kind)
        content = p.Scene(svg_filters=True).render(3055, frame)
        wrapper = p.element("g", transform="matrix(" + " ".join(map(str, placement["matrix"])) + ")")
        wrapper.append(content)
        texture = f"pickup_{kind}.png"
        p.raster(p.svg_canvas(width, height, wrapper), asset_path(texture), resvg=True)
        records.append({"id": kind, "texture": asset_ref(f'{texture}'), "width": width, "height": height, "pivot": [width / 2, height / 2], "hover_offset_y": -30, "bob_amplitude": 4, "source_symbol": 3055, "source_frame": frame, "source_label": kind, "bh_source_symbol": 4189, "bh_source_frame": bh_frame, "source_matrix": placement["matrix"]})
    nodes = node_art()
    p.dump(asset_path('pickups.json'), {"schema_version": 1, "pickups": records, **nodes, "fidelity_notes": ["Source NodePickup.EnterFrame draws BH.pickups0 centered at node y-30 with a four-pixel bob.", "Node names beginning '$' strip that prefix for icon lookup and omit the ground ring.", "Ground pads and rims (NodePickup 3066) are exported per colour; the runtime spins and tints the rim and halves the node alpha while taken."], "unsupported_placement_effects": sorted(p.UNSUPPORTED)})
    print("Derived", len(records), "source pickup icons", width, height)


if __name__ == "__main__":
    main()
