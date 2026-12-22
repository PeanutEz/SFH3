//! Bot routing, checked against AI.as:101-325 and AI.EnterFrame.
use super::*;
use proptest::prelude::*;

fn node(id: &str, x: f64, y: f64, connections: &str) -> Waypoint {
    Waypoint {
        id: id.into(),
        pos: Vec2::new(x, y),
        connections: connections.chars().map(String::from).collect(),
        actions: vec![],
    }
}

/// One bot per side on a flat floor. Team 0's flag is `a`, team 1's is `d`;
/// `b` and `c` are two ways between them.
fn ctf() -> World {
    let (w, h) = (1200usize, 400usize);
    let mut pixels = vec![0; w * h * 4];
    for pixel in pixels[300 * w * 4..].as_chunks_mut::<4>().0 {
        *pixel = [51, 51, 51, 255];
    }
    let mut world = World::new(
        CollisionMask::new(w as u32, h as u32, pixels),
        vec![Vec2::new(100., 299.), Vec2::new(1100., 299.)],
        vec![
            node("a", 100., 299., "bc"),
            node("b", 400., 299., "ad"),
            node("c", 500., 260., "ad"),
            node("d", 1100., 299., "bc"),
            node("z", 100., 100., "a"),
        ],
    );
    world.set_flag_waypoints(["a".into(), "d".into()]);
    world.set_objectives([Vec2::new(100., 299.), Vec2::new(1100., 299.)], vec![]);
    world.configure(MatchConfig {
        mode: GameMode::CaptureTheFlag,
        team_size: 1,
        enemy_team_size: 1,
        bots_only: true,
        score_limit: 99,
        ..MatchConfig::default()
    });
    world.ctf_flip = false;
    for unit in &mut world.units {
        unit.spawn_ticks = 0;
        unit.grounded = true;
    }
    world
}

/// Bot 0 stands on `node` with an empty path, as after "@" has run out.
fn arrive(world: &mut World, node: usize) {
    world.units[0].pos = world.waypoints[node].pos;
    world.units[0].nav = Some(node);
    world.units[0].ai.roam = 0;
    world.units[0].ai.route.clear();
    world.next_waypoint(0);
}

#[test]
fn a_bot_visits_two_random_waypoints_before_its_first_flag_run() {
    // AI's constructor sets path = "@@"; each waypoint removes one "@".
    let mut world = ctf();
    assert_eq!(world.units[0].ai.roam, 2);
    world.units[0].nav = Some(0);
    for left in [1, 0] {
        let here = world.units[0].nav.unwrap();
        world.units[0].pos = world.waypoints[here].pos;
        world.next_waypoint(0);
        assert_eq!(world.units[0].ai.roam, left);
        assert!(world.units[0].ai.route.is_empty());
    }
}

#[test]
fn thirty_percent_of_waypoints_start_a_run_to_a_free_enemy_flag() {
    let mut runs = 0;
    let rounds = 4000;
    for seed in 0..rounds {
        let mut world = ctf();
        world.set_seed(match_seed(seed, 7));
        arrive(&mut world, 0);
        // The two routes are a-b-d and a-c-d; the first node is already taken.
        if world.units[0].ai.route == [3] {
            runs += 1;
        }
    }
    let share = f64::from(runs) / rounds as f64;
    // Three standard errors around 0.3.
    assert!((share - 0.3).abs() < 0.022, "{share}");
}

#[test]
fn no_run_starts_while_the_enemy_flag_is_held_or_outside_ctf() {
    for seed in 0..200 {
        let mut world = ctf();
        world.set_seed(match_seed(seed, 7));
        let enemy = world.flags.iter().position(|f| f.team == 1).unwrap();
        world.flags[enemy].carrier = Some(1);
        arrive(&mut world, 0);
        assert!(world.units[0].ai.route.is_empty());
        let mut world = ctf();
        world.set_seed(match_seed(seed, 7));
        world.config.mode = GameMode::TeamDeathmatch;
        arrive(&mut world, 0);
        assert!(world.units[0].ai.route.is_empty());
    }
}

