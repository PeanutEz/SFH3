//! Run real extracted Factory data through the headless gameplay core.
use crate::arena;
use serde_json::json;
use sfh_core::{Event, Input, Vec2};
use std::{error::Error, path::PathBuf};

pub fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(args.first().map(String::as_str).unwrap_or("assets"));
    let ticks: u64 = args
        .get(1)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(18_000);
    let factory = arena::load(&root, Some("factory"))?.remove(0);
    let mut world = factory.world();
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
