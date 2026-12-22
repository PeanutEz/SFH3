//! Bots-only integration audit over original map masks and objective nodes.
use serde_json::{Value, json};
use sfh_core::{
    ClassId, CollisionMask, Event, GameMode, HeroConfig, MatchConfig, Pickup, PickupKind, Vec2,
    Waypoint, WaypointAction, WeaponId, WeaponTiming, World,
};
use std::{error::Error, path::PathBuf};

fn point(node: &Value) -> Result<Vec2, Box<dyn Error>> {
    Ok(Vec2::new(
        node["x"].as_f64().ok_or("missing x")?,
        node["y"].as_f64().ok_or("missing y")?,
    ))
}

pub fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    run_internal(args, false)
}

pub fn run_source(args: &[String]) -> Result<(), Box<dyn Error>> {
    run_internal(args, true)
}

fn source_roster() -> Vec<HeroConfig> {
    [
        ClassId::Engineer,
        ClassId::Medic,
        ClassId::Juggernaut,
        ClassId::Sniper,
    ]
    .into_iter()
    .enumerate()
    .map(|(index, class)| {
        let mut hero = HeroConfig::for_class(class);
        hero.name = format!("Audit {}", class.name());
        hero.captain = index == 0;
        hero
    })
    .collect()
}

fn run_internal(args: &[String], use_source_roster: bool) -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(args.first().map(String::as_str).unwrap_or("assets"));
    let ticks: u64 = args.get(1).map(|s| s.parse()).transpose()?.unwrap_or(9_000);
    let filter = args.get(3).map(String::as_str);
    let map_filter = args.get(4).map(String::as_str);
    if filter.is_some_and(|id| GameMode::from_id(id).is_none()) {
        return Err("unknown mode id".into());
    }
    let catalog: Value =
        serde_json::from_slice(&std::fs::read(root.join("derived/scripts/maps.json"))?)?;
    let source_timings = if use_source_roster {
        let weapons: Value =
            serde_json::from_slice(&std::fs::read(root.join("derived/scripts/weapons.json"))?)?;
        weapons["weapons"]
            .as_array()
            .ok_or("missing weapons catalog")?
            .iter()
            .map(|gun| {
                let source_id = gun["source_id"].as_str().ok_or("missing source gun id")?;
                Ok(WeaponTiming {
                    weapon: WeaponId::from_name(source_id).ok_or("unknown source gun id")?,
                    fire_ticks: gun["animations"]["fire"]["frames"]
                        .as_array()
                        .map_or(0, |frames| frames.len() as u32),
                    reload_ticks: gun["animations"]["reload"]["frames"]
                        .as_array()
                        .map_or(0, |frames| frames.len() as u32),
                })
            })
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?
    } else {
        Vec::new()
    };
    if map_filter.is_some_and(|id| {
        !catalog["maps"]
            .as_array()
            .is_some_and(|maps| maps.iter().any(|entry| entry["id"].as_str() == Some(id)))
    }) {
        return Err("unknown map id".into());
    }
    let mut results = Vec::new();
    for entry in catalog["maps"].as_array().ok_or("missing catalog maps")? {
        if map_filter.is_some_and(|id| entry["id"].as_str() != Some(id)) {
            continue;
        }
        let map: Value = serde_json::from_slice(&std::fs::read(
            root.join(entry["manifest"].as_str().ok_or("missing manifest")?),
        )?)?;
        let mut waypoints = Vec::new();
        for node in map["waypoints"].as_array().ok_or("missing waypoints")? {
            let id = node["id"].as_str().ok_or("missing waypoint id")?.to_owned();
            let mut actions = Vec::new();
            for action in map["actions"]
                .as_array()
                .ok_or("missing actions")?
                .iter()
                .filter(|a| {
                    a["connectors"]
                        .as_array()
                        .is_some_and(|cs| cs.iter().any(|c| c.as_str() == Some(&id)))
                })
            {
                actions.push(WaypointAction {
                    pos: point(action)?,
                    size: Vec2::new(
                        action["width"].as_f64().unwrap_or(0.),
                        action["height"].as_f64().unwrap_or(0.),
                    ),
                    action: action["action"].as_str().unwrap_or_default().to_owned(),
                });
            }
            waypoints.push(Waypoint {
                id,
                pos: point(node)?,
                connections: node["connectors"]
                    .as_array()
                    .ok_or("missing connectors")?
                    .iter()
                    .map(|c| c.as_str().unwrap_or_default().to_owned())
                    .collect(),
                actions,
            });
        }
        let spawns = map["spawns"]
            .as_array()
            .ok_or("missing spawns")?
            .iter()
            .map(point)
            .collect::<Result<Vec<_>, _>>()?;
        let mut team_spawns: [Vec<Vec2>; 2] = [Vec::new(), Vec::new()];
        for node in map["spawns"].as_array().unwrap() {
            if let Some(team @ 1..=2) = node["team"].as_u64() {
                team_spawns[team as usize - 1].push(point(node)?);
            }
        }
        let mut flags = [Vec2::default(); 2];
        for node in map["ctf_flags"].as_array().ok_or("missing flags")? {
            let team = node["team"].as_u64().ok_or("missing flag team")?;
            if (1..=2).contains(&team) {
                flags[team as usize - 1] = point(node)?;
            }
        }
        let holdpoints = map["holdpoints"]
            .as_array()
            .ok_or("missing holdpoints")?
            .iter()
            .map(point)
            .collect::<Result<Vec<_>, _>>()?;
        let mut pickups = Vec::new();
        for node in map["pickups"].as_array().ok_or("missing pickups")? {
            let kind = PickupKind::from_id(node["kind"].as_str().ok_or("missing pickup kind")?)
                .ok_or("unknown source pickup")?;
            let respawn_ticks = node["respawn_seconds"]
                .as_u64()
                .ok_or("missing pickup respawn")? as u32
                * 30;
            pickups.push(Pickup::new(point(node)?, kind, respawn_ticks));
        }
        let image =
            image::open(root.join(map["mask"].as_str().ok_or("missing mask")?))?.into_rgba8();
        let mask = CollisionMask::new(image.width(), image.height(), image.into_raw());
        let embedded_spawns = spawns
            .iter()
            .enumerate()
            .filter(|(_, p)| mask.solid(p.x, p.y - 30.))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        for mode in GameMode::ALL
            .into_iter()
            .filter(|mode| filter.is_none_or(|id| id == mode.id()))
        {
            let mut world = World::new(mask.clone(), spawns.clone(), waypoints.clone());
            world.set_spawn_waypoints(
                map["spawns"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|node| {
                        Ok((
                            point(node)?,
                            node["id"]
                                .as_str()
                                .ok_or("missing spawn waypoint id")?
                                .to_owned(),
                        ))
                    })
                    .collect::<Result<Vec<_>, Box<dyn Error>>>()?,
            );
            world.set_objectives(flags, holdpoints.clone());
            world.set_team_spawns(team_spawns.clone());
            world.set_pickups(pickups.clone());
            world.configure(MatchConfig {
                mode,
                score_limit: mode.default_score(),
                time_limit_ticks: Some(ticks),
                team_size: 2,
                enemy_team_size: 2,
                heroes: if use_source_roster {
                    source_roster()
                } else {
                    Vec::new()
                },
                weapon_timings: source_timings.clone(),
                ..Default::default()
            });
            world.set_seed(0x5f_13);
            world.reset();
            let count = world.units.len();
            let mut min_x = vec![f64::MAX; count];
            let mut max_x = vec![f64::MIN; count];
            let mut last_moved = vec![0; count];
            let mut last_positions = world.units.iter().map(|u| u.pos).collect::<Vec<_>>();
            let (mut shots, mut hits, mut death_events, mut respawns) =
                (0_u64, 0_u64, 0_u64, 0_u64);
            let mut finite = true;
            let mut carried_ticks = 0_u64;
            let mut pickups_taken = 0_u64;
            for _ in 0..ticks {
                world.step_bots();
                for (i, unit) in world.units.iter().enumerate() {
                    finite &= unit.pos.x.is_finite() && unit.pos.y.is_finite();
                    min_x[i] = min_x[i].min(unit.pos.x);
                    max_x[i] = max_x[i].max(unit.pos.x);
                    if unit.pos.distance(last_positions[i]) > 8. {
                        last_positions[i] = unit.pos;
                        last_moved[i] = world.tick;
                    }
                }
                carried_ticks += u64::from(world.flags.iter().any(|flag| flag.carrier.is_some()));
                for event in &world.events {
                    match event {
                        Event::Shot { .. } => shots += 1,
                        Event::Hit { .. } => hits += 1,
                        Event::Death { .. } => death_events += 1,
                        Event::Respawn { .. } => respawns += 1,
                        Event::Pickup { .. } => pickups_taken += 1,
                        _ => {}
                    }
                }
                if world.finished || !finite {
                    break;
                }
            }
            let units = world.units.iter().enumerate().map(|(i, unit)| {
                let nearest = world.waypoints.iter().min_by(|a, b| a.pos.distance(unit.pos).total_cmp(&b.pos.distance(unit.pos)));
                json!({"id":i,"team":unit.team,"x":unit.pos.x,"y":unit.pos.y,"dead":unit.dead,"score":unit.score,"kills":unit.kills,"deaths":unit.deaths,"suicides":unit.suicides,"betrayals":unit.betrayals,"captures":unit.captures,"horizontal_range":max_x[i]-min_x[i],"ticks_since_moved":world.tick-last_moved[i],"nearest_waypoint":nearest.map(|w|w.id.as_str()),"nearest_waypoint_distance":nearest.map(|w|w.pos.distance(unit.pos))})
            }).collect::<Vec<_>>();
            let captures = world.units.iter().map(|u| u.captures).sum::<u32>();
            let stalled = units
                .iter()
                .any(|u| u["ticks_since_moved"].as_u64().unwrap_or(0) > 900);
            let objective_activity = match mode {
                GameMode::CaptureTheFlag => captures > 0,
                GameMode::Domination => world.scores.iter().any(|score| *score > 0),
                _ => death_events > 0,
            };
            let status = if finite && shots > 0 && objective_activity && !stalled {
                "pass"
            } else {
                "review"
            };
            eprintln!(
                "audit {} {}: {} ticks={} shots={} deaths={} captures={} score={:?}",
                map["id"].as_str().unwrap_or("?"),
                mode.id(),
                status,
                world.tick,
                shots,
                death_events,
                captures,
                world.scores
            );
            results.push(json!({"map":map["id"],"mode":mode.id(),"source_frame":map["source"]["frame"],"manifest_sha256":entry["manifest_sha256"],"mask_sha256":entry["mask_sha256"],"status":status,"ticks":world.tick,"finite_positions":finite,"finished":world.finished,"outcome":format!("{:?}",world.outcome),"scores":world.scores,"shots":shots,"hits":hits,"deaths":death_events,"respawns":respawns,"captures":captures,"flag_carried_ticks":carried_ticks,"pickup_nodes":pickups.len(),"pickups_taken":pickups_taken,"embedded_source_spawn_indices":embedded_spawns,"units":units}));
        }
    }
    let reviews = results.iter().filter(|row| row["status"] != "pass").count();
    let heroes = if use_source_roster {
        source_roster().iter().map(|hero| json!({"class":hero.class.id(),"level":hero.level,"status":hero.status,"captain":hero.captain,"primary":hero.primary.name(),"secondary":hero.secondary.name(),"primary_level":hero.primary_level,"secondary_level":hero.secondary_level,"primary_rarity":hero.primary_rarity,"secondary_rarity":hero.secondary_rarity,"trait":hero.trait_id,"streak":hero.streak})).collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let report = json!({"status":if reviews==0 {"pass"} else {"review"},"scenarios":results.len(),"review_scenarios":reviews,"source_hashes":catalog["source_hashes"],"seed":0x5f_13,"team_size":2,"enemy_team_size":2,"roster_type":if use_source_roster {"source_classes"} else {"compatibility"},"heroes":heroes,"weapon_timing_entries":source_timings.len(),"weapon_timing_source":if use_source_roster {"derived/scripts/weapons.json"} else {"compatibility defaults"},"evidence":"Deterministic bots-only source-mask integration audit. Timeout completion is not objective success; review marks no objective activity or stationary units. Does not certify Flash parity.","results":results});
    let output = serde_json::to_string_pretty(&report)?;
    if let Some(path) = args.get(2) {
        let path = PathBuf::from(path);
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, output)?;
    } else {
        println!("{output}");
    }
    Ok(())
}
