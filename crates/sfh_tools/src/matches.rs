//! Bot-against-bot matches: `matches` plays a batch, `replay` repeats one seed.
use crate::arena::{self, Arena};
use serde_json::{Value, json};
use sfh_core::{
    ClassId, Event, GameMode, HeroConfig, MatchConfig, MatchOutcome, WeaponTiming, World,
    match_seed,
};
use std::{
    error::Error,
    path::PathBuf,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

/// Same countdown as the app (main.rs START_DELAY_TICKS).
const START_DELAY_TICKS: u64 = 61;

struct Options {
    root: PathBuf,
    games: usize,
    seed: u64,
    mode: Option<GameMode>,
    map: Option<String>,
    size: usize,
    levels: [u32; 2],
    ticks: u64,
    threads: usize,
    report: Option<PathBuf>,
    swap: bool,
}

pub const USAGE: &str = "sfh_tools matches assets-directory [--games N] [--seed N] [--mode ID] [--map ID] [--size N] [--levels A,B] [--ticks N] [--threads N] [--report FILE]\n       sfh_tools replay assets-directory --map ID --mode ID --seed N [--size N] [--levels A,B] [--ticks N] [--swap]";

fn parse(args: &[String]) -> Result<Options, Box<dyn Error>> {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut options = Options {
        root: "assets".into(),
        games: 182,
        seed: 1,
        mode: None,
        map: None,
        size: 5,
        levels: [10, 10],
        ticks: 30_000,
        threads: (cores / 2).clamp(1, 6),
        report: None,
        swap: false,
    };
    let mut args = args.iter();
    while let Some(name) = args.next() {
        if !name.starts_with("--") {
            options.root = name.into();
            continue;
        }
        if name == "--swap" {
            options.swap = true;
            continue;
        }
        let value = args.next().ok_or(format!("{name} needs a value"))?;
        match name.as_str() {
            "--games" => options.games = value.parse()?,
            "--seed" => options.seed = value.parse()?,
            "--mode" => {
                options.mode = Some(GameMode::from_id(value).ok_or("unknown mode id")?);
            }
            "--map" => options.map = Some(value.clone()),
            "--size" => options.size = value.parse::<usize>()?.clamp(1, 5),
            "--levels" => {
                let (a, b) = value.split_once(',').ok_or("--levels needs A,B")?;
                options.levels = [a.parse()?, b.parse()?];
            }
            "--ticks" => options.ticks = value.parse::<u64>()?.max(1),
            "--threads" => options.threads = value.parse::<usize>()?.clamp(1, cores),
            "--report" => options.report = Some(value.into()),
            _ => return Err(format!("unknown option {name}\nusage: {USAGE}").into()),
        }
    }
    Ok(options)
}

/// One repeatable match. `swap` puts the level B squad on side 1.
#[derive(Clone, Copy)]
struct Setup {
    mode: GameMode,
    seed: u64,
    size: usize,
    levels: [u32; 2],
    swap: bool,
}

struct Outcome {
    arena: usize,
    setup: Setup,
    ticks: u64,
    finished: bool,
    /// Side of the winner; None for a draw or an unfinished match.
    side: Option<usize>,
    scores: [i32; 2],
    seconds: f64,
    worst_tick: f64,
    hash: u64,
    broken: Option<String>,
}

fn hero(slot: usize, level: u32) -> HeroConfig {
    let mut hero = HeroConfig::for_class(ClassId::ALL[slot % ClassId::ALL.len()]);
    hero.level = level;
    hero.primary_level = level;
    hero.secondary_level = level;
    hero
}

fn world(arena: &Arena, timings: &[WeaponTiming], setup: Setup, ticks: u64) -> World {
    let [a, b] = setup.levels;
    let sides = if setup.swap { [b, a] } else { [a, b] };
    let mut world = arena.world();
    world.configure(MatchConfig {
        mode: setup.mode,
        score_limit: setup.mode.default_score(),
        team_size: setup.size,
        enemy_team_size: setup.size,
        // Different classes meet, but both sides field the same line-up.
        heroes: sides
            .iter()
            .flat_map(|&level| {
                (0..setup.size).map(move |slot| hero(slot + setup.seed as usize, level))
            })
            .collect(),
        weapon_timings: timings.to_vec(),
        start_delay_ticks: START_DELAY_TICKS,
        time_limit_ticks: Some(ticks),
        seed: Some(match_seed(setup.seed, 1)),
        bots_only: true,
        ..MatchConfig::default()
    });
    world
}

/// States no match may ever reach.
fn check(world: &World) -> Result<(), String> {
    for (i, u) in world.units.iter().enumerate() {
        if ![u.pos.x, u.pos.y, u.vel.x, u.vel.y, u.aim.x, u.aim.y]
            .iter()
            .all(|v| v.is_finite())
        {
            return Err(format!("unit {i} is not at a finite position"));
        }
        if !(0. ..=u.hp_max).contains(&u.hp) || !(0. ..=u.armor_max).contains(&u.armor) {
            return Err(format!("unit {i} has hp {} and armor {}", u.hp, u.armor));
        }
        if u.dead != (u.hp <= 0.) {
            return Err(format!("unit {i} is dead={} with hp {}", u.dead, u.hp));
        }
    }
    for flag in &world.flags {
        if let Some(unit) = flag.carrier
            && (world.units[unit].dead || world.units[unit].team == flag.team)
        {
            return Err(format!("unit {unit} cannot carry flag {}", flag.team));
        }
    }
    Ok(())
}

fn hash(world: &World) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut add = |value: u64| hash = (hash ^ value).wrapping_mul(0x0100_0000_01b3);
    add(world.tick);
    for u in &world.units {
        for value in [u.pos.x, u.pos.y, u.hp, u.armor, u.aim.x, u.aim.y] {
            add(value.to_bits());
        }
        add(u.score as u64);
        add(u64::from(u.kills) << 32 | u64::from(u.deaths));
    }
    hash
}

