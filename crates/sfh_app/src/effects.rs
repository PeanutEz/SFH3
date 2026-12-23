//! Render original BH effect atlases on the fixed simulation clock.
use super::*;
#[path = "ambient.rs"]
mod ambient;
#[derive(Deserialize)]
struct EffectClip {
    frames: Vec<usize>,
}

fn projectile_bitmap(id: &str) -> bool {
    matches!(
        id,
        "gas_rocket" | "grenade" | "bulletsparkIce" | "snowFall" | "FT" | "Ice" | "acid"
    )
}

fn buff_bitmap(id: &str) -> bool {
    matches!(
        id,
        "surge"
            | "surgeGreen"
            | "healthPickup"
            | "armorPickup"
            | "shieldHex"
            | "shieldHexBlue"
            | "critBoost"
            | "aimBoost"
            | "healthRegen"
            | "tankFire"
            | "tankIce"
            | "lightningGreen"
            | "lightningYellow"
            | "lightningRed"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn world() -> World {
        World::new(
            sfh_core::CollisionMask::new(800, 600, vec![0; 800 * 600 * 4]),
            vec![Point::new(100., 200.), Point::new(400., 200.)],
            vec![],
        )
    }
    #[test]
    fn shell_ejection_uses_separate_axis_jitter_and_source_rotation_basis() {
        let right = shell_velocity(0., 1., [-15., 15.]);
        let left = shell_velocity(180., -1., [15., -15.]);
        assert!(right.x < 0. && right.y < 0.);
        assert!(left.x > 0. && left.y < 0.);
        // Independent x/y draws do not constrain every casing to speed 8.
        assert!((right.x.hypot(right.y) - 8.).abs() > 0.1);
        let turret = shell_velocity(-90., 0., [0., 0.]);
        assert!(turret.x.abs() < 1e-9 && (turret.y + 8.).abs() < 1e-9);
    }

    #[test]
    fn a_spent_flame_resumes_at_its_projectile_frame() {
        let mut world = world();
        world.tick = 50;
        world.events.push(Event::EffectAt {
            pos: Point::new(10., 20.),
            id: "FT",
            frame: 4,
        });
        assert_eq!(trail_bursts(&world, 0)[0].start, 46);
    }
    #[test]
    fn shipped_catalog_has_source_rotations_and_turret_firing_frames() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/derived/scripts/effects.json"
        );
        let catalog: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let effects = catalog["effects"].as_array().unwrap();
        assert!(effects.iter().all(|e| e["rotations"].is_u64()));
        // Some clips are cached in two poses, others in three.
        for poses in [2, 3] {
            assert!(effects.iter().any(|e| e["rotations"] == poses));
        }
        for turret in catalog["turrets"].as_array().unwrap() {
            assert_eq!(turret["fire"].as_array().unwrap().len(), 6);
        }
    }

    #[test]
    fn team_skill_bursts_target_living_allies_and_ffa_only_the_caster() {
        let mut world = world();
        world.config.team_size = 2;
        world.reset();
        world.events.clear();
        world.events.push(Event::Skill {
            unit: 0,
            id: "armor".into(),
            origin: world.units[0].pos,
        });
        let bursts = event_bursts(&world);
        assert_eq!(bursts.iter().filter(|b| b.id == "shieldHex").count(), 2);
        assert_eq!(bursts.iter().filter(|b| b.id == "armorPickup").count(), 2);
        assert_eq!(bursts.iter().filter(|b| b.id == "useStreak").count(), 1);
        assert!(bursts.iter().filter(|b| b.id == "shieldHex").all(|b| {
            world
                .units
                .iter()
                .take(2)
                .any(|u| b.pos == Point::new(u.pos.x, u.pos.y - 40.))
        }));
        world.config.mode = GameMode::Deathmatch;
        assert_eq!(
            event_bursts(&world)
                .iter()
                .filter(|b| b.id == "shieldHex")
                .count(),
            1
        );
        world.config.mode = GameMode::TeamDeathmatch;
        world.units[1].dead = true;
        assert_eq!(
            event_bursts(&world)
                .iter()
                .filter(|b| b.id == "shieldHex")
                .count(),
            1
        );
    }
    #[test]
    fn smoke_preserves_departure_position_and_renders_both_source_flashes() {
        let mut world = world();
        world.events.clear();
        let origin = Point::new(250., 300.);
        world.units[0].pos = origin;
        world.units[0].spawn_ticks = 0;
        world.units[0].hero.streak = Some("smoke".into());
        world.units[0].streak_charge = 999.;
        assert!(world.activate_skill(0));
        let destination = world.units[0].pos;
        assert_ne!(origin, destination);
        assert!(world.events.iter().any(|event| matches!(event,
            Event::Skill { unit: 0, id, origin: from } if id == "smoke" && *from == origin
        )));
        let bursts = event_bursts(&world);
        let flashes: Vec<_> = bursts
            .iter()
            .filter(|b| b.id == "ninjaFlash")
            .map(|b| b.pos)
            .collect();
        assert_eq!(
            flashes,
            [
                Point::new(origin.x, origin.y - 80.),
                Point::new(destination.x, destination.y - 80.)
            ]
        );
        let streak: Vec<_> = bursts
            .iter()
            .filter(|b| b.id == "useStreak")
            .map(|b| b.pos)
            .collect();
        assert_eq!(streak, [Point::new(origin.x, origin.y - 100.)]);
    }
    #[test]
    fn projectile_trail_events_follow_source_samples_and_particle_setting() {
        let mut world = world();
        world.events.clear();
        world.events.push(Event::Effect {
            pos: Point::new(10., 20.),
            id: "gas_rocket",
            detail: false,
        });
        world.events.push(Event::Effect {
            pos: Point::new(15., 20.),
            id: "gas_rocket",
            detail: true,
        });
        world.events.push(Event::Paint {
            pos: Point::new(30., 20.),
            id: "acid",
            frame: 3,
            pose: 1,
            detail: false,
        });
        world.events.push(Event::Paint {
            pos: Point::new(40., 20.),
            id: "acid",
            frame: 4,
            pose: 1,
            detail: true,
        });
        let all = trail_bursts(&world, 2);
        assert_eq!(all.len(), 2);
        assert!(
            all.iter()
                .all(|b| b.id == "gas_rocket" && b.start == world.tick)
        );
        // SD.graphPart "Low" drops only the second sample of each step.
        let low = trail_bursts(&world, 0);
        assert_eq!(low.len(), 1);
        assert_eq!(low[0].pos, Point::new(10., 20.));
        assert_eq!(
            projectile_paints(&world, 2),
            vec![
                ("acid".into(), Point::new(30., 20.), 3, 1),
                ("acid".into(), Point::new(40., 20.), 4, 1),
            ]
        );
        assert_eq!(projectile_paints(&world, 0).len(), 1);
    }
    #[test]
    fn status_particles_follow_source_cadence_and_do_not_reveal_invisible_units() {
        let mut world = world();
        world.units[0].status.fire = 60;
        world.units[0].status.crit_boost = 60;
        world.tick = 3;
        let bursts = status_bursts(&world);
        assert_eq!(
            bursts.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(),
            ["flame", "critBoost"]
        );
        world.tick = 4;
        assert_eq!(status_bursts(&world).len(), 1);
        world.units[0].status.fire = 8;
        assert!(status_bursts(&world).is_empty());
        world.units[0].status.fire = 7;
        assert_eq!(status_bursts(&world).len(), 1);
        world.units[0].status.invisibility = 0.7;
        assert!(status_bursts(&world).is_empty());
        world.units[0].status.invisibility = 0.;
        world.units[0].dead = true;
        assert!(status_bursts(&world).is_empty());
    }
    #[test]
    fn inspire_emits_every_five_ticks_and_expiring_fire_uses_source_visual_snapshot() {
        let mut world = world();
        world.tick = 5;
        world.units[0].status.inspire_boost = 15;
        let ids = |world: &World| {
            status_bursts(world)
                .into_iter()
                .map(|b| b.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&world), ["critBoost"]);
        world.tick = 6;
        assert!(ids(&world).is_empty());
        world.units[0].status.inspire_boost = 0;
        let mut visual = world.units[0].status.clone();
        visual.fire = 1;
        world.units[0].status_visual = Some(visual);
        assert_eq!(ids(&world), ["flame"]);
        world.units[0].status_visual = Some(sfh_core::StatusEffects::default());
        assert!(ids(&world).is_empty());
    }
    #[test]
    fn explosion_and_fairy_keep_their_full_source_animation_ranges() {
        let catalog: Catalog =
            serde_json::from_str(include_str!("../../../assets/derived/scripts/effects.json"))
                .unwrap();
        let explosion = catalog
            .effects
            .iter()
            .find(|e| e.id == "explosion")
            .unwrap();
        assert_eq!(explosion.animations["idle"].frames.len(), 44);
        assert_eq!(explosion.animations["idle"].frames.last(), Some(&43));
        let fairy = catalog.effects.iter().find(|e| e.id == "fairy").unwrap();
        assert_eq!(fairy.animations["idle"].frames, vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(fairy.animations["fish"].frames, vec![6, 7]);
    }
    fn combat_catalog() -> HashMap<String, WeaponEffects> {
        let catalog: Catalog =
            serde_json::from_str(include_str!("../../../assets/derived/scripts/effects.json"))
                .unwrap();
        catalog
            .weapon_effects
            .into_iter()
            .map(|e| (e.id.clone(), e))
            .collect()
    }
    #[test]
    fn headshot_text_renders_source_art_rises_and_expires_after_21_ticks() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let effects = Effects::load(
            &root,
            app.world().resource::<AssetServer>(),
            &mut Assets::default(),
        );
        let image = effects.art["headshot"].image.clone();
        app.insert_resource(effects);
        let draw = app.world_mut().register_system(present);
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.world.tick = 1;
            game.world.events = vec![Event::Headshot {
                pos: Point::new(400., 247.5),
            }];
        }
        app.world_mut().run_system_once(collect).unwrap();
        app.world_mut().run_system(draw).unwrap();
        let mut sprites = app.world_mut().query::<(&Sprite, &Transform)>();
        let start = *sprites
            .iter(app.world())
            .find(|(s, _)| s.image == image)
            .unwrap()
            .1;
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.world.tick = 2;
            game.world.events.clear();
            game.world.units[0].pos.x += 200.;
        }
        app.world_mut().run_system_once(collect).unwrap();
        app.world_mut().run_system(draw).unwrap();
        let next = sprites
            .iter(app.world())
            .find(|(s, _)| s.image == image)
            .unwrap()
            .1;
        assert_eq!(next.translation.x, start.translation.x);
        assert_eq!(next.translation.y, start.translation.y + 1.);
        app.world_mut().resource_mut::<Match>().world.tick = 22;
        app.world_mut().run_system_once(collect).unwrap();
        app.world_mut().run_system(draw).unwrap();
        assert!(!sprites.iter(app.world()).any(|(s, _)| s.image == image));
    }
    #[test]
    fn fixed_tick_collection_retains_shots_between_render_frames_without_duplicates() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let effects = Effects::load(
            &root,
            app.world().resource::<AssetServer>(),
            &mut Assets::default(),
        );
        app.insert_resource(effects);
        for tick in 1..=2 {
            {
                let mut game = app.world_mut().resource_mut::<Match>();
                game.world.tick = tick;
                game.world.events = vec![Event::Muzzle {
                    pos: Point::new(100. + tick as f64, 200.),
                    weapon: "XM8A1",
                }];
            }
            app.world_mut().run_system_once(collect).unwrap();
            app.world_mut().run_system_once(collect).unwrap();
        }
        let effects = app.world().resource::<Effects>();
        assert_eq!(effects.combat_evidence().muzzle_bursts, 2);
        let smoke: Vec<_> = effects.bursts.iter().filter(|b| b.id == "smoke").collect();
        assert_eq!(
            smoke.len(),
            2,
            "both fixed ticks must survive until rendering"
        );
        assert_eq!(smoke.iter().map(|b| b.start).collect::<Vec<_>>(), [1, 2]);
    }
    #[test]
    fn winning_shot_and_particles_survive_results_and_a_batched_fixed_tick() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, path) = crate::input_tests::fixture(Screen::Results);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let effects = Effects::load(
            &root,
            app.world().resource::<AssetServer>(),
            &mut Assets::default(),
        );
        app.insert_resource(effects);
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.world.tick = 10;
            game.world.events = vec![Event::Muzzle {
                pos: Point::new(400., 200.),
                weapon: "XM8A1",
            }];
            game.world.tracers = vec![sfh_core::Tracer {
                from: Point::new(100., 200.),
                to: Point::new(400., 200.),
                team: 0,
                life: 1,
                segments: vec![[Point::new(100., 200.), Point::new(400., 200.)]],
                layers: vec![sfh_core::TracerLayer {
                    width: 2.,
                    color: 0xffffff,
                    alpha: 1.,
                }],
            }];
        }
        app.world_mut().run_system_once(collect).unwrap();
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.world.tick = 11;
            game.end_ticks = 1;
            game.world.events.clear();
            game.world.tracers.clear();
        }
        app.world_mut().run_system_once(collect).unwrap();
        let draw = app.world_mut().register_system(crate::present);
        app.world_mut().run_system(draw).unwrap();
        let mut rays = app.world_mut().query_filtered::<(), With<TracerArt>>();
        assert_eq!(
            rays.iter(app.world()).count(),
            1,
            "the killing ray must reach a render frame"
        );
        app.world_mut().run_system_once(present).unwrap();
        let mut particles = app.world_mut().query_filtered::<(), With<FxArt>>();
        assert!(
            particles.iter(app.world()).count() > 0,
            "Results must keep the winning-shot FX"
        );
        app.world_mut().run_system(draw).unwrap();
        assert_eq!(
            rays.iter(app.world()).count(),
            0,
            "the cached killing ray is presented once"
        );
        app.world_mut().resource_mut::<Match>().end_ticks = END_SCREEN_TICKS;
        app.world_mut().run_system_once(collect).unwrap();
        app.world_mut().run_system_once(present).unwrap();
        assert_eq!(particles.iter(app.world()).count(), 0);
        drop(app);
        crate::input_tests::cleanup(&path);
    }
    #[test]
    fn firearm_effects_use_snapshotted_contact_and_retreat_positions() {
        let mut world = world();
        world.events.clear();
        let muzzle = Point::new(128., 145.);
        let contact = Point::new(390., 150.);
        let retreated = Point::new(380., 150.);
        world.events.push(Event::Muzzle {
            pos: muzzle,
            weapon: "XM8A1",
        });
        world.events.push(Event::BulletImpact {
            pos: contact,
            effect_pos: retreated,
            weapon: "XM8A1",
            target: sfh_core::BulletImpactTarget::Unit {
                shielded: false,
                spawn_protected: false,
            },
        });
        // Rendering must never derive hit position from the actor's later pose.
        world.units[1].pos = Point::new(700., 500.);
        world.units[1].dead = true;
        let bursts = combat_bursts(&world, &combat_catalog(), 2, 2);
        assert_eq!(
            bursts
                .iter()
                .map(|b| (b.id.as_str(), b.pos))
                .collect::<Vec<_>>(),
            [
                ("smoke", muzzle),
                ("bloodmist", contact),
                ("bulletspark", retreated)
            ]
        );
    }
    #[test]
    fn blood_options_armor_spawn_and_elemental_no_blood_follow_bullet_source() {
        use sfh_core::BulletImpactTarget;
        let mut world = world();
        let pos = Point::new(300., 160.);
        let weapons = combat_catalog();
        for (weapon, shielded, spawn_protected, blood, expected) in [
            ("XM8A1", false, false, 2, vec!["bloodmist", "bulletspark"]),
            ("XM8A1", false, false, 0, vec!["bulletspark"]),
            ("XM8A1", true, false, 2, vec!["bulletspark", "bulletspark"]),
            ("XM8A1", true, true, 2, vec!["bulletspark"]),
            ("Freeze Ray", false, false, 2, vec!["bulletsparkIce"]),
            ("Freeze Ray", true, false, 2, vec!["bulletsparkIce"]),
        ] {
            world.events = vec![Event::BulletImpact {
                pos,
                effect_pos: pos,
                weapon,
                target: BulletImpactTarget::Unit {
                    shielded,
                    spawn_protected,
                },
            }];
            assert_eq!(
                combat_bursts(&world, &weapons, blood, 2)
                    .iter()
                    .map(|b| b.id.as_str())
                    .collect::<Vec<_>>(),
                expected,
                "{weapon}, shielded={shielded}, spawn={spawn_protected}, blood={blood}"
            );
        }
    }
    #[test]
    fn wall_turret_and_weapon_family_effects_keep_source_variants() {
        use sfh_core::BulletImpactTarget;
        let mut world = world();
        let pos = Point::new(300., 160.);
        world.events = vec![
            Event::Muzzle {
                pos,
                weapon: "Intervention",
            },
            Event::Muzzle {
                pos,
                weapon: "Knife",
            },
            Event::Muzzle {
                pos,
                weapon: "Ion Cannon",
            },
            Event::BulletImpact {
                pos,
                effect_pos: pos,
                weapon: "XM8A1",
                target: BulletImpactTarget::Wall { color: 0xffffff },
            },
            Event::BulletImpact {
                pos,
                effect_pos: pos,
                weapon: "Freeze Ray",
                target: BulletImpactTarget::Turret,
            },
        ];
        let weapons = combat_catalog();
        assert_eq!(
            combat_bursts(&world, &weapons, 2, 2)
                .iter()
                .map(|b| b.id.as_str())
                .collect::<Vec<_>>(),
            [
                "bigsmoke",
                "beam",
                "bulletspark",
                "snowSplash",
                "bulletspark",
                "bulletsparkIce"
            ]
        );
        assert!(
            !combat_bursts(&world, &weapons, 2, 0)
                .iter()
                .any(|b| b.id == "snowSplash")
        );
    }
}
#[derive(Deserialize)]
struct Definition {
    id: String,
    atlas: String,
    cell_width: u32,
    cell_height: u32,
    columns: u32,
    rows: u32,
    pivot: [f32; 2],
    #[serde(default)]
    canvas_offset: [f32; 2],
    #[serde(default)]
    source_matrix: Option<[f32; 6]>,
    /// BH rotAmt: 0, or the number of cached rotations of this clip.
    #[serde(default)]
    rotations: u32,
    frames: Vec<usize>,
    #[serde(default)]
    animations: HashMap<String, EffectClip>,
}
#[derive(Deserialize)]
struct TurretPart {
    texture: String,
    width: f32,
    height: f32,
    pivot: [f32; 2],
}
#[derive(Deserialize)]
struct TurretDef {
    id: String,
    base: TurretPart,
    head: TurretPart,
    /// MC.head frames 2 to 7, played once by gotoAndPlay(2) on each shot.
    #[serde(default)]
    fire: Vec<TurretPart>,
    head_anchor: [f32; 2],
}
#[derive(Deserialize)]
struct Catalog {
    effects: Vec<Definition>,
    #[serde(default)]
    turrets: Vec<TurretDef>,
    #[serde(default)]
    weapon_effects: Vec<WeaponEffects>,
}
#[derive(Deserialize)]
struct WeaponEffects {
    id: String,
    shoot: String,
    hit: String,
    #[serde(default)]
    shell: String,
    no_blood: bool,
}
/// Particle behave "shell": gravity, one bounce, gone 20 ticks after landing.
struct Shell {
    pos: Point,
    speed: Point,
    hit_count: u32,
    sub: String,
    frame: usize,
}
struct Art {
    definition: Definition,
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}
struct TurretArt {
    definition: TurretDef,
    base: Handle<Image>,
    head: Handle<Image>,
    fire: Vec<Handle<Image>>,
}
/// One bitscreen.paint call: clip, position, zero-based frame, pose.
type Paint = (String, Point, u64, u32);
struct Burst {
    id: String,
    pos: Point,
    start: u64,
    /// Effect.rotation: which of BH's cached rotations was drawn, as a
    /// random number below 6 (the clips have none, 2 or 3).
    pose: u32,
}

