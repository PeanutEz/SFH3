//! Rules from RULES.md, checked against the ActionScript they cite.
use super::*;

fn floor() -> CollisionMask {
    let (w, h) = (1200usize, 400usize);
    let mut pixels = vec![0; w * h * 4];
    for pixel in pixels[300 * w * 4..].as_chunks_mut::<4>().0 {
        *pixel = [51, 51, 51, 255];
    }
    CollisionMask::new(w as u32, h as u32, pixels)
}

/// A flat arena without spawn protection or armor.
fn arena(config: MatchConfig) -> World {
    let mut w = World::new(
        floor(),
        vec![Vec2::new(100., 299.), Vec2::new(1100., 299.)],
        vec![],
    );
    w.configure(config);
    for unit in &mut w.units {
        unit.spawn_ticks = 0;
        unit.armor = 0.;
        unit.grounded = true;
    }
    w
}

fn versus(mode: GameMode, size: usize) -> World {
    arena(MatchConfig {
        mode,
        team_size: size,
        enemy_team_size: size,
        score_limit: 999,
        ..MatchConfig::default()
    })
}

#[test]
fn bots_only_match_runs_in_every_mode_without_a_human_slot() {
    for mode in GameMode::ALL {
        let mut w = arena(MatchConfig {
            mode,
            bots_only: true,
            team_size: 2,
            enemy_team_size: 2,
            score_limit: 5,
            ..MatchConfig::default()
        });
        assert!((0..w.units.len()).all(|i| !w.is_human(i)), "{mode:?}");
        w.damage(1, 0, 5., false);
        for _ in 0..600 {
            w.step_bots();
        }
    }
}

/// Bots that stand still and never shoot, so one rule can be isolated.
fn disarm(w: &mut World) {
    for unit in &mut w.units {
        unit.hero.no_shoot = true;
        unit.hero.level = unit.hero.level.max(1);
    }
}

fn hit(w: &mut World, victim: usize, attacker: usize, gun: WeaponStats, head: bool) -> f64 {
    for unit in &mut w.units {
        unit.hp_max = 1e6;
        unit.hp = 1e6;
        unit.armor = 0.;
    }
    w.weapon_hit(victim, attacker, gun, 100., head);
    1e6 - w.units[victim].hp
}