/// True when the time limit, not the score, ended the match.
fn timed_out(world: &World, ticks: u64) -> bool {
    let limit = world.score_limit as i32;
    let reached = if world.config.mode.is_team() {
        (0..2).any(|team| world.team_score(team) >= limit)
    } else {
        world.units.iter().any(|u| u.score >= limit)
    };
    !reached && world.tick >= ticks
}

fn play(
    arena: (usize, &Arena),
    timings: &[WeaponTiming],
    setup: Setup,
    ticks: u64,
    mut watch: impl FnMut(&World),
) -> Outcome {
    let start = Instant::now();
    let mut world = world(arena.1, timings, setup, ticks);
    let mut worst_tick = 0_f64;
    let mut broken = None;
    while !world.finished && broken.is_none() {
        let tick = Instant::now();
        world.step_bots();
        worst_tick = worst_tick.max(tick.elapsed().as_secs_f64());
        broken = check(&world).err();
        watch(&world);
    }
    let finished = world.finished && !timed_out(&world, ticks);
    Outcome {
        arena: arena.0,
        setup,
        ticks: world.tick,
        finished,
        side: match world.outcome {
            _ if !finished => None,
            MatchOutcome::Winner {
                unit: Some(unit), ..
            } => Some(usize::from(unit >= setup.size)),
            MatchOutcome::Winner { team, .. } => Some(team),
            _ => None,
        },
        scores: [world.team_score(0), world.team_score(1)],
        seconds: start.elapsed().as_secs_f64(),
        worst_tick,
        hash: hash(&world),
        broken,
    }
}

/// Wilson score interval at 95%.
fn interval(wins: usize, games: usize) -> [f64; 2] {
    if games == 0 {
        return [0., 1.];
    }
    let (n, z) = (games as f64, 1.96_f64);
    let p = wins as f64 / n;
    let centre = p + z * z / (2. * n);
    let spread = z * (p * (1. - p) / n + z * z / (4. * n * n)).sqrt();
    let scale = 1. + z * z / n;
    [(centre - spread) / scale, (centre + spread) / scale]
}

fn summary(rows: &[&Outcome]) -> Value {
    let finished = rows.iter().filter(|r| r.finished).count();
    let decided: Vec<_> = rows
        .iter()
        .filter_map(|r| Some((r.side?, r.setup.swap)))
        .collect();
    let side_one = decided.iter().filter(|(side, _)| *side == 0).count();
    let level_a = decided
        .iter()
        .filter(|(side, swap)| (*side == 0) != *swap)
        .count();
    let ticks: u64 = rows.iter().map(|r| r.ticks).sum();
    let share = |wins: usize| {
        json!({
            "wins": wins,
            "games": decided.len(),
            "percent": 100. * wins as f64 / decided.len().max(1) as f64,
            "ci95_percent": interval(wins, decided.len()).map(|v| 100. * v),
        })
    };
    json!({
        "games": rows.len(),
        "finished": finished,
        "unfinished": rows.len() - finished,
        "draws": finished - decided.len(),
        "broken": rows.iter().filter(|r| r.broken.is_some()).count(),
        "side_one": share(side_one),
        "level_a": share(level_a),
        "mean_ticks": ticks / rows.len().max(1) as u64,
        "ticks": ticks,
        "microseconds_per_tick":
            1e6 * rows.iter().map(|r| r.seconds).sum::<f64>() / ticks.max(1) as f64,
        "worst_tick_ms": 1e3 * rows.iter().map(|r| r.worst_tick).fold(0., f64::max),
    })
}

