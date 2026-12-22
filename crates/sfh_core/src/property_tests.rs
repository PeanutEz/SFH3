//! Random play: whatever the keys and the bots do, these states never occur.
use super::*;
use proptest::prelude::*;

fn map() -> World {
    let (w, h) = (900usize, 500usize);
    let mut pixels = vec![0; w * h * 4];
    let mut fill = |x0: usize, x1: usize, y0: usize, y1: usize| {
        for y in y0..y1 {
            for x in x0..x1 {
                pixels[(y * w + x) * 4..][..4].copy_from_slice(&[51, 51, 51, 255]);
            }
        }
    };
    // A closed room with one platform.
    fill(0, w, 400, h);
    fill(0, w, 0, 20);
    fill(0, 20, 0, h);
    fill(w - 20, w, 0, h);
    fill(350, 550, 300, 320);
    let node = |id: &str, x, y, to: &str| Waypoint {
        id: id.into(),
        pos: Vec2::new(x, y),
        connections: to.chars().map(String::from).collect(),
        actions: vec![WaypointAction {
            pos: Vec2::new(280., 330.),
            size: Vec2::new(60., 80.),
            action: "j".into(),
        }],
    };
    let mut world = World::new(
        CollisionMask::new(w as u32, h as u32, pixels),
        vec![
            Vec2::new(80., 399.),
            Vec2::new(450., 299.),
            Vec2::new(820., 399.),
        ],
        vec![
            node("a", 80., 399., "b"),
            node("b", 450., 299., "ac"),
            node("c", 820., 399., "b"),
        ],
    );
    world.set_objectives(
        [Vec2::new(80., 399.), Vec2::new(820., 399.)],
        vec![Vec2::new(200., 399.), Vec2::new(700., 399.)],
    );
    world.set_pickups(vec![
        Pickup::new(Vec2::new(450., 299.), PickupKind::HealthBig, 90),
        Pickup::new(Vec2::new(600., 399.), PickupKind::AmmoBig, 90),
    ]);
    world
}

fn play(mode: GameMode, seed: u64, size: usize, classes: &[usize]) -> World {
    let mut world = map();
    world.configure(MatchConfig {
        mode,
        seed: Some(match_seed(seed, 1)),
        team_size: size,
        enemy_team_size: size,
        score_limit: 5,
        heroes: (0..size * 2)
            .map(|i| HeroConfig::for_class(ClassId::ALL[classes[i % classes.len()]]))
            .collect(),
        ..MatchConfig::default()
    });
    world
}

fn check(world: &World) -> Result<(), TestCaseError> {
    for (i, u) in world.units.iter().enumerate() {
        prop_assert!(u.pos.x.is_finite() && u.pos.y.is_finite(), "{i} position");
        prop_assert!(u.vel.x.is_finite() && u.vel.y.is_finite(), "{i} velocity");
        prop_assert!((0. ..=u.hp_max).contains(&u.hp), "{i} hp {}", u.hp);
        prop_assert!((0. ..=u.armor_max).contains(&u.armor), "{i} armor");
        prop_assert_eq!(u.dead, u.hp <= 0.);
        // The room is closed: nobody leaves it.
        prop_assert!(u.pos.x > 0. && u.pos.x < 900. && u.pos.y > 0. && u.pos.y < 401.);
        if u.dead {
            prop_assert!(u.respawn_ticks <= 150);
        }
        let slot = u.weapon_slot;
        prop_assert!(slot < 2 || !u.inventory.is_empty());
    }
    for flag in &world.flags {
        if let Some(unit) = flag.carrier {
            prop_assert!(!world.units[unit].dead);
            prop_assert!(world.units[unit].team != flag.team);
        }
    }
    if let Some(jug) = world.juggernaut {
        prop_assert!(jug < world.units.len());
    }
    Ok(())
}

fn input() -> impl Strategy<Value = Input> {
    (any::<[bool; 8]>(), 0..900i32, 0..500i32).prop_map(|(k, x, y)| Input {
        left: k[0],
        right: k[1],
        jump: k[2],
        crouch: k[3],
        fire: k[4],
        reload: k[5],
        switch_weapon: k[6],
        skill: k[7],
        aim: Vec2::new(f64::from(x), f64::from(y)),
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn random_keys_never_reach_an_impossible_state(
        mode in 0..GameMode::ALL.len(),
        seed in any::<u64>(),
        size in 1..4usize,
        classes in prop::collection::vec(0..ClassId::ALL.len(), 1..7),
        // Each choice of keys is held for a while, like a player does.
        keys in prop::collection::vec((input(), 1..40usize), 1..40),
    ) {
        let mut world = play(GameMode::ALL[mode], seed, size, &classes);
        let mut kills = 0;
        for (input, ticks) in keys {
            for _ in 0..ticks {
                world.step(input);
                check(&world)?;
                let total: u32 = world.units.iter().map(|u| u.kills).sum();
                prop_assert!(total >= kills);
                kills = total;
            }
        }
    }

    #[test]
    fn the_same_seed_and_keys_give_the_same_match(
        mode in 0..GameMode::ALL.len(),
        seed in any::<u64>(),
        keys in prop::collection::vec(input(), 1..200),
    ) {
        let mut worlds = [0, 1].map(|_| play(GameMode::ALL[mode], seed, 2, &[0, 4, 8]));
        for input in keys {
            for world in &mut worlds {
                world.step(input);
            }
            let [a, b] = &worlds;
            for (a, b) in a.units.iter().zip(&b.units) {
                prop_assert_eq!(a.pos, b.pos);
                prop_assert_eq!(a.hp, b.hp);
                prop_assert_eq!(a.score, b.score);
            }
        }
    }

    #[test]
    fn a_dead_unit_always_comes_back(
        mode in 0..GameMode::ALL.len(),
        seed in any::<u64>(),
        victim in 0..4usize,
    ) {
        let mut world = play(GameMode::ALL[mode], seed, 2, &[0]);
        world.score_limit = 999;
        world.kill(victim, (victim + 2) % 4);
        let mut waited = 0;
        while world.units[victim].dead {
            world.step(Input::default());
            waited += 1;
            prop_assert!(waited <= 151);
        }
    }
}
