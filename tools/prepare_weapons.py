"""Original arm/gun/sound variants for the runtime's six supported firearms.

Families and reload visibility callbacks match Stats_Guns and UnitArms; the
weapon label selects original geometry rather than tinting an unrelated gun.
"""
from __future__ import annotations
from asset_layout import asset_path, asset_ref

import io
import math
import re
import shutil

import prepare_assets as p


WEAPONS = [
    ("Tac45", "TAC 45", "pistol", "S_TAC45"),
    ("P99", "P99", "pistol", "S_P99"),
    ("HoneyBadger", "Honey Badger", "rifle", "S_HBadger"),
    ("Xm8a1", "XM8A1", "rifle", "S_XM8"),
    ("Ak12", "AK12", "rifle", "S_AK12"),
    ("FalOsw", "FAL OSW", "rifle", "S_FAL"),
]


def copy_sound(source_class, target):
    text = (p.SOURCE / f"scripts/{source_class}.as").read_text(encoding="utf8")
    relative = re.search(r'\[Embed\(source="/([^\"]+)"', text)[1]
    shutil.copyfile(p.SOURCE / "scripts" / relative, asset_path(target))
    return asset_ref(target)


def main():
    records = []
    for weapon_id, source_id, family, sound_class in WEAPONS:
        stem = weapon_id.lower()
        clips = ({"idle": [1], "fire": list(range(2, 8)), "reload": list(range(8, 37))} if family == "pistol" else {"idle": [311], "fire": list(range(312, 315)), "reload": list(range(315, 357))})
        hidden_range = (13, 26) if family == "pistol" else (323, 337)
        count = sum(map(len, clips.values()))
        columns, cell = 16, 128
        front = p.Image.new("RGBA", (columns * cell, math.ceil(count / columns) * cell))
        back = p.Image.new("RGBA", front.size)
        animations = {}
        index = 0
        for name, source_frames in clips.items():
            indices = []
            for frame in source_frames:
                for sid, destination in ((1965, front), (928, back)):
                    content = p.Scene(weapon=source_id).render(sid, frame, skin=True, clip_hidden=hidden_range[0] <= frame < hidden_range[1])
                    data = p.svg_to_png(bytestring=p.svg_canvas(cell, cell, content, offset=(32, 64)))
                    destination.alpha_composite(p.Image.open(io.BytesIO(data)).convert("RGBA"), ((index % columns) * cell, (index // columns) * cell))
                indices.append(index)
                index += 1
            animations[name] = {"frames": indices, "fps": 30, "source_frames": source_frames, "loop": name == "idle"}
        descriptors = {}
        for part, image in (("front", front), ("back", back)):
            filename = f"{stem}_{part}_arm_atlas.png"
            texture = f"{stem}_{part}_arm.png"
            image.save(asset_path(filename))
            image.crop((0, 0, cell, cell)).save(asset_path(texture))
            descriptors[part + "_arm"] = {"texture": asset_ref(f'{texture}'), "atlas": asset_ref(f'{filename}'), "width": cell, "height": cell, "cell_width": cell, "cell_height": cell, "columns": columns, "rows": image.height // cell, "pivot": [32, 64]}
        filename = f"{stem}_gun.png"
        content = p.Scene(weapon=source_id).render(844, p.named_frame(844, source_id), skin=True)
        p.raster(p.svg_canvas(128, 64, content, offset=(32, 32)), asset_path(filename))
        sounds = {"shot": copy_sound(sound_class, f"{stem}_shot.mp3"), "reload": asset_ref('pistol_reload.mp3' if family == 'pistol' else 'reload.mp3')}
        records.append({"id": weapon_id, "source_id": source_id, "family": family, **descriptors, "animations": animations, "gun": {"texture": asset_ref(f'{filename}'), "pivot": [32, 32], "embedded_in_front_arm": True, "source_symbol": 844, "source_frame": p.named_frame(844, source_id)}, "sounds": sounds, "fidelity_notes": ["Engineer skin81; original weapon label geometry embedded in each source arm pose.", "Clip hide/show ranges are source family callbacks. Holstered secondary gun is not included."]})
        print("Weapon", source_id, count, "poses", flush=True)
    p.dump(asset_path('weapons.json'), {"schema_version": 1, "weapons": records, "source": "Stats_Guns type0 pistol/type3 rifle; UnitArms source timeline; symbol844 weapon labels", "unsupported_placement_effects": sorted(p.UNSUPPORTED)})


if __name__ == "__main__":
    main()