// Unit.useKillstreak and Status.heal/repair use these exact BH clips and offsets.
/// Particle "text" (ySpd -1, yVel 20 ticks) / "slowText" (-0.7, 35 ticks)
/// for symbol4054 bigText labels; headshot keeps its measured 21 ticks.
fn text_motion(id: &str) -> Option<(u64, f64)> {
    match id {
        "headshot" => Some((21, 1.)),
        "killstreak" | "ready" => Some((35, 0.7)),
        id if id.starts_with("exp_") => Some((35, 0.7)),
        "critical" | "lucky" | "focus" | "jam" | "adren" | "killsteal" | "overkill" | "dodge"
        | "ammo" | "gunplay" | "unstoppable" => Some((20, 1.)),
        _ => None,
    }
}

fn event_bursts(world: &World) -> Vec<Burst> {
    let mut bursts = Vec::new();
    let mut push = |id: &str, pos: Point| {
        bursts.push(Burst {
            id: id.into(),
            pos,
            start: world.tick,
            pose: 0,
        });
    };
    for event in &world.events {
        match event {
            Event::Headshot { pos } => push("headshot", *pos),
            Event::BigText { pos, id } => push(id, *pos),
            // Bullet.checkSplash spawns no art itself; effHit comes from BulletImpact.
            Event::Pickup { unit, kind, .. } => {
                if let Some(u) = world.units.get(*unit) {
                    let id = match kind {
                        sfh_core::PickupKind::Health | sfh_core::PickupKind::HealthBig => {
                            "healthPickup"
                        }
                        sfh_core::PickupKind::Armor | sfh_core::PickupKind::ArmorBig => {
                            "armorPickup"
                        }
                        _ => "ammoPickup",
                    };
                    push(id, Point::new(u.pos.x, u.pos.y - 40.));
                }
            }
            Event::Juggernaut { unit } => {
                if let Some(u) = world.units.get(*unit) {
                    push("oneManArmy", Point::new(u.pos.x, u.pos.y - 100.));
                }
            }
            Event::Skill { unit, id, origin } => {
                let Some(u) = world.units.get(*unit) else {
                    continue;
                };
                push("useStreak", Point::new(origin.x, origin.y - 100.));
                if id == "smoke" {
                    push("ninjaFlash", Point::new(origin.x, origin.y - 80.));
                }
                let (clip, offset) = match id.as_str() {
                    "akimbo" | "betsy" | "shuriken" => ("surge", 80.),
                    "aimbot" | "wallhack" => ("surgeGreen", 80.),
                    "mirror" | "element" => ("shieldHexBlue", 30.),
                    "smoke" => ("ninjaFlash", 80.),
                    "heal" => ("healthPickup", 40.),
                    "armor" => ("shieldHex", 40.),
                    "critboost" | "rofboost" => ("surgeGreen", 80.),
                    _ => continue,
                };
                if matches!(id.as_str(), "heal" | "armor" | "critboost" | "rofboost") {
                    for (i, ally) in world.units.iter().enumerate() {
                        let allied = i == *unit
                            || (u.team == ally.team
                                && (world.config.mode.is_team()
                                    || world.config.mode == GameMode::OneManArmy));
                        if allied && !ally.dead {
                            // Status.repair(9999) emits its pickup before
                            // Unit.useKillstreak adds the shield clip.
                            if id == "armor" {
                                push("armorPickup", Point::new(ally.pos.x, ally.pos.y - 40.));
                            }
                            push(clip, Point::new(ally.pos.x, ally.pos.y - offset));
                        }
                    }
                } else {
                    if matches!(id.as_str(), "mirror" | "element") {
                        push("armorPickup", Point::new(u.pos.x, u.pos.y - 40.));
                    }
                    push(clip, Point::new(u.pos.x, u.pos.y - offset));
                }
            }
            _ => {}
        }
    }
    bursts
}

