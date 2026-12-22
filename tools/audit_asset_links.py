"""Audit catalog provenance, declared resources and their Rust consumers.

Manifest reachability is not runtime usage coverage. Dynamic filename assembly,
fallback art, debug previews and scripted states require separate verification.
"""
from asset_layout import asset_ref
import argparse
from collections import Counter
from datetime import datetime, timezone
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
SOURCE = ROOT / "SFH3_datas"

# These are reviewed source/runtime relationships, not guessed filename matches.
GROUPS = [
    ("maps", ["maps", "map_runtime"], ["Stats_Maps.as", "Arena.as", "PhysWorld.as"], ["main.rs", "ragdoll.rs"],
     "13 maps, source backgrounds/masks/navigation, static corpse collision boxes; arbitrary moving scenery, water and lighting scripts are not interpreted."),
    ("missions", ["missions"], ["Stats_Missions.as", "MatchSettings.as"], ["frontend.rs", "mission_runtime.rs"],
     "60 presets retained; scripted challenge/cutscene event sequences are incomplete."),
    ("gameplay_actors", ["gameplay_actors", "heads"], ["Unit.as", "Guns.as", "Stats_Classes.as"], ["gameplay_actor.rs", "main.rs"],
     "Live part rig, appearance and weapon timelines; general Flash shear/filter/timeline behavior is not implemented."),
    ("menu_actors", ["menu_actors"], ["Menu.as", "Stats_Classes.as"], ["menu_actor.rs", "hero_ui.rs"],
     "Menu actor2090 poses, appearance, holsters; runtime parity for every nested transform remains unverified."),
    ("weapons", ["weapons", "guns", "class_weapons", "weapon_variants"], ["Stats_Guns.as", "ItemBox.as", "Guns.as"], ["main.rs", "weapon_presentation.rs", "inventory_ui.rs"],
     "Source stats/shot-reload audio, class arms and rarity art; all source weapon effect callbacks are not represented."),
    ("pickups", ["pickups"], ["NodePickup.as"], ["main.rs", "effects.rs", "music.rs"],
     "All six pickup variants; source resource sounds now connected for the controlled hero."),
    ("ui", ["ui"], ["Menu.as", "Hud.as", "PostGame.as", "ItemBox.as"], ["original_ui.rs", "inventory_ui.rs", "results_ui.rs", "progression_ui.rs"],
     "Plates, source nodes/icons, XP/funds animation and Store symbol2722 timeline; auxiliary UI states still require per-branch reference comparison."),
    ("slots", ["slots"], ["SlotMachine.as", "Menu.as"], ["slot_machine.rs", "inventory_ui.rs", "profile.rs"],
     "Original machine plates, reel/icon frames and native timing/pricing/reward flow; full Flash runtime parity remains unverified."),
    ("cinematics", ["cinematics"], ["Cutscene.as", "CutsceneBg.as", "Main.as"], ["cinematics.rs", "frontend.rs", "main.rs"],
     "Intro/ending camera/fade/dialogue and all1821 credits timeline frames; nested scenery animation, startup logos and Flash pixel parity remain unverified."),
    ("effects", ["effects"], ["Effect.as", "Particle.as", "BH.as", "Unit.as"], ["effects.rs"],
     "Source clips for represented combat/pickup/skill events; catalog presence does not guarantee every clip is triggered, especially gore and scripted effects."),
    ("ambient", ["map_particles"], ["Stats_MapParticles.as", "Particle.as"], ["ambient.rs", "effects.rs"],
     "53 original map emitter placements; lighting, blend/glow and original Math.random sequence remain unverified."),
    ("map_decor", ["map_decor"], ["Arena.as"], ["map_decor.rs"],
     "Live Arena children of all 13 maps; the large Volcano lava clip runs at half rate."),
    ("objectives_radar", ["objectives", "radar"], ["NodeCtfFlag.as", "NodeHoldpoint.as", "Radar.as", "Hud.as"], ["objectives.rs", "radar.rs", "music.rs"],
     "CTF/DOM visuals and radar, CTF audio; source blur/glow not reproduced."),
    ("ragdolls", ["ragdolls"], ["PhysActor.as", "PhysWorld.as"], ["ragdoll.rs", "main.rs"],
     "Source part/joint/cosmetic descriptors; custom solver changes are not a Box2D runtime-parity certificate."),
    ("perks", ["perks"], ["Stats_Perks.as", "Stats_Classes.as"], ["metagame.rs", "original_ui.rs", "hero_ui.rs"],
     "Catalog/icons plus represented hero stats; not a guarantee that every script branch has an equivalent."),
    ("music", ["music"], ["SH.as", "Stats_Missions.as"], ["music.rs"],
     "Menu, six tracks and three scripted overrides preserved; SH fade/voice ducking are not faithfully reproduced."),
    ("sounds", ["sounds", "support"], ["SH.as", "NodePickup.as", "Unit.as", "NodeCtfFlag.as"], ["music.rs", "main.rs"],
     "All125 S_* class bytes preserved with source call/table sites. Runtime connects weapon shot/reload, legacy death, pickup,16 killstreak and CTF cues. Other UI/impact/scripted sounds remain pending."),
    ("compatibility_actors", ["characters", "character"], ["Unit.as", "Stats_Classes.as"], ["main.rs"],
     "Legacy atlas fallback retained beside current part rig; existence does not mean it is selected in current gameplay."),
]