fn plain_gun() -> WeaponStats {
    let mut gun = weapon(WeaponId::P99);
    gun.no_crit = true;
    gun.fire = 0.;
    gun.acid = 0.;
    gun.ice = 0.;
    gun.zap = 0.;
    gun
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

// X-01: AI.as:294-297 returns before the pickup, point and flag checks.
#[test]
fn frozen_units_cannot_take_pickups_flags_or_points() {
    let mut w = versus(GameMode::CaptureTheFlag, 1);
    disarm(&mut w);
    w.pickups = vec![Pickup::new(w.units[0].pos, PickupKind::HealthBig, 300)];
    w.units[0].hp = 1.;
    w.units[0].status.frozen = 30;
    w.flags[1].home = w.units[0].pos;
    w.step(Input::default());
    assert_eq!(w.pickups[0].taken_ticks, 0);
    assert_eq!(w.flags[1].carrier, None);

    let mut w = versus(GameMode::Domination, 1);
    disarm(&mut w);
    w.holdpoints[0].pos = w.units[0].pos;
    w.units[0].status.frozen = 30;
    w.step(Input::default());
    assert_eq!(w.holdpoints[0].flag_position, -65.);
    w.units[0].status.frozen = 0;
    w.step(Input::default());
    assert_eq!(w.holdpoints[0].flag_position, -64.);
}

// X-02: Unit.getSpawnNode draws UT.randEl from the team's own list.
#[test]
fn ctf_respawns_are_uniform_over_the_team_nodes() {
    let mut w = versus(GameMode::CaptureTheFlag, 1);
    w.spawns = (0..12)
        .map(|i| Vec2::new(50. + 90. * i as f64, 299.))
        .collect();
    let pool: Vec<_> = (0..8)
        .map(|i| Vec2::new(100. + 100. * i as f64, 299.))
        .collect();
    w.set_team_spawns([pool.clone(), pool]);
    let mut counts = [0; 8];
    for _ in 0..8000 {
        w.respawn(0);
        counts[((w.units[0].pos.x - 100.) / 100.).round() as usize] += 1;
    }
    // Binomial(8000, 1/8): sigma is 30, so 150 is a five sigma band.
    assert!(
        counts.iter().all(|&n: &i32| (n - 1000).abs() < 150),
        "{counts:?}"
    );
}

// X-03: die() clears the streak, but a kill scored while dead is added after
// that and neither Unit.unitSpawn nor Guns.reset clears it.
#[test]
fn streak_charge_earned_while_dead_survives_the_respawn() {
    let mut w = versus(GameMode::TeamDeathmatch, 1);
    w.units[1].hero.streak = Some("betsy".into());
    w.kill(1, 0);
    assert_eq!(w.units[1].streak_charge, 0.);
    w.reward_kill(1);
    w.respawn(1);
    assert_eq!(w.units[1].streak_charge, 1.);
}

// X-04: only setJug changes Unit.scale; spawning leaves it alone.
#[test]
fn juggernaut_keeps_its_size_after_a_respawn() {
    let mut w = versus(GameMode::OneManArmy, 1);
    w.kill(1, 0);
    w.set_juggernaut(1);
    w.respawn(1);
    assert_eq!(w.units[1].jug_scale, 0.3);
}

// X-05: AI.as:242-276 spawns on the frame after respawnTimer reached 0.
#[test]
fn respawn_happens_on_tick_151() {
    let mut w = versus(GameMode::TeamDeathmatch, 1);
    disarm(&mut w);
    w.kill(1, 0);
    for _ in 0..150 {
        w.step(Input::default());
    }
    assert!(w.units[1].dead);
    w.step(Input::default());
    assert!(!w.units[1].dead);
}

// X-06: Status.as:296-305, matchType 0: bots of source team 1 take 0.6,
// other bots 0.7. In One Man Army everyone but the Juggernaut is team 1.
#[test]
fn campaign_one_man_army_uses_the_team_one_damage_rule() {
    let mut w = arena(MatchConfig {
        mode: GameMode::OneManArmy,
        campaign: true,
        team_size: 1,
        enemy_team_size: 3,
        score_limit: 999,
        ..MatchConfig::default()
    });
    disarm(&mut w);
    w.set_juggernaut(1);
    assert!(close(hit(&mut w, 2, 1, plain_gun(), false), 60.));
    // The Juggernaut is team 2 (0.7) and takes another 0.7 (Status.as:393).
    assert!(close(hit(&mut w, 1, 2, plain_gun(), false), 49.));
}

// X-08: Unit.setGuns builds a new GunInfo, whose constructor rolls each of
// the five upgrade bits at 10%.
#[test]
fn gun_game_weapons_roll_upgrades() {
    let mut w = versus(GameMode::GunGame, 1);
    w.config.score_limit = 25;
    w.score_limit = 25;
    let mut bits = 0;
    for i in 0..2000 {
        w.units[0].score = i % 24;
        w.update_gun_game();
        bits += w.units[0].hero.primary_upgrades.count_ones();
    }
    // 10,000 rolls at 10%: sigma is 30.
    assert!((850..=1150).contains(&bits), "{bits} of 10000");
}

// X-09: AI.setDiffStats runs once, right after the first spawn.
#[test]
fn bot_view_range_is_fixed_by_the_starting_weapon() {
    let hero = HeroConfig {
        primary: WeaponId::from_name("Lynx").unwrap(),
        primary_rarity: 3,
        secondary: WeaponId::P99,
        level: 1,
        ..HeroConfig::default()
    };
    let mut w = arena(MatchConfig {
        team_size: 1,
        enemy_team_size: 1,
        heroes: vec![hero.clone(), hero],
        ..MatchConfig::default()
    });
    assert!(w.units[1].gun_stats().vision > 0.5);
    let range = w.bot_aim_range(1);
    w.units[1].weapon_slot = 1;
    assert!(w.units[1].gun_stats().vision <= 0.5);
    assert_eq!(w.bot_aim_range(1), range);
    w.respawn(1);
    w.units[1].weapon_slot = 1;
    assert_eq!(w.bot_aim_range(1), range);
}

// X-10: AI.as:547-548 aims at rdBody (x, y + 10) until the next target scan.
#[test]
fn bot_keeps_aiming_at_the_ragdoll_of_a_dead_target() {
    let mut w = versus(GameMode::TeamDeathmatch, 1);
    disarm(&mut w);
    w.units[1].target = Some(0);
    w.kill(0, 1);
    w.units[0].corpse = Some(Vec2::new(640., 250.));
    // Skip the scan itself, which would drop the dead target.
    w.units[1].ai.skip_scan();
    assert_eq!(w.bot_input(1).aim, Vec2::new(640., 260.));
}

// X-11: Status.as:473-483 tests _extra.headMult, not the noHead branch.
#[test]
fn head_perks_apply_to_no_head_weapons_when_the_head_flag_is_set() {
    let mut w = versus(GameMode::TeamDeathmatch, 2);
    disarm(&mut w);
    let mut gun = plain_gun();
    gun.no_head = true;
    let base = hit(&mut w, 2, 1, gun, true);
    for (perk, factor) in [("head0", 1.15), ("head1", 0.85)] {
        w.units[1].hero.trait_id = Some(perk.into());
        let dealt = hit(&mut w, 2, 1, gun, true);
        assert!(close(dealt, base * factor), "{perk}: {dealt} vs {base}");
        assert!(close(hit(&mut w, 2, 1, gun, false), base));
    }
}

// X-12: Guns.swapGuns returns while curGun.ksWeap, so taking the flag keeps it.
#[test]
fn taking_the_flag_keeps_a_killstreak_weapon() {
    let mut w = versus(GameMode::CaptureTheFlag, 1);
    disarm(&mut w);
    w.units[0].hero.streak = Some("betsy".into());
    w.units[0].streak_charge = 99.;
    w.activate_skill(0);
    let (ammo, name) = (w.units[0].ammo, w.units[0].weapon_name);
    assert_eq!(name, "Betsy");
    w.flags[0].home = Vec2::new(900., 299.);
    w.flags[1].home = w.units[0].pos;
    w.step(Input::default());
    assert_eq!(w.flags[1].carrier, Some(0));
    assert_eq!((w.units[0].weapon_name, w.units[0].ammo), (name, ammo));
    // Guns.checkReload: curGun = null, then swapGuns picks the sidearm while
    // the flag is held.
    w.units[0].ammo = 0;
    w.step(Input::default());
    assert_eq!(w.units[0].weapon_slot, 1);
}

// X-13: Unit.UnitEnterFrame captures before Game.EnterFrame moves projectiles.
#[test]
fn a_capture_counts_before_a_projectile_of_the_same_tick() {
    let mut w = versus(GameMode::CaptureTheFlag, 1);
    disarm(&mut w);
    w.flags[0].home = w.units[0].pos;
    w.flags[1].home = Vec2::new(900., 299.);
    w.flags[1].carrier = Some(0);
    w.units[0].hp = 1.;
    w.units[1].loadout[0] = WeaponId::Smawg;
    w.units[1].aim = w.units[0].pos;
    w.fire(1);
    w.projectiles[0].pos = Vec2::new(w.units[0].pos.x, w.units[0].pos.y - 20.);
    w.step(Input::default());
    assert!(w.units[0].dead, "the rocket must hit on this tick");
    assert_eq!(w.units[0].score, 1);
}

// X-15: aura and love only test unit.team, which is 1 or 2 in One Man Army.
#[test]
fn aura_and_love_work_in_one_man_army() {
    let mut w = arena(MatchConfig {
        mode: GameMode::OneManArmy,
        team_size: 1,
        enemy_team_size: 3,
        score_limit: 999,
        ..MatchConfig::default()
    });
    disarm(&mut w);
    w.set_juggernaut(1);
    let pos = Vec2::new(500., 299.);
    for i in [0, 2, 3] {
        w.units[i].pos = pos;
    }
    w.units[2].hero.trait_id = Some("aura".into());
    w.units[0].hp = 1.;
    w.units[0].regen_delay = 1000;
    w.tick = 90;
    w.update_abilities();
    assert!(close(w.units[0].hp, 1. + w.units[0].hp_max * 0.15));

    w.units[2].hero.trait_id = Some("love".into());
    w.kill(3, 1);
    let before = w.units[3].respawn_ticks;
    w.update_abilities();
    assert_eq!(w.units[3].respawn_ticks, before + 2);
}

// X-16: only the human's die() calls endKillstreak, so a bot's running streak
// timer continues after the respawn and still blocks a new streak.
#[test]
fn a_bot_streak_timer_survives_death_but_the_humans_does_not() {
    let mut w = versus(GameMode::TeamDeathmatch, 1);
    for i in 0..2 {
        w.units[i].streak_ticks = 200;
        w.kill(i, 1 - i);
        w.respawn(i);
    }
    assert_eq!(w.units[0].streak_ticks, 0);
    assert_eq!(w.units[1].streak_ticks, 200);
}

// X-17: Guns.checkReload sets curGun = null before swapGuns, which then
// always selects the primary.
#[test]
fn an_empty_killstreak_weapon_returns_to_the_primary() {
    let mut w = versus(GameMode::TeamDeathmatch, 1);
    disarm(&mut w);
    w.units[0].weapon_slot = 1;
    w.units[0].hero.streak = Some("betsy".into());
    w.units[0].streak_charge = 99.;
    w.activate_skill(0);
    w.units[0].ammo = 0;
    w.step(Input::default());
    assert_eq!(w.units[0].weapon_slot, 0);
    assert_eq!(w.units[0].streak_charge, 0.);
}

// X-18: setJug calls Status.heal(999), which returns for a dead unit.
#[test]
fn a_dead_unit_that_becomes_the_juggernaut_is_not_healed() {
    let mut w = versus(GameMode::OneManArmy, 1);
    w.set_juggernaut(0);
    w.kill(1, 0);
    w.kill(0, 1);
    assert_eq!(w.juggernaut, Some(1));
    assert!(w.units[1].dead);
    assert_eq!(w.units[1].hp, 0.);
    w.units[0].dead = false;
    w.units[0].hp = 5.;
    w.set_juggernaut(0);
    assert_eq!(w.units[0].hp, w.units[0].hp_max.min(1004.));
}

// T-04: rays hit at once, so of two lethal shots the lower index wins.
#[test]
fn the_first_unit_wins_a_mutual_ray_duel() {
    let mut w = versus(GameMode::Deathmatch, 1);
    for (unit, x) in [(0, 300.), (1, 500.)] {
        w.units[unit].pos = Vec2::new(x, 299.);
        w.units[unit].loadout[0] = WeaponId::Intervention;
        let gun = w.units[unit].loadout[0];
        World::equip(&mut w.units[unit], gun);
        w.units[unit].hp = 1.;
    }
    w.units[0].aim = Vec2::new(500., 259.);
    w.units[1].aim = Vec2::new(300., 259.);
    for unit in 0..2 {
        if !w.units[unit].dead {
            w.fire(unit);
        }
    }
    assert!(!w.units[0].dead && w.units[1].dead);
}

// M-01, M-02.
#[test]
fn only_kill_modes_score_kills_suicides_and_betrayals() {
    for mode in GameMode::ALL {
        let mut w = versus(mode, 2);
        let objective = matches!(mode, GameMode::CaptureTheFlag | GameMode::Domination);
        let expected = i32::from(!objective);
        if mode == GameMode::OneManArmy {
            // Everybody but the Jug is on one team.
            w.set_juggernaut(0);
        }
        w.kill(2, 0);
        assert_eq!(w.units[0].score, expected, "{mode:?} kill");
        w.kill(3, 3);
        assert_eq!(w.units[3].score, -expected, "{mode:?} suicide");
        if mode.is_team() {
            w.kill(1, 0);
            assert_eq!(w.units[0].score, 0, "{mode:?} betrayal");
        }
    }
}

// M-04, M-05: team 1 is examined first and the first result stays.
#[test]
fn a_tie_at_the_limit_goes_to_team_one_and_the_result_is_final() {
    let mut w = versus(GameMode::TeamDeathmatch, 1);
    w.score_limit = 3;
    w.units[0].score = 3;
    w.units[1].score = 3;
    w.check_match_end();
    assert_eq!(w.winner, Some(0));
    w.units[1].score = 9;
    w.check_match_end();
    assert_eq!(w.winner, Some(0));
}

// M-06: the source has no clock and no draw.
#[test]
fn a_normal_match_has_no_time_limit() {
    assert_eq!(MatchConfig::default().time_limit_ticks, None);
    let mut w = versus(GameMode::TeamDeathmatch, 1);
    w.tick = 10_000_000;
    w.check_match_end();
    assert!(!w.finished);
}

// C-02, C-03.
#[test]
fn a_capture_counts_while_the_own_flag_is_away() {
    let mut w = versus(GameMode::CaptureTheFlag, 1);
    w.flags[0].carrier = Some(1);
    w.flags[1].carrier = Some(0);
    w.units[0].pos = w.flags[0].home;
    w.touch_objectives(0);
    assert_eq!(w.units[0].score, 1);
    assert_eq!(w.flags[1].carrier, None);
    w.kill(1, 0);
    assert_eq!(w.flags[0].carrier, None);
}

// C-04 and J-01: both start draws are uniform.
#[test]
fn flag_sides_and_the_first_juggernaut_are_drawn_evenly() {
    let rounds = 6000;
    let mut flips = 0;
    let mut jugs = [0; 4];
    for seed in 0..rounds {
        let mut w = versus(GameMode::CaptureTheFlag, 1);
        w.set_team_spawns([vec![Vec2::new(100., 299.)], vec![Vec2::new(900., 299.)]]);
        w.config.seed = Some(match_seed(seed, 3));
        w.reset();
        flips += u32::from(w.ctf_flip);
        if seed % 2 == 0 {
            let mut w = versus(GameMode::OneManArmy, 2);
            w.config.seed = Some(match_seed(seed, 3));
            w.reset();
            let jug = w.juggernaut.unwrap();
            jugs[jug] += 1;
            for (i, unit) in w.units.iter().enumerate() {
                assert_eq!(unit.team, usize::from(i == jug));
            }
        }
    }
    // Four standard errors: 155 of 3000 and 95 of 750.
    assert!((i64::from(flips) - 3000).abs() < 155, "{flips}");
    assert!(jugs.iter().all(|&n: &i32| (n - 750).abs() < 95), "{jugs:?}");
}

// J-03: after a suicide only a living, unprotected unit takes over.
#[test]
fn a_juggernaut_suicide_passes_the_role_to_a_ready_unit() {
    for seed in 1..60 {
        let mut w = versus(GameMode::OneManArmy, 2);
        w.set_seed(match_seed(seed, 5));
        w.set_juggernaut(0);
        w.units[1].spawn_ticks = 9;
        w.kill(2, 3);
        w.kill(0, 0);
        assert_eq!(w.juggernaut, Some(3));
    }
    // E-03: the source loops forever here; the port keeps the dead one.
    let mut w = versus(GameMode::OneManArmy, 1);
    w.set_juggernaut(0);
    w.units[1].spawn_ticks = 9;
    w.kill(0, 0);
    assert_eq!(w.juggernaut, Some(0));
}

// P-01, P-02: from -65 one unit needs 55 ticks, two need half as long.
#[test]
fn capture_speed_grows_with_the_number_of_units() {
    for (attackers, ticks) in [(1, 55), (2, 28)] {
        let mut w = versus(GameMode::Domination, 2);
        w.holdpoints = vec![HoldPoint {
            pos: Vec2::new(600., 299.),
            owner: None,
            flag_position: -65.,
            captured_by: None,
        }];
        for unit in &mut w.units[..attackers] {
            unit.pos = Vec2::new(600., 299.);
        }
        for tick in 1..=ticks {
            assert_eq!(w.holdpoints[0].owner, None, "{attackers} at {tick}");
            for unit in 0..attackers {
                w.touch_objectives(unit);
            }
        }
        assert_eq!(w.holdpoints[0].owner, Some(0));
        // The box is open: 120px to the side is outside.
        let before = w.holdpoints[0].flag_position;
        w.units[2].pos = Vec2::new(720., 299.);
        w.touch_objectives(2);
        assert_eq!(w.holdpoints[0].flag_position, before);
        w.units[2].pos = Vec2::new(719., 299.);
        w.touch_objectives(2);
        assert_eq!(w.holdpoints[0].flag_position, before + 1.);
    }
}

// R-01.
#[test]
fn spawn_perks_change_the_respawn_time() {
    for (perk, ticks) in [("", 150), ("spawn0", 210), ("spawn1", 90)] {
        let mut w = versus(GameMode::Deathmatch, 1);
        w.units[1].hero.trait_id = Some(perk.into());
        w.kill(1, 0);
        assert_eq!(w.units[1].respawn_ticks, ticks, "{perk}");
    }
}

// K-01, K-02.
#[test]
fn pickup_sizes_and_perks_change_what_a_unit_gets() {
    let take = |kind, perk: &str| {
        let mut w = versus(GameMode::Deathmatch, 1);
        w.units[0].hero.trait_id = Some(perk.into());
        w.units[0].hp_max = 100.;
        w.units[0].hp = 10.;
        w.units[0].pos = Vec2::new(300., 299.);
        w.pickups = vec![Pickup::new(Vec2::new(300., 299.), kind, 90)];
        w.collect_pickups(0);
        (w.units[0].hp, w.pickups[0].taken_ticks)
    };
    assert_eq!(take(PickupKind::Health, ""), (60., 90));
    assert_eq!(take(PickupKind::Health, "pickup1"), (80., 90));
    assert_eq!(take(PickupKind::Health, "pickup0"), (45., 90));
    assert_eq!(take(PickupKind::HealthBig, ""), (100., 90));
    assert_eq!(take(PickupKind::Ammo, "energy"), (10., 0));
}

// D-02.
#[test]
fn luck_and_dodge_avoid_five_and_seven_percent() {
    for (perk, chance) in [("luck1", 0.05), ("dodge", 0.07)] {
        let mut w = versus(GameMode::Deathmatch, 1);
        w.set_seed(99);
        w.units[1].hero.trait_id = Some(perk.into());
        let rounds = 20_000;
        let missed = (0..rounds)
            .filter(|_| {
                w.units[1].hp = 100.;
                !w.damage_result(1, 0, 1., false)
            })
            .count();
        let share = missed as f64 / f64::from(rounds);
        assert!((share - chance).abs() < 0.008, "{perk} {share}");
    }
}

// D-04 to D-08: who hits whom. 100 damage, level 1, no perks.
#[test]
fn damage_factors_depend_on_shooter_and_victim() {
    let gun = plain_gun();
    let own = gun.self_damage;
    let mut w = versus(GameMode::TeamDeathmatch, 2);
    for (victim, attacker, expected) in [
        (0, 2, 60.),               // bot on human
        (2, 0, 100.),              // human on bot
        (2, 1, 70.),               // bot on bot
        (1, 0, 30.),               // human on ally
        (3, 2, 70. * 0.09),        // bot on ally
        (0, 0, 100. * own),        // human on itself
        (2, 2, 100. * own * 0.09), // bot on itself in a team mode
    ] {
        let dealt = hit(&mut w, victim, attacker, gun, false);
        assert!(close(dealt, expected), "{attacker} on {victim}: {dealt}");
    }
    let mut w = versus(GameMode::Deathmatch, 2);
    let dealt = hit(&mut w, 2, 2, gun, false);
    assert!(close(dealt, 100. * own * 0.3), "{dealt}");
    // INSANE: from level 30 on the reductions are gone.
    w.units[2].hero.level = 30;
    assert!(close(hit(&mut w, 0, 2, gun, false), 100.));
    assert!(close(hit(&mut w, 1, 2, gun, false), 100.));
    w.units[2].hero.level = 29;
    assert!(close(hit(&mut w, 0, 2, gun, false), 60.));
    // Campaign: bots on the human's side take 0.6 instead of 0.7.
    let mut w = versus(GameMode::TeamDeathmatch, 2);
    w.config.campaign = true;
    assert!(close(hit(&mut w, 1, 2, gun, false), 60.));
    assert!(close(hit(&mut w, 2, 1, gun, false), 70.));
}

// D-14.
#[test]
fn health_returns_after_90_ticks_by_one_percent_every_nine() {
    let healed = |perk: &str, ticks: u64| {
        let mut w = versus(GameMode::Deathmatch, 1);
        w.units[0].hero.trait_id = Some(perk.into());
        w.units[0].hp_max = 100.;
        w.units[0].hp = 50.;
        w.units[0].armor = 0.;
        w.damage(0, 1, 1., false);
        let hp = w.units[0].hp;
        for tick in 1..=ticks {
            w.tick = tick;
            w.update_status(0);
        }
        (w.units[0].hp - hp).round()
    };
    assert_eq!(healed("", 90), 0.);
    assert_eq!(healed("", 180), 10.);
    assert_eq!(healed("regen2", 180), 30.);
    assert_eq!(healed("regen0", 900), 0.);
    assert_eq!(healed("regen1", 90), 10.);
}

// A-05: chance per tick = (0.06 + 0.006 * rps) * (1 + (aggression - 1) * 3 / 8).
#[test]
fn bots_fire_at_the_source_rate() {
    for level in [1, 30] {
        let mut w = versus(GameMode::Deathmatch, 1);
        w.set_seed(7);
        w.units[1].hero.level = level;
        w.units[1].hero.dont_stop = true;
        w.units[0].pos = Vec2::new(500., 299.);
        let gun = w.units[1].gun_stats();
        let aggression = w.units[1].hero.stats().aggression;
        let chance = (0.06 + gun.rps * 0.006) * (1. + (aggression - 1.) * 3. / 8.);
        let rounds = 20_000;
        let mut fired = 0;
        for _ in 0..rounds {
            w.units[1].pos = Vec2::new(700., 299.);
            fired += u32::from(w.bot_input(1).fire);
        }
        let share = f64::from(fired) / f64::from(rounds);
        assert!((share - chance.min(1.)).abs() < 0.015, "{share} {chance}");
    }
}

// A-07.
#[test]
fn a_bot_uses_a_ready_killstreak() {
    let mut w = versus(GameMode::Deathmatch, 1);
    w.units[1].hero.streak = Some("betsy".into());
    w.units[1].streak_charge = 0.;
    assert!(!w.bot_input(1).skill);
    w.units[1].streak_charge = 99.;
    assert!(w.bot_input(1).skill);
}

// A-10: 30 to 240 ticks, only inside a point of another owner.
#[test]
fn bots_stop_in_points_they_do_not_own() {
    let mut longest = 0;
    let mut shortest = u32::MAX;
    for seed in 0..400 {
        let mut w = versus(GameMode::Domination, 1);
        w.set_seed(match_seed(seed, 2));
        w.units[1].hero.dont_stop = false;
        w.units[1].pos = Vec2::new(600., 299.);
        w.holdpoints = vec![HoldPoint {
            pos: Vec2::new(600., 299.),
            owner: Some(0),
            flag_position: -65.,
            captured_by: Some(0),
        }];
        w.bot_input(1);
        let ai = &w.units[1].ai;
        // bot_input already counted one tick down.
        let pause = ai.wait.max(ai.crouch) + 1;
        longest = longest.max(pause);
        shortest = shortest.min(pause);
        assert!(pause >= 30, "{seed}: {pause}");
    }
    assert_eq!((shortest, longest), (30, 240));
}