/// Bullet_Proj_Basic/Follow/Stick/Bounce.as: Game.createEffect at every
/// movement step. Each source effect animates on its own, so these samples
/// form the rocket/grenade trail (7 puffs per tick for SMAWG). The `detail`
/// half is the call the source only makes when `SD.graphPart` is non-zero.
fn trail_bursts(world: &World, particles: u8) -> Vec<Burst> {
    world
        .events
        .iter()
        .filter_map(|event| match event {
            Event::Effect { pos, id, detail } if !detail || particles > 0 => Some(Burst {
                id: (*id).into(),
                pos: *pos,
                start: world.tick,
                pose: 0,
            }),
            Event::EffectAt { pos, id, frame } => Some(Burst {
                id: (*id).into(),
                pos: *pos,
                start: world.tick.saturating_sub(*frame as u64),
                pose: 0,
            }),
            _ => None,
        })
        .collect()
}

/// Bullet_Proj_Frames.as:32-45 bitscreen.paint of the projectile animation.
/// The bit screen is cleared every frame, so these last one tick only.
fn projectile_paints(world: &World, particles: u8) -> Vec<Paint> {
    world
        .events
        .iter()
        .filter_map(|event| match event {
            Event::Paint {
                pos,
                id,
                frame,
                pose,
                detail,
            } if !detail || particles > 0 => Some(((*id).into(), *pos, *frame as u64, *pose)),
            _ => None,
        })
        .collect()
}