def strings(value):
    if isinstance(value, dict):
        for key, child in value.items():
            yield key
            yield from strings(child)
    elif isinstance(value, list):
        for child in value:
            yield from strings(child)
    elif isinstance(value, str):
        yield value


def references(roots):
    found, missing, pending = set(), set(), [asset_ref(root + '.json') for root in roots]
    while pending:
        relative = pending.pop()
        if relative in found:
            continue
        found.add(relative)
        path = ASSETS / relative
        if not path.is_file():
            missing.add(relative)
            continue
        if path.suffix == ".json":
            data = json.loads(path.read_text(encoding="utf8"))
            pending.extend(s for s in strings(data) if s.startswith("derived/") and "\n" not in s)
    return sorted(found), sorted(missing)


def build_report():
    inventory = {}
    for folder in sorted(p for p in SOURCE.iterdir() if p.is_dir()):
        files = [p for p in folder.rglob("*") if p.is_file()]
        inventory[folder.name] = {"files": len(files), "bytes": sum(p.stat().st_size for p in files)}
    groups, reachable = [], set()
    for ident, roots, source, consumers, status in GROUPS:
        resources, missing = references(roots)
        reachable.update(resources)
        source_paths = ["scripts/" + f for f in source if (SOURCE / "scripts" / f).is_file()]
        runtime_paths = ["crates/sfh_app/src/" + f for f in consumers if (ROOT / "crates/sfh_app/src" / f).is_file()]
        groups.append({"id": ident, "catalogs": roots, "source_code": source_paths, "runtime_consumers": runtime_paths,
                       "declared_resources": resources, "declared_resource_count": len(resources),
                       "missing_resources": missing, "status_and_gaps": status})
    files = {p.relative_to(ASSETS).as_posix() for p in (ASSETS / "derived").rglob('*') if p.is_file()}
    unclassified = sorted(files - reachable)
    return {"schema_version": 1, "generated_at_utc": datetime.now(timezone.utc).isoformat(),
            "method": "Reviewed catalog→source→consumer mapping; transitive declared derived/ paths. No runtime load trace, no Flash execution.",
            "source_inventory": inventory, "derived_file_count": len(files),
            "declared_by_reviewed_catalogs": len(files & reachable), "groups": groups,
            "outside_declared_graph": unclassified,
            "outside_declared_graph_extensions": dict(Counter(Path(p).suffix for p in unclassified)),
            "interpretation": "Outside graph is NOT a list of unused assets: dynamic paths, aliases, preview fixtures, SVG intermediates and reports can be included. Reachable is NOT proof that a runtime event uses an asset.",
            "remaining_work": ["Generic challenge event execution and nested cinematic scenery animation", "Reference comparison for source slot-machine timing/reward/sound branches", "Per-weapon impact/reflect callbacks: core events do not retain all required source weapon information", "Voice payloads: SH.playVoice exists, but no non-null source call payloads were found in exported mission scripts", "Flash filters, lighting, moving scenery and general timeline interpreter", "Runtime asset-load trace and original Flash frame comparison before claiming complete usage/parity"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", type=Path, default=ROOT / "artifacts/asset-source-links.json")
    args = parser.parse_args()
    report = build_report()
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, indent=2), encoding="utf8")
    print(json.dumps({"groups": len(report["groups"]), "derived_files": report["derived_file_count"],
                      "catalog_declared_files": report["declared_by_reviewed_catalogs"],
                      "outside_declared_graph": len(report["outside_declared_graph"]),
                      "missing_declared_resources": sum(len(g["missing_resources"]) for g in report["groups"])}))


if __name__ == "__main__":
    main()