#[test]
fn a_carrier_always_routes_home_and_both_routes_are_used() {
    let mut first = std::collections::BTreeSet::new();
    for seed in 0..60 {
        let mut world = ctf();
        world.set_seed(match_seed(seed, 7));
        let enemy = world.flags.iter().position(|f| f.team == 1).unwrap();
        world.flags[enemy].carrier = Some(0);
        arrive(&mut world, 3);
        assert_eq!(world.units[0].ai.route, [0]);
        first.insert(world.units[0].nav);
        // The last node of a path leaves "@": one free waypoint follows.
        let here = world.units[0].nav.unwrap();
        world.units[0].pos = world.waypoints[here].pos;
        world.next_waypoint(0);
        assert_eq!(world.units[0].nav, Some(0));
        assert_eq!(world.units[0].ai.roam, 1);
    }
    assert_eq!(first.len(), 2);
}

#[test]
fn the_flag_waypoint_follows_the_swapped_sides() {
    let mut world = ctf();
    assert_eq!(world.flag_waypoint(0), Some(0));
    assert_eq!(world.flag_waypoint(1), Some(3));
    world.ctf_flip = true;
    assert_eq!(world.flag_waypoint(0), Some(3));
    assert_eq!(world.flag_waypoint(1), Some(0));
}

#[test]
fn arrival_depends_on_height_and_on_being_in_the_air() {
    let mut world = ctf();
    // More than 50px off: getClosestWp picks the nearest column on this floor.
    world.units[0].nav = Some(4);
    world.units[0].pos = Vec2::new(110., 299.);
    world.next_waypoint(0);
    assert_eq!(world.units[0].nav, Some(0));
    assert_eq!(world.units[0].ai.current, Some(4));
    // Exactly 50px: the source has neither branch.
    world.units[0].pos = Vec2::new(100., 249.);
    world.next_waypoint(0);
    assert_eq!(world.units[0].nav, Some(0));
    // Jumping more than 30px above the node: not reached yet.
    world.units[0].grounded = false;
    world.units[0].pos = Vec2::new(100., 268.);
    world.next_waypoint(0);
    assert_eq!(world.units[0].nav, Some(0));
    world.units[0].pos = Vec2::new(100., 270.);
    world.next_waypoint(0);
    assert_ne!(world.units[0].nav, Some(0));
}

#[test]
fn the_closest_waypoint_is_on_the_same_floor_or_connected() {
    let mut world = ctf();
    world.units[0].ai.route = vec![1, 2];
    world.units[0].pos = Vec2::new(460., 299.);
    world.closest_waypoint(0);
    assert_eq!(world.units[0].nav, Some(2));
    assert_eq!(world.units[0].ai.roam, 1);
    assert!(world.units[0].ai.route.is_empty());
    // No waypoint within 100px of height: a random connection of curWp.
    world.units[0].pos = Vec2::new(460., 900.);
    world.units[0].ai.current = Some(4);
    world.closest_waypoint(0);
    assert_eq!(world.units[0].nav, Some(0));
}

#[test]
fn a_waypoint_not_reached_in_120_ticks_is_replaced() {
    let mut world = ctf();
    world.units[0].pos = Vec2::new(380., 299.);
    world.units[0].nav = Some(3);
    world.units[0].nav_ticks = 0;
    // Waiting, crouching and airborne ticks are not counted.
    world.units[0].ai.wait = 5;
    world.bot_waypoint_timer(0);
    world.units[0].ai.wait = 0;
    world.units[0].grounded = false;
    world.bot_waypoint_timer(0);
    assert_eq!(world.units[0].nav_ticks, 0);
    world.units[0].grounded = true;
    for _ in 0..119 {
        world.bot_waypoint_timer(0);
    }
    assert_eq!(world.units[0].nav, Some(3));
    world.bot_waypoint_timer(0);
    assert_eq!(world.units[0].nav, Some(1));
}