// Bullet.doHitEffect creates flesh/armor contact at the collision sample,
// then effHit at the retreated projectile position. Neither should be
// reconstructed from a unit that may have moved, died, or changed equipment.
fn combat_bursts(
    world: &World,
    weapons: &HashMap<String, WeaponEffects>,
    blood: u8,
    particles: u8,
) -> Vec<Burst> {
    use sfh_core::BulletImpactTarget;
    let mut bursts = Vec::new();
    let mut push = |id: &str, pos: Point| {
        if !id.is_empty() {
            bursts.push(Burst {
                id: id.into(),
                pos,
                start: world.tick,
                pose: 0,
            });
        }
    };
    for event in &world.events {
        match event {
            Event::Muzzle { pos, weapon } => {
                if let Some(effect) = weapons.get(*weapon) {
                    push(&effect.shoot, *pos);
                }
            }
            Event::BulletImpact {
                pos,
                effect_pos,
                weapon,
                target,
            } => {
                let Some(effect) = weapons.get(*weapon) else {
                    continue;
                };
                match target {
                    BulletImpactTarget::Unit {
                        shielded,
                        spawn_protected,
                    } => {
                        if !spawn_protected && !effect.no_blood {
                            if *shielded {
                                push("bulletspark", *pos);
                            } else if blood > 0 {
                                push("bloodmist", *pos);
                            }
                        }
                    }
                    BulletImpactTarget::Turret => push("bulletspark", *pos),
                    // Bullet.doHitEffect "corpse": bloodmist when gore is on.
                    BulletImpactTarget::Corpse => {
                        // Unlike a living unit, noBlood is not checked here.
                        if blood > 0 {
                            push("bloodmist", *pos);
                        }
                    }
                    BulletImpactTarget::Wall { .. } => {}
                }
                push(&effect.hit, *effect_pos);
                // BH has snowSplash, drawn over effHit. mud_splash/leaf_splash
                // are stale names in Bullet.as with no clip in this SWF export.
                if particles > 0 && *target == (BulletImpactTarget::Wall { color: 0xffffff }) {
                    push("snowSplash", *effect_pos);
                }
            }
            _ => {}
        }
    }
    bursts
}

