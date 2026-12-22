//! Bots-only integration audit over original map masks and objective nodes.
use crate::arena;
use serde_json::json;
use sfh_core::{ClassId, Event, GameMode, HeroConfig, MatchConfig};
use std::{error::Error, path::PathBuf};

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
    let catalog = arena::read_json(&root.join("derived/scripts/maps.json"))?;
    let source_timings = if use_source_roster {
        arena::weapon_timings(&root)?
    } else {
        Vec::new()
    };
    let mut results = Vec::new();
    for arena in arena::load(&root, map_filter)? {
        let (map, entry, mask) = (&arena.manifest, &arena.entry, &arena.mask);
        let embedded_spawns = arena
            .spawns
            .iter()
            .enumerate()
            .filter(|(_, p)| mask.solid(p.x, p.y - 30.))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        for mode in GameMode::ALL
            .into_iter()
            .filter(|mode| filter.is_none_or(|id| id == mode.id()))
        {
            let mut world = arena.world();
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
            results.push(json!({"map":map["id"],"mode":mode.id(),"source_frame":map["source"]["frame"],"manifest_sha256":entry["manifest_sha256"],"mask_sha256":entry["mask_sha256"],"status":status,"ticks":world.tick,"finite_positions":finite,"finished":world.finished,"outcome":format!("{:?}",world.outcome),"scores":world.scores,"shots":shots,"hits":hits,"deaths":death_events,"respawns":respawns,"captures":captures,"flag_carried_ticks":carried_ticks,"pickup_nodes":arena.pickups.len(),"pickups_taken":pickups_taken,"embedded_source_spawn_indices":embedded_spawns,"units":units}));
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