#[test]
fn a_respawn_keeps_the_path_and_moves_only_the_waypoint() {
    let mut world = ctf();
    world.set_spawn_waypoints(vec![
        (Vec2::new(100., 299.), "a".into()),
        (Vec2::new(1100., 299.), "a".into()),
    ]);
    world.units[0].nav = Some(2);
    world.units[0].ai.route = vec![3];
    world.units[0].ai.roam = 0;
    world.units[0].ai.wait = 9;
    world.kill(0, 1);
    world.respawn(0);
    assert_eq!(world.units[0].nav, Some(0));
    assert_eq!(world.units[0].ai.current, Some(2));
    assert_eq!(world.units[0].ai.route, [3]);
    assert_eq!(world.units[0].ai.wait, 9);
}

#[test]
fn an_undefended_flag_is_taken_and_brought_home() {
    // A position with one right answer: nobody can stop bot 0.
    let mut world = ctf();
    world.units[1].hero.no_shoot = true;
    let mut captured = false;
    for _ in 0..30 * 120 {
        world.units[1].dead = true;
        world.units[1].respawn_ticks = 99;
        world.units[1].hp = 0.;
        world.step_bots();
        captured |= world
            .events
            .iter()
            .any(|e| matches!(e, Event::FlagCaptured { unit: 0, .. }));
    }
    assert!(captured);
}

/// AI.searchNode, literally: every simple path, sorted by its length.
fn every_path(world: &World, start: usize, end: usize) -> Vec<(f64, Vec<usize>)> {
    fn search(
        world: &World,
        path: &mut Vec<usize>,
        end: usize,
        found: &mut Vec<(f64, Vec<usize>)>,
    ) {
        for id in &world.waypoints[path[path.len() - 1]].connections {
            let next = world.waypoints.iter().position(|n| &n.id == id).unwrap();
            if path.contains(&next) {
                continue;
            }
            path.push(next);
            if next == end {
                let length = path
                    .windows(2)
                    .map(|p| {
                        world.waypoints[p[0]]
                            .pos
                            .distance(world.waypoints[p[1]].pos)
                    })
                    .sum();
                found.push((length, path.clone()));
            } else {
                search(world, path, end, found);
            }
            path.pop();
        }
    }
    let mut found = vec![];
    search(world, &mut vec![start], end, &mut found);
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]
    #[test]
    fn shortest_paths_equal_the_brute_force_of_the_source(
        nodes in prop::collection::vec((0..2000i32, 0..900i32), 2..9),
        edges in prop::collection::vec((0..8usize, 0..8usize), 0..24),
        end in 1..8usize,
    ) {
        let count = nodes.len();
        let mut world = ctf();
        world.waypoints = nodes
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| node(&i.to_string(), f64::from(x), f64::from(y), ""))
            .collect();
        for (from, to) in edges {
            let (from, to) = (from % count, to.min(count - 1));
            let id = to.to_string();
            if from != to && !world.waypoints[from].connections.contains(&id) {
                world.waypoints[from].connections.push(id);
            }
        }
        let end = 1 + (end - 1) % (count - 1);
        let mut expected = every_path(&world, 0, end);
        expected.truncate(6);
        let found = world.bot_paths(0, end, 6);
        prop_assert_eq!(found.len(), expected.len());
        for (path, (length, _)) in found.iter().zip(&expected) {
            let own: f64 = path
                .windows(2)
                .map(|p| world.waypoints[p[0]].pos.distance(world.waypoints[p[1]].pos))
                .sum();
            prop_assert!((own - length).abs() < 1e-6);
        }
        let unique: std::collections::BTreeSet<_> = found.iter().collect();
        prop_assert_eq!(unique.len(), found.len());
    }
}