/// Status.EnterFrame bitscreen.paint calls: one frame drawn this tick only.
fn status_paints(world: &World) -> Vec<Paint> {
    let mut paints = Vec::new();
    let blink = |ticks: u32| ticks > 10 || ticks % 2 == 1;
    for u in world.units.iter().filter(|u| !u.dead) {
        let status = u.status_visual.as_ref().unwrap_or(&u.status);
        let at = |rise: f64| Point::new(u.pos.x, u.pos.y - rise);
        let fc = u
            .status_visual
            .as_ref()
            .map_or(world.tick, |_| u.status_frame);
        if status.frozen > 0 {
            paints.push(("ice".into(), at(30.), 0, 0));
        }
        if status.invisibility >= 0.7 {
            continue;
        }
        for (ticks, id) in [
            (status.wallhack, "lightningGreen"),
            (status.aimbot, "lightningYellow"),
            (status.akimbo, "lightningRed"),
        ] {
            if ticks > 0 && blink(ticks) {
                paints.push((id.into(), at(30.), fc % 6, 0));
            }
        }
        if status.tag > 0 {
            paints.push(("scan".into(), at(30.), 0, 0));
        }
        if status.reflect > 0 && blink(status.reflect) {
            paints.push(("tankFire".into(), at(40.), fc % 11, 0));
        }
        if status.element > 0 && blink(status.element) {
            paints.push(("tankIce".into(), at(40.), fc % 13, 0));
        }
    }
    paints
}

/// Math.random stand-in for cosmetics, in [0, 1).
fn random(seed: &mut u64) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 11) as f64 / (1u64 << 53) as f64
}
/// Unit.as surface and flag cosmetics: snow steps, launchpad embers, paper.
fn unit_cosmetics(effects: &mut Effects, world: &World) {
    let tick = world.tick;
    for (i, u) in world.units.iter().enumerate().filter(|(_, u)| !u.dead) {
        match u.surface(&world.mask) {
            // Unit.as:695-700.
            0xffffff if u.vel.x.abs() > 1. && tick.is_multiple_of(3) => {
                effects.bursts.push(Burst {
                    id: "snowSplash".into(),
                    pos: Point::new(u.pos.x, u.pos.y - 4.),
                    start: tick,
                    pose: 0,
                })
            }
            // Unit.as:601-626: embers over the two hard-coded launch pads.
            surface @ (0x0066ff | 0x0069ff) => {
                let (xs, ys) = if surface == 0x0066ff {
                    ([848., 911.], [778., 934.])
                } else {
                    ([1963., 2015.], [777., 939.])
                };
                let count = 10 + (random(&mut effects.seed) * 16.) as usize;
                for _ in 0..count {
                    let s = &mut effects.seed;
                    let pos = Point::new(
                        xs[0] + random(s) * (xs[1] - xs[0]),
                        ys[0] + random(s) * (ys[1] - ys[0]),
                    );
                    let speed = Point::new(random(s) * 4. - 2., random(s) * 4. - 1.);
                    effects.ambient.push("ember", "idle", pos, "spark", speed);
                }
            }
            _ => {}
        }
        // Unit.as:766-771: the carrier sheds paper every 7 ticks moving, 20 still.
        let carrying = world.flags.iter().any(|f| f.carrier == Some(i));
        if carrying && tick.is_multiple_of(if u.vel.x.abs() > 0.5 { 7 } else { 20 }) {
            let s = &mut effects.seed;
            let pos = Point::new(
                u.pos.x + random(s) * 14. - 7.,
                u.pos.y - 10. - random(s) * 10.,
            );
            let animation = if random(s) < 0.5 { "idle1" } else { "idle2" };
            effects
                .ambient
                .push("paper", animation, pos, "effect", Point::default());
        }
    }
}
fn shell_velocity(rot: f64, flip: f64, jitter: [f64; 2]) -> Point {
    // Particle.as:99-100 calls UT.rand independently for x and y. The
    // event rotation is source rotation minus 90 degrees (Rust's aim basis).
    Point::new(
        (rot - 110. * flip + jitter[0]).to_radians().cos() * 8.,
        (rot - 110. * flip + jitter[1]).to_radians().sin() * 8.,
    )
}
fn step_shells(effects: &mut Effects, world: &World, particles: u8) {
    // Particle plays the casing's spin from frame 1 and loops it.
    for shell in &mut effects.shells {
        shell.frame += 1;
    }
    for event in &world.events {
        let Event::Shell {
            pos,
            rot,
            flip,
            weapon,
        } = event
        else {
            continue;
        };
        let Some(sub) = effects.weapon_effects.get(*weapon).map(|e| e.shell.clone()) else {
            continue;
        };
        // Guns.shoot needs SD.graphPart; the turret always ejects.
        if sub.is_empty() || particles == 0 && *flip != 0. {
            continue;
        }
        let speed = shell_velocity(
            *rot,
            *flip,
            [
                random(&mut effects.seed) * 30. - 15.,
                random(&mut effects.seed) * 30. - 15.,
            ],
        );
        effects.shells.push(Shell {
            pos: *pos,
            speed,
            hit_count: 0,
            sub,
            frame: 0,
        });
    }
    let solid = |p: Point| world.mask.solid(p.x, p.y);
    let floor = world.mask.height as f64 + 200.;
    effects.shells.retain_mut(|s| {
        s.pos.x += s.speed.x;
        s.pos.y += s.speed.y;
        s.speed.y += 1.;
        if s.hit_count == 0 {
            if solid(s.pos) {
                s.hit_count = 1;
                s.speed.x *= 0.6;
                s.speed.y = s.speed.y * -0.3 - 5.;
            }
        } else {
            if solid(s.pos) {
                s.speed.y *= -0.6;
            }
            s.hit_count += 1;
        }
        s.hit_count <= 20 && s.pos.y < floor
    });
}

