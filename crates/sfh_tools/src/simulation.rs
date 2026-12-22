//! Run real extracted Factory data through the headless gameplay core.
use serde_json::{Value, json};
use sfh_core::{CollisionMask, Event, Input, Vec2, Waypoint, WaypointAction, World};
use std::{error::Error, path::PathBuf};

fn point(v: &Value) -> Result<Vec2, Box<dyn Error>> {
    Ok(Vec2::new(
        v["x"].as_f64().ok_or("missing node x")?,
        v["y"].as_f64().ok_or("missing node y")?,
    ))
}

pub fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(args.first().map(String::as_str).unwrap_or("assets"));
    let ticks: u64 = args
        .get(1)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(18_000);
    let map: Value =
        serde_json::from_slice(&std::fs::read(root.join("derived/scripts/factory.json"))?)?;
    let image = image::open(root.join(map["mask"].as_str().ok_or("missing mask")?))?.into_rgba8();
    let mask = CollisionMask::new(image.width(), image.height(), image.into_raw());
    let nodes = map["waypoints"].as_array().ok_or("missing waypoints")?;
    let actions = map["actions"].as_array().ok_or("missing actions")?;
    let mut waypoints = Vec::new();
    for node in nodes {
        let id = node["id"].as_str().ok_or("missing waypoint id")?.to_owned();
        let connections = node["connectors"]
            .as_array()
            .ok_or("missing connectors")?
            .iter()
            .map(|c| c.as_str().unwrap_or_default().to_owned())
            .collect();
        let mut assigned_actions = Vec::new();
        for action in actions.iter().filter(|a| {
            a["connectors"]
                .as_array()
                .is_some_and(|cs| cs.iter().any(|c| c.as_str() == Some(&id)))
        }) {
            assigned_actions.push(WaypointAction {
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
            connections,
            actions: assigned_actions,
        });
    }
    let spawns = map["spawns"]
        .as_array()
        .ok_or("missing spawns")?
        .iter()
        .map(point)
        .collect::<Result<Vec<_>, _>>()?;
    let mut world = World::new(mask, spawns, waypoints);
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
    let count = world.units.len();
    let mut min_x = vec![f64::MAX; count];
    let mut max_x = vec![f64::MIN; count];
    let mut shots = 0_u64;
    let mut hits = 0_u64;
    let mut deaths = 0_u64;
    let mut respawns = 0_u64;
    let mut reloads = 0_u64;
    let mut rounds = Vec::new();
    let mut first_game_tick = None;
    for tick in 0..ticks {
        let player = &world.units[0];
        let target = world
            .units
            .iter()
            .filter(|u| !u.dead && u.team != player.team)
            .min_by(|a, b| {
                player
                    .pos
                    .distance(a.pos)
                    .total_cmp(&player.pos.distance(b.pos))
            });
        let mut input = Input::default();
        if let Some(target) = target {
            input.aim = Vec2::new(target.pos.x, target.pos.y - 48.);
            input.fire = true;
            let dx = target.pos.x - player.pos.x;
            input.left = dx < -280.;
            input.right = dx > 280.;
            input.jump = tick % 55 == 0 || (target.pos.y < player.pos.y - 50. && tick % 25 == 0);
        }
        input.reload = player.ammo == 0;
        world.step(input);
        for (index, unit) in world.units.iter().enumerate() {
            if !unit.pos.x.is_finite() || !unit.pos.y.is_finite() {
                return Err(format!("unit {index} has a nonfinite position at tick {tick}").into());
            }
            min_x[index] = min_x[index].min(unit.pos.x);
            max_x[index] = max_x[index].max(unit.pos.x);
        }
        for event in &world.events {
            match event {
                Event::Shot { .. } => shots += 1,
                Event::Hit { .. } => hits += 1,
                Event::Death { .. } => deaths += 1,
                Event::Respawn { .. } => respawns += 1,
                Event::Reload { .. } => reloads += 1,
                _ => {}
            }
        }
        if let Some(winner) = world.winner {
            first_game_tick.get_or_insert(tick + 1);
            rounds.push(json!({"tick":tick+1,"winner":winner,"score":world.scores}));
            world.reset();
            world.set_seed(tick + 17);
        }
    }
    let passed = shots > 0 && hits > 0 && deaths > 0 && respawns > 0 && !rounds.is_empty();
    let report = json!({
        "status": if passed {"pass"} else {"fail"},
        "scenario":"actual Factory mask + original waypoint graph; synthetic player inputs",
        "ticks":ticks,"simulated_seconds":ticks as f64/30.,"units":count,
        "shots":shots,"hits":hits,"deaths":deaths,"respawns":respawns,"reloads":reloads,
        "completed_matches":rounds,"first_match_completed_tick":first_game_tick,
        "horizontal_ranges":(0..count).map(|i| json!({"unit":i,"min":min_x[i],"max":max_x[i]})).collect::<Vec<_>>(),
        "evidence":"Internal integration smoke; does not prove parity with Flash."
    });
    let output = serde_json::to_string_pretty(&report)?;
    if let Some(path) = args.get(2) {
        let path = PathBuf::from(path);
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, &output)?;
    }
    println!("{output}");
    if !passed {
        return Err("Factory integration smoke did not exercise a complete match".into());
    }
    Ok(())
}