fn print(name: &str, s: &Value) {
    let share = |s: &Value| {
        format!(
            "{:5.1}% [{:.1}-{:.1}]",
            s["percent"].as_f64().unwrap_or(0.),
            s["ci95_percent"][0].as_f64().unwrap_or(0.),
            s["ci95_percent"][1].as_f64().unwrap_or(0.)
        )
    };
    let count = |key: &str| s[key].as_u64().unwrap_or(0);
    println!(
        "{name:<8} {:>6} {:>8} {:>6} {:>7} {:>20} {:>20} {:>7} {:>8.1} {:>8.2}",
        count("games"),
        count("finished"),
        count("draws"),
        count("broken"),
        share(&s["side_one"]),
        share(&s["level_a"]),
        count("mean_ticks"),
        s["microseconds_per_tick"].as_f64().unwrap_or(0.),
        s["worst_tick_ms"].as_f64().unwrap_or(0.)
    );
}

pub fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let options = parse(args)?;
    let arenas = arena::load(&options.root, options.map.as_deref())?;
    let timings = arena::weapon_timings(&options.root)?;
    let modes = options
        .mode
        .map_or(GameMode::ALL.to_vec(), |mode| vec![mode]);
    let start = Instant::now();
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::with_capacity(options.games));
    std::thread::scope(|scope| {
        for _ in 0..options.threads {
            scope.spawn(|| {
                loop {
                    let game = next.fetch_add(1, Ordering::Relaxed);
                    if game >= options.games {
                        break;
                    }
                    // Every game has its own seed. With different levels, games
                    // 2k and 2k + 1 share map and mode and swap sides.
                    let uneven = options.levels[0] != options.levels[1];
                    let pair = if uneven { game / 2 } else { game };
                    let index = pair % arenas.len();
                    let setup = Setup {
                        mode: modes[pair / arenas.len() % modes.len()],
                        seed: options.seed.wrapping_add(game as u64),
                        size: options.size,
                        levels: options.levels,
                        swap: uneven && game % 2 == 1,
                    };
                    let outcome = play(
                        (index, &arenas[index]),
                        &timings,
                        setup,
                        options.ticks,
                        |_| {},
                    );
                    if let Ok(mut results) = results.lock() {
                        results.push(outcome);
                    }
                }
            });
        }
    });
    let mut results = results.into_inner().map_err(|_| "a match panicked")?;
    results.sort_by_key(|r| (r.setup.seed, r.setup.swap));
    println!(
        "{} matches, {}v{}, levels {} against {}, limit {} ticks, {} threads, {:.1} s",
        results.len(),
        options.size,
        options.size,
        options.levels[0],
        options.levels[1],
        options.ticks,
        options.threads,
        start.elapsed().as_secs_f64()
    );
    println!(
        "{:<8} {:>6} {:>8} {:>6} {:>7} {:>20} {:>20} {:>7} {:>8} {:>8}",
        "mode",
        "games",
        "finished",
        "draws",
        "broken",
        "side 1 wins",
        "level A wins",
        "ticks",
        "us/tick",
        "worst ms"
    );
    let mut by_mode = serde_json::Map::new();
    for mode in &modes {
        let rows: Vec<_> = results.iter().filter(|r| r.setup.mode == *mode).collect();
        if !rows.is_empty() {
            let row = summary(&rows);
            print(mode.id(), &row);
            by_mode.insert(mode.id().into(), row);
        }
    }
    let all: Vec<_> = results.iter().collect();
    let total = summary(&all);
    print("all", &total);
    let mut by_map = serde_json::Map::new();
    for (index, arena) in arenas.iter().enumerate() {
        let rows: Vec<_> = results.iter().filter(|r| r.arena == index).collect();
        if !rows.is_empty() {
            by_map.insert(arena.id.clone(), summary(&rows));
        }
    }
    let open: Vec<_> = results
        .iter()
        .filter(|r| !r.finished || r.broken.is_some())
        .map(|r| {
            json!({
                "map": arenas[r.arena].id,
                "mode": r.setup.mode.id(),
                "seed": r.setup.seed,
                "swap": r.setup.swap,
                "scores": r.scores,
                "broken": r.broken,
            })
        })
        .collect();
    for row in open.iter().take(10) {
        println!(
            "open: --map {} --mode {} --seed {}{} scores {} {}",
            row["map"].as_str().unwrap_or(""),
            row["mode"].as_str().unwrap_or(""),
            row["seed"],
            if row["swap"] == true { " --swap" } else { "" },
            row["scores"],
            row["broken"].as_str().unwrap_or("time limit")
        );
    }
    if open.len() > 10 {
        println!("open: {} more, see --report", open.len() - 10);
    }
    let mut hash = 0_u64;
    for r in &results {
        hash = (hash ^ r.hash).wrapping_mul(0x0100_0000_01b3);
    }
    println!("result hash {hash:016x}");
    if let Some(path) = &options.report {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        let report = json!({
            "first_seed": options.seed,
            "size": options.size,
            "levels": options.levels,
            "tick_limit": options.ticks,
            "result_hash": format!("{hash:016x}"),
            "all": total,
            "modes": by_mode,
            "maps": by_map,
            "open": open,
        });
        std::fs::write(path, serde_json::to_string_pretty(&report)?)?;
    }
    if results.iter().any(|r| r.broken.is_some()) {
        return Err("a match reached an impossible state".into());
    }
    Ok(())
}