/// Game.lineCont strokes for this tick: (from, to, width, rgb, alpha).
type Line = (Point, Point, f64, u32, f64);
fn line_art(world: &World) -> Vec<Line> {
    let mut lines = Vec::new();
    // Status.as:717-776: firebeam / icebeam column above the victim.
    for u in &world.units {
        let Some((fire, v)) = u.status.beam() else {
            continue;
        };
        let (thin, thick) = if fire {
            (0xff0000, 0xff9900)
        } else {
            (0x3399ff, 0x66ffff)
        };
        let style = match v {
            2 => Some((15., thick, 1.)),
            1 => Some((7., thick, 1.)),
            0 => Some((4., thick, 1.)),
            // Flash clamps thickness to a hairline and alpha to [0, 1].
            31.. => Some((
                ((1. - v as f64 / 60.) * 2.).max(1.),
                thin,
                1.3 - v as f64 / 60.,
            )),
            _ if world.tick.is_multiple_of(2) => Some((1., thin, 1.)),
            _ => None,
        };
        if let Some((width, rgb, alpha)) = style.filter(|s| s.2 > 0.) {
            let from = Point::new(u.pos.x, u.pos.y - 50.);
            lines.push((
                from,
                Point::new(u.pos.x, u.pos.y - 600.),
                width,
                rgb,
                alpha.min(1.),
            ));
        }
    }
    // Killstreak_Turret.as:147-150: 1px red laser to the eased aim point.
    for t in world.turrets.iter().filter(|t| t.has_target()) {
        lines.push((
            Point::new(t.pos.x, t.pos.y - 40.),
            t.laser,
            1.,
            0xff0000,
            0.5,
        ));
    }
    for effect in &world.ray_effects {
        let first = effect.first.iter().map(|path| (path, 1.));
        let aged = effect.paths.iter().map(|path| (path, effect.alpha));
        for (path, fade) in first.chain(aged) {
            for pair in path.points.windows(2).filter(|pair| pair[0] != pair[1]) {
                let alpha = (path.opacity * fade).clamp(0., 1.);
                lines.push((pair[0], pair[1], path.width, path.color, alpha));
            }
        }
    }
    lines
}

fn status_bursts(world: &World) -> Vec<Burst> {
    let mut bursts = Vec::new();
    for (i, u) in world.units.iter().enumerate() {
        if u.dead || u.status.invisibility >= 0.7 {
            continue;
        }
        let status = u.status_visual.as_ref().unwrap_or(&u.status);
        // A separate deterministic visual stream never changes gameplay RNG.
        let fc = u
            .status_visual
            .as_ref()
            .map_or(world.tick, |_| u.status_frame);
        let mut seed = world
            .tick
            .wrapping_mul(6364136223846793005)
            .wrapping_add(i as u64 * 1447)
            .wrapping_add(1);
        let mut push = |id: &str, height: u64| {
            let x = u.pos.x + random(&mut seed) * 20. - 10.;
            let y = u.pos.y - 10. - random(&mut seed) * height as f64;
            bursts.push(Burst {
                id: id.into(),
                pos: Point::new(x, y),
                start: world.tick,
                pose: 0,
            });
        };
        // Status.EnterFrame: elemental emitters run each source frame, blinking
        // only in the final ten ticks; boosted stats emit every third frame.
        if status.fire > 10 || status.fire % 2 == 1 {
            push("flame", 45);
        }
        if status.acid > 10 || status.acid % 2 == 1 {
            push("bubble", 45);
        }
        if fc.is_multiple_of(3) {
            if status.crit_boost > 0 {
                push("critBoost", 35);
            }
            if status.aim_boost > 0 {
                push("aimBoost", 35);
            }
            if status.regen_boost > 0 {
                push("healthRegen", 35);
            }
        }
        // Status.sCritBoost2 is Inspire's weaker team boost: particles only.
        if status.inspire_boost > 0 && fc.is_multiple_of(5) {
            push("critBoost", 35);
        }
        // Status.as:1052-1078: passive regeneration sparkles (regen2 every
        // 3 frames, normal every 9, none with regen0).
        if status.regen_boost == 0 && u.regen_delay == 0 && u.hp < u.hp_max {
            let every = if u.hero.has("regen2") {
                Some(3)
            } else if u.hero.has("regen0") {
                None
            } else {
                Some(9)
            };
            if every.is_some_and(|n| fc.is_multiple_of(n)) {
                push("healthRegen", 35);
            }
        }
    }
    bursts
}
#[derive(Resource)]
pub struct Effects {
    art: HashMap<String, Art>,
    turrets: HashMap<String, TurretArt>,
    bursts: Vec<Burst>,
    /// bitscreen.paint images valid for the current tick only.
    paints: Vec<Paint>,
    last_tick: u64,
    match_id: String,
    ambient: ambient::Ambient,
    animation_lengths: HashMap<(String, String), usize>,
    weapon_effects: HashMap<String, WeaponEffects>,
    combat_evidence: CombatEvidence,
    shells: Vec<Shell>,
    final_tracers: Vec<sfh_core::Tracer>,
    /// Cosmetic Math.random stand-in; never touches the simulation RNG.
    seed: u64,
}
/// Cumulative native smoke-test evidence, counted while consuming fixed ticks.
#[derive(Clone, Copy, Debug, Default)]
pub struct CombatEvidence {
    pub muzzle_bursts: u64,
    pub surface_impacts: u64,
    pub blood_bursts: u64,
    pub spark_bursts: u64,
}
#[derive(Component)]
pub struct FxArt;
impl Effects {
    pub fn visible_headshot(&self, camera: Point) -> bool {
        self.bursts.iter().any(|burst| {
            burst.id == "headshot"
                && (60.0..740.0).contains(&(burst.pos.x - camera.x))
                && (90.0..490.0).contains(&(burst.pos.y - camera.y))
        })
    }
    pub fn load(
        root: &std::path::Path,
        assets: &AssetServer,
        layouts: &mut Assets<TextureAtlasLayout>,
    ) -> Self {
        let mut catalog: Catalog = read_json(root.join("derived/scripts/effects.json"));
        let feedback: Catalog = read_json(root.join("derived/scripts/hud_feedback.json"));
        catalog.effects.extend(feedback.effects);
        let weapon_effects = catalog
            .weapon_effects
            .into_iter()
            .map(|effect| (effect.id.clone(), effect))
            .collect();
        let art: HashMap<String, Art> = catalog
            .effects
            .into_iter()
            .map(|definition| {
                let image = if buff_bitmap(&definition.id) || projectile_bitmap(&definition.id) {
                    assets
                        .load_builder()
                        .with_settings(|settings: &mut bevy::image::ImageLoaderSettings| {
                            settings.sampler = bevy::image::ImageSampler::nearest();
                        })
                        .load(definition.atlas.clone())
                } else {
                    assets.load(definition.atlas.clone())
                };
                let layout = layouts.add(TextureAtlasLayout::from_grid(
                    UVec2::new(definition.cell_width, definition.cell_height),
                    definition.columns,
                    definition.rows,
                    None,
                    None,
                ));
                (
                    definition.id.clone(),
                    Art {
                        definition,
                        image,
                        layout,
                    },
                )
            })
            .collect();
        let turrets = catalog
            .turrets
            .into_iter()
            .map(|definition| {
                let base = assets.load(definition.base.texture.clone());
                let head = assets.load(definition.head.texture.clone());
                let fire = definition
                    .fire
                    .iter()
                    .map(|part| assets.load(part.texture.clone()))
                    .collect();
                (
                    definition.id.clone(),
                    TurretArt {
                        definition,
                        base,
                        head,
                        fire,
                    },
                )
            })
            .collect();
        let animation_lengths = art
            .iter()
            .flat_map(|(id, art)| {
                let mut lengths = vec![((id.clone(), "idle".into()), art.definition.frames.len())];
                lengths.extend(
                    art.definition
                        .animations
                        .iter()
                        .map(|(name, clip)| ((id.clone(), name.clone()), clip.frames.len())),
                );
                lengths
            })
            .collect();
        Self {
            art,
            turrets,
            bursts: Vec::new(),
            paints: Vec::new(),
            last_tick: u64::MAX,
            match_id: String::new(),
            ambient: ambient::Ambient::load(root),
            animation_lengths,
            weapon_effects,
            combat_evidence: CombatEvidence::default(),
            shells: Vec::new(),
            final_tracers: Vec::new(),
            seed: 0x9e37_79b9_7f4a_7c15,
        }
    }
    pub fn combat_evidence(&self) -> CombatEvidence {
        self.combat_evidence
    }
    pub(super) fn take_final_tracers(&mut self) -> Vec<sfh_core::Tracer> {
        std::mem::take(&mut self.final_tracers)
    }
    /// BH.setup caches `rotations` copies of a clip, 360/rotations apart.
    fn pose_angle(&self, id: &str, pose: u32) -> f32 {
        let rotations = self.art.get(id).map_or(0, |a| a.definition.rotations);
        if rotations < 2 {
            return 0.;
        }
        (pose % rotations) as f32 * std::f32::consts::TAU / rotations as f32
    }
    fn sprite(
        &self,
        commands: &mut Commands,
        id: &str,
        pos: Point,
        tick: u64,
        angle: f32,
        camera: Point,
        z: f32,
    ) {
        self.sprite_animation(commands, id, "idle", pos, tick as usize, angle, camera, z);
    }
    fn sprite_animation(
        &self,
        commands: &mut Commands,
        id: &str,
        animation: &str,
        pos: Point,
        source_frame: usize,
        angle: f32,
        camera: Point,
        z: f32,
    ) {
        let Some(art) = self.art.get(id) else {
            return;
        };
        let d = &art.definition;
        let frames = d
            .animations
            .get(animation)
            .map(|clip| clip.frames.as_slice())
            .unwrap_or(&d.frames);
        if frames.is_empty() {
            return;
        }
        let frame = frames[source_frame % frames.len()];
        // BH.setup rotates MC about its own registration, then BitScreen
        // centres the unrotated bitmap (the pivot) on the position.
        let registration = d.source_matrix.map_or(Vec2::from(d.pivot), |m| {
            Vec2::new(d.canvas_offset[0] + m[4], d.canvas_offset[1] + m[5])
        });
        let offset = Vec2::new(d.cell_width as f32, d.cell_height as f32) * 0.5 - registration;
        let (sin, cos) = angle.sin_cos();
        let position = Vec2::new(
            (pos.x - camera.x) as f32 + registration.x - d.pivot[0] + offset.x * cos
                - offset.y * sin,
            (pos.y - camera.y) as f32 + registration.y - d.pivot[1]
                + offset.x * sin
                + offset.y * cos,
        );
        let position = if buff_bitmap(id) || projectile_bitmap(id) {
            // BitScreen.copyPixels places the bitmap on the source pixel grid.
            let half_size = Vec2::new(d.cell_width as f32, d.cell_height as f32) * 0.5;
            (position - half_size).trunc() + half_size
        } else {
            position
        };
        let mut t = xy(position.x, position.y, z);
        t.rotation = Quat::from_rotation_z(-angle);
        commands.spawn((
            Sprite::from_atlas_image(
                art.image.clone(),
                TextureAtlas {
                    layout: art.layout.clone(),
                    index: frame,
                },
            ),
            t,
            FxArt,
        ));
    }
}
/// Consume every simulation frame before the next FixedUpdate clears events.
/// Drawing in Update alone loses shots when a render frame runs several ticks.
pub fn collect(
    mut effects: ResMut<Effects>,
    game: Res<Match>,
    menu: Res<Frontend>,
    save: Res<SaveGame>,
) {
    if !game.arena_visible() {
        effects.bursts.clear();
        effects.paints.clear();
        effects.shells.clear();
        effects.final_tracers.clear();
        effects.last_tick = u64::MAX;
        effects.match_id.clear();
        effects.ambient.clear();
        return;
    }
    if effects.last_tick == game.world.tick && effects.match_id == game.match_id {
        return;
    }
    if game.world.tick < effects.last_tick || effects.match_id != game.match_id {
        effects.bursts.clear();
        effects.shells.clear();
        effects.combat_evidence = CombatEvidence::default();
    }
    let particles = save.0.profile.settings.graph_particles;
    let kept = effects.bursts.len();
    step_shells(&mut effects, &game.world, particles);
    effects.last_tick = game.world.tick;
    effects.match_id = game.match_id.clone();
    if game.screen == Screen::Results && game.end_ticks == 0 {
        effects.final_tracers = game.world.tracers.clone();
    }
    effects.paints = status_paints(&game.world);
    effects
        .paints
        .extend(projectile_paints(&game.world, particles));
    let visible_at_spawn = |burst: &Burst| {
        !(buff_bitmap(&burst.id) || projectile_bitmap(&burst.id))
            || ((-80. ..=880.).contains(&(burst.pos.x - game.camera.x))
                && (-80. ..=680.).contains(&(burst.pos.y - game.camera.y)))
    };
    effects.bursts.extend(
        event_bursts(&game.world)
            .into_iter()
            .filter(visible_at_spawn),
    );
    effects.bursts.extend(
        trail_bursts(&game.world, particles)
            .into_iter()
            .filter(visible_at_spawn),
    );
    // Unit.displayExp: "+" then one or two digits, 8px apart, 55-60px up.
    let tick = game.world.tick;
    for (pos, amount) in &game.exp_popups {
        let (x, y) = (pos.x - 8., pos.y - 57.);
        let mut glyphs = vec![11];
        if *amount < 10 {
            glyphs.push(amount + 1);
        } else {
            glyphs.extend([(amount / 10).min(9) + 1, amount % 10 + 1]);
        }
        for (i, glyph) in glyphs.into_iter().enumerate() {
            effects.bursts.push(Burst {
                id: format!("exp_{glyph}"),
                pos: Point::new(x + i as f64 * 8., y),
                start: tick,
                pose: 0,
            });
        }
    }
    effects.bursts.extend(
        status_bursts(&game.world)
            .into_iter()
            .filter(visible_at_spawn),
    );
    let combat = combat_bursts(
        &game.world,
        &effects.weapon_effects,
        save.0.profile.settings.blood,
        save.0.profile.settings.graph_particles,
    );
    let muzzle_bursts = game
        .world
        .events
        .iter()
        .filter(|event| {
            matches!(event, Event::Muzzle { weapon, .. }
            if effects.weapon_effects.get(*weapon).is_some_and(|e| !e.shoot.is_empty()))
        })
        .count() as u64;
    let surface_impacts = game.world.events.iter().filter(|event| {
        matches!(event, Event::BulletImpact { weapon, target, .. }
            if matches!(target, sfh_core::BulletImpactTarget::Wall { .. } | sfh_core::BulletImpactTarget::Turret)
                && effects.weapon_effects.get(*weapon).is_some_and(|e| !e.hit.is_empty()))
    }).count() as u64;
    effects.combat_evidence.muzzle_bursts += muzzle_bursts;
    effects.combat_evidence.surface_impacts += surface_impacts;
    effects.combat_evidence.blood_bursts +=
        combat.iter().filter(|b| b.id == "bloodmist").count() as u64;
    effects.combat_evidence.spark_bursts += combat
        .iter()
        .filter(|b| b.id.starts_with("bulletspark"))
        .count() as u64;
    effects.bursts.extend(combat);
    // Effect picks irand(0, rotAmt - 1) in its constructor.
    let Effects { bursts, seed, .. } = &mut *effects;
    for burst in &mut bursts[kept..] {
        burst.pose = (random(seed) * 6.) as u32;
    }
    let tick = game.world.tick;
    let lengths = effects.animation_lengths.clone();
    effects.bursts.retain(|b| {
        tick.saturating_sub(b.start)
            < if let Some((life, _)) = text_motion(&b.id) {
                life
            } else {
                lengths
                    .get(&(b.id.clone(), "idle".into()))
                    .copied()
                    .unwrap_or(1) as u64
            }
    });
    effects.ambient.advance(&game, menu.map_id(), &lengths);
    unit_cosmetics(&mut effects, &game.world);
}