pub fn replay(args: &[String]) -> Result<(), Box<dyn Error>> {
    let options = parse(args)?;
    let map = options.map.as_deref().ok_or("replay needs --map")?;
    let arenas = arena::load(&options.root, Some(map))?;
    let timings = arena::weapon_timings(&options.root)?;
    let setup = Setup {
        mode: options.mode.ok_or("replay needs --mode")?,
        seed: options.seed,
        size: options.size,
        levels: options.levels,
        swap: options.swap,
    };
    let first = play((0, &arenas[0]), &timings, setup, options.ticks, |world| {
        let time = world.tick as f64 / 30.;
        let name = |i: usize| {
            format!(
                "{}{}",
                ["A", "B"][usize::from(i >= setup.size)],
                i % setup.size + 1
            )
        };
        for event in &world.events {
            let line = match event {
                Event::KillFeed {
                    unit,
                    attacker,
                    weapon,
                } => format!(
                    "{} killed {} with {}",
                    name(*attacker),
                    name(*unit),
                    weapon.unwrap_or("-")
                ),
                Event::FlagTaken { unit, .. } => format!("{} took the flag", name(*unit)),
                Event::FlagCaptured { unit, .. } => format!("{} captured the flag", name(*unit)),
                Event::FlagReturned { team } => format!("flag {} returned", ["A", "B"][*team]),
                Event::PointCaptured { point, team } => {
                    format!("point {} is now {}", point + 1, ["A", "B"][*team])
                }
                Event::Juggernaut { unit } => format!("{} is the Juggernaut", name(*unit)),
                _ => continue,
            };
            println!(
                "{time:8.2}s  {:>4} {:<4} {line}",
                world.team_score(0),
                world.team_score(1)
            );
        }
    });
    let second = play((0, &arenas[0]), &timings, setup, options.ticks, |_| {});
    println!(
        "{} {} seed {}: {} after {} ticks, scores {:?}, winner {}, state {:016x}",
        arenas[0].id,
        setup.mode.id(),
        setup.seed,
        if first.finished {
            "finished"
        } else {
            "time limit"
        },
        first.ticks,
        first.scores,
        first.side.map_or("none", |side| ["side 1", "side 2"][side]),
        first.hash
    );
    if let Some(problem) = first.broken {
        return Err(problem.into());
    }
    if first.hash != second.hash {
        return Err("the same seed gave two different matches".into());
    }
    println!("second run of the same seed: identical");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wilson_interval_matches_known_values() {
        // 50 of 100: the textbook Wilson interval is 0.4038 to 0.5962.
        let [low, high] = interval(50, 100);
        assert!((low - 0.4038).abs() < 1e-3 && (high - 0.5962).abs() < 1e-3);
        assert_eq!(interval(0, 0), [0., 1.]);
        assert!(interval(0, 10)[0].abs() < 1e-12);
    }

    #[test]
    fn swapping_moves_the_levels_but_not_the_line_up() {
        let line_up = |swap| {
            let [a, b] = [3, 9];
            let sides = if swap { [b, a] } else { [a, b] };
            sides.map(|level| (0..5).map(|i| hero(i, level).level).collect::<Vec<_>>())
        };
        let [first, second] = line_up(false);
        assert_eq!([second, first], line_up(true));
    }
}