pub fn present(
    mut commands: Commands,
    effects: Res<Effects>,
    game: Res<Match>,
    entities: Query<Entity, With<FxArt>>,
    mut rendered: Local<Option<(u64, String, Point)>>,
) {
    if !game.arena_visible() {
        for entity in &entities {
            commands.entity(entity).despawn();
        }
        *rendered = None;
        return;
    }
    // Camera motion can occur between fixed ticks (pause/shake); reproject
    // retained effects when it changes instead of leaving them behind.
    let key = (game.world.tick, game.match_id.clone(), game.camera);
    if rendered.as_ref() == Some(&key) {
        return;
    }
    *rendered = Some(key);
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    let tick = game.world.tick;
    for (i, particle) in effects.ambient.particles.iter().enumerate() {
        effects.sprite_animation(
            &mut commands,
            &particle.effect,
            &particle.animation,
            particle.pos,
            particle.render_frame,
            0.,
            game.camera,
            20. + i as f32 * 0.0001,
        );
    }
    for (i, shell) in effects.shells.iter().enumerate() {
        effects.sprite_animation(
            &mut commands,
            "shell",
            &shell.sub,
            shell.pos,
            shell.frame,
            0.,
            game.camera,
            21. + i as f32 * 0.0001,
        );
    }
    for (i, (id, pos, frame, pose)) in effects.paints.iter().enumerate() {
        effects.sprite(
            &mut commands,
            id,
            *pos,
            *frame,
            effects.pose_angle(id, *pose),
            game.camera,
            23. + i as f32 * 0.0001,
        );
    }
    for (i, burst) in effects.bursts.iter().enumerate() {
        effects.sprite(
            &mut commands,
            &burst.id,
            if let Some((_, rise)) = text_motion(&burst.id) {
                Point::new(
                    burst.pos.x,
                    burst.pos.y - (tick - burst.start) as f64 * rise,
                )
            } else {
                burst.pos
            },
            // bigText art is a single held frame.
            if text_motion(&burst.id).is_some() {
                0
            } else {
                tick - burst.start
            },
            effects.pose_angle(&burst.id, burst.pose),
            game.camera,
            if text_motion(&burst.id).is_some() {
                60.
            } else {
                24.
            } + i as f32 * 0.0001,
        );
    }
    for (i, turret) in game.world.turrets.iter().enumerate() {
        let id = if turret.rocket { "sentry" } else { "turret" };
        let Some(art) = effects.turrets.get(id) else {
            continue;
        };
        let d = &art.definition;
        let offset = [
            d.base.width * 0.5 - d.base.pivot[0],
            d.base.height * 0.5 - d.base.pivot[1],
        ];
        commands.spawn((
            Sprite::from_image(art.base.clone()),
            xy(
                (turret.pos.x - game.camera.x) as f32 + offset[0],
                (turret.pos.y - game.camera.y) as f32 + offset[1],
                8. + i as f32 * 0.0001,
            ),
            FxArt,
        ));
        // Killstreak_Turret: MC.head.rotation follows the simulated rot.
        let angle = turret.rot as f32;
        let (sin, cos) = angle.sin_cos();
        let (head, image) = turret
            .shot_tick
            .and_then(|shot| {
                let frame = tick.saturating_sub(shot) as usize;
                d.fire.get(frame).zip(art.fire.get(frame))
            })
            .unwrap_or((&d.head, &art.head));
        let offset = [
            head.width * 0.5 - head.pivot[0],
            head.height * 0.5 - head.pivot[1],
        ];
        let mut transform = xy(
            (turret.pos.x - game.camera.x) as f32 + d.head_anchor[0] + offset[0] * cos
                - offset[1] * sin,
            (turret.pos.y - game.camera.y) as f32
                + d.head_anchor[1]
                + offset[0] * sin
                + offset[1] * cos,
            9. + i as f32 * 0.0001,
        );
        transform.rotation = Quat::from_rotation_z(-angle - std::f32::consts::FRAC_PI_2);
        commands.spawn((Sprite::from_image(image.clone()), transform, FxArt));
    }
    // Game.lineCont belongs to arena.midCont, below the front scenery
    // (map_decor) and the BitScreen bitmap.
    let mut ray_layer = 19.6;
    for (a, b, width, rgb, alpha) in line_art(&game.world) {
        let dx = (b.x - a.x) as f32;
        let dy = (b.y - a.y) as f32;
        let mut transform = xy(
            ((a.x + b.x) * 0.5 - game.camera.x) as f32,
            ((a.y + b.y) * 0.5 - game.camera.y) as f32,
            ray_layer,
        );
        ray_layer += 0.0001;
        transform.rotation = Quat::from_rotation_z(-dy.atan2(dx));
        commands.spawn((
            Sprite::from_color(
                color(
                    ((rgb >> 16) & 255) as f32 / 255.,
                    ((rgb >> 8) & 255) as f32 / 255.,
                    (rgb & 255) as f32 / 255.,
                )
                .with_alpha(alpha as f32),
                Vec2::new(dx.hypot(dy), width as f32),
            ),
            transform,
            FxArt,
        ));
    }
}
