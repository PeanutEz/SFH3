//! Fixed-tick equivalents of Unit.useKillstreak / Status.EnterFrame.
//! Collision still uses the port's rectangular unit geometry, rather than Flash pixels.
use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatusEffects {
    pub fire: u32,
    pub acid: u32,
    pub ice: u32,
    pub zap: u32,
    pub frozen: u32,
    /// Dormant source sCrap: none of the exported gun definitions enables it.
    pub crap: u32,
    pub dodge: u32,
    ice_buildup: u32,
    pub focus_ticks: u32,
    pub rage_ticks: u32,
    pub tag: u32,
    pub invisibility: f64,
    pub stealth_delay: u32,
    pub regen_boost: u32,
    pub crit_boost: u32,
    /// Status.sCritBoost2, refreshed by Inspire every fifteen status ticks.
    pub inspire_boost: u32,
    pub aim_boost: u32,
    pub reflect: u32,
    pub element: u32,
    pub stealth: u32,
    pub aimbot: u32,
    pub wallhack: u32,
    pub akimbo: u32,
    fire_owner: usize,
    acid_owner: usize,
    beam: Option<(usize, bool, u32)>,
}
impl StatusEffects {
    /// sFireBeam / sIceBeam countdown: (fire, ticks left), for lineCont art.
    pub fn beam(&self) -> Option<(bool, u32)> {
        self.beam.map(|(_, fire, ticks)| (fire, ticks))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn arena() -> World {
        let (w, h) = (1200, 400);
        let mut pixels = vec![0; w * h * 4];
        for y in 300..h {
            for x in 0..w {
                pixels[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&[90, 90, 90, 255]);
            }
        }
        let mut world = World::new(
            CollisionMask::new(w as u32, h as u32, pixels),
            vec![Vec2::new(100., 299.), Vec2::new(400., 299.)],
            vec![],
        );
        world.configure(MatchConfig {
            team_size: 1,
            enemy_team_size: 1,
            score_limit: 999,
            ..MatchConfig::default()
        });
        for u in &mut world.units {
            u.spawn_ticks = 0;
            u.armor = 0.;
        }
        world
    }
    fn prepare(world: &mut World, hero: HeroConfig) {
        world.units[0].configure_hero(hero);
        world.units[0].spawn_ticks = 0;
        world.units[0].aim = world.units[1].shoulder();
    }
    fn plain_gun() -> WeaponStats {
        let mut gun = weapon(WeaponId::P99);
        gun.no_crit = true;
        gun.no_head = true;
        gun.fire = 0.;
        gun.acid = 0.;
        gun.ice = 0.;
        gun.zap = 0.;
        gun
    }
    #[test]
    fn lethal_explosion_captures_its_own_force_and_origin() {
        let mut w = arena();
        let mut gun = plain_gun();
        gun.splash = 100.;
        gun.corpse_force = 31.;
        gun.body_break = 0.4;
        let origin = Vec2::new(430., 240.);
        w.weapon_hit_at(1, 0, gun, 9999., false, origin);
        assert!(w.events.iter().any(|event| matches!(event,
            Event::Death { unit: 1, impact, .. } if *impact == CorpseImpact {
                force: 31., break_chance: 0.4, explosion: Some(origin), headshot: false,
            }
        )));
        assert_eq!(w.impact_origin, None);
    }

    fn named(name: &str) -> WeaponId {
        WeaponId::catalog()
            .into_iter()
            .find(|id| id.stats(0, 0, 0).name == name)
            .unwrap()
    }
    /// Unit 0 holds `name` and shoots right; unit 1 survives, cannot act and
    /// stands `gap` pixels away.
    fn duel(name: &str, skills: &[&str], gap: f64) -> World {
        let mut w = arena();
        w.units[0].configure_hero(HeroConfig {
            primary: named(name),
            skills: skills.iter().map(|s| s.to_string()).collect(),
            ..HeroConfig::default()
        });
        w.units[1].configure_hero(HeroConfig {
            no_shoot: true,
            ..HeroConfig::default()
        });
        w.units[1].pos.x = w.units[0].pos.x + gap;
        w
    }
    /// One tick with the trigger held; returns that tick's events.
    fn hold(w: &mut World) -> Vec<Event> {
        for u in &mut w.units {
            u.spawn_ticks = 0;
            u.armor = 0.;
            u.hp = 1e9;
        }
        w.units[1].status.frozen = 90;
        let aim = Vec2::new(w.units[0].pos.x + 700., w.units[0].shoulder().y);
        w.step(Input {
            fire: true,
            aim,
            ..Input::default()
        });
        w.events.clone()
    }
    fn shot_ticks(w: &mut World, ticks: usize) -> Vec<usize> {
        (0..ticks)
            .filter(|_| hold(w).iter().any(|e| matches!(e, Event::Shot { .. })))
            .collect()
    }
    fn impacts(events: &[Event]) -> Vec<(BulletImpactTarget, Vec2, Vec2)> {
        events
            .iter()
            .filter_map(|event| match event {
                Event::BulletImpact {
                    target,
                    pos,
                    effect_pos,
                    ..
                } => Some((target.clone(), *pos, *effect_pos)),
                _ => None,
            })
            .collect()
    }
    #[test]
    fn burst_module_fires_at_source_ticks_for_guns_and_melee() {
        // Guns.as counts burstDelay down in the shooting frame itself.
        for name in ["TAC 45", "Katana"] {
            let mut w = duel(name, &["burst"], 900.);
            assert_eq!(shot_ticks(&mut w, 7), [0, 2, 5], "{name}");
        }
    }
    #[test]
    fn auto_trigger_turns_a_native_burst_gun_into_steady_fire() {
        let burst = duel("ARX 160", &[], 900.);
        assert!(burst.units[0].gun_stats().burst > 0);
        let auto = duel("ARX 160", &["auto"], 900.);
        let gun = auto.units[0].gun_stats();
        assert!(gun.automatic);
        assert_eq!(gun.burst, 0);
    }
    #[test]
    fn a_jammed_shot_still_flashes_and_ejects_its_casing() {
        for seed in 0..400 {
            let mut w = duel("AK12", &[], 900.);
            w.units[0].hero.primary_rarity = 4;
            assert!(w.units[0].gun_stats().jam > 0.);
            w.set_seed(seed);
            let events = hold(&mut w);
            if !events
                .iter()
                .any(|e| matches!(e, Event::BigText { id: "jam", .. }))
            {
                continue;
            }
            assert!(events.iter().any(|e| matches!(e, Event::Shell { .. })));
            assert!(events
                .iter()
                .any(|e| matches!(e, Event::FireFlash { unit: 0, .. })));
            assert!(!events.iter().any(|e| matches!(e, Event::Muzzle { .. })));
            return;
        }
        panic!("no seed jammed the AK12");
    }
    #[test]
    fn a_point_blank_projectile_hits_on_creation_and_in_its_first_frame() {
        for (name, clear) in [("SMAWG", 300.), ("Flame Thrower", 110.)] {
            let mut w = duel(name, &[], 18.);
            let hits = impacts(&hold(&mut w));
            assert_eq!(hits.len(), 2, "{name}: {hits:?}");
            let mut w = duel(name, &[], clear);
            let mut total = impacts(&hold(&mut w)).len();
            assert_eq!(total, 0, "{name} reached {clear}px at once");
            w.units[0].ammo = 0;
            for _ in 0..12 {
                hold(&mut w);
                total += impacts(&w.events).len();
            }
            assert_eq!(total, 1, "{name}");
        }
    }
    #[test]
    fn flames_burn_out_where_they_hit() {
        let mut w = duel("Flame Thrower", &[], 100.);
        for _ in 0..12 {
            let events = hold(&mut w);
            if let Some((_, pos, _)) = impacts(&events).first() {
                assert!(events
                    .iter()
                    .any(|e| matches!(e, Event::EffectAt { pos: at, id: "FT", .. } if at == pos)));
                return;
            }
        }
        panic!("the flame never hit");
    }
    #[test]
    fn a_reflecting_target_sparks_at_the_contact_point() {
        let mut w = duel("XM8A1", &[], 200.);
        w.units[1].status.reflect = 90;
        // Only shots at the side the target aims at bounce.
        w.units[1].aim = w.units[0].shoulder();
        let events = hold(&mut w);
        let contact = impacts(&events)
            .into_iter()
            .map(|(_, pos, _)| pos)
            .find(|pos| pos.x > w.units[0].pos.x + 150.);
        let contact = contact.expect("the shot reached the target");
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Effect { pos, id: "bulletspark", .. } if *pos == contact
        )));
    }
    #[test]
    fn corpses_stop_rockets_one_step_back_and_hold_sticky_grenades() {
        let run = |name: &str, ticks: usize| {
            let mut w = duel(name, &[], 900.);
            let corpse = Vec2::new(w.units[0].pos.x + 200., w.units[0].shoulder().y);
            (0..ticks).find_map(|tick| {
                if tick > 0 {
                    w.units[0].ammo = 0;
                }
                w.corpses = vec![corpse];
                impacts(&hold(&mut w))
                    .into_iter()
                    .find(|hit| hit.0 == BulletImpactTarget::Corpse)
                    .map(|hit| (tick, hit))
            })
        };
        let (_, (_, pos, effect)) = run("SMAWG", 30).unwrap();
        assert!(((pos.x - effect.x).hypot(pos.y - effect.y) - 5.).abs() < 0.2);
        let (tick, _) = run("GL06", 80).unwrap();
        assert!(tick >= 45, "GL06 went off on contact, tick {tick}");
    }
    #[test]
    fn turrets_smoke_and_hit_with_their_own_effects() {
        for (streak, weapon) in [("dualtur", "turret"), ("rockettur", "sentry")] {
            let mut w = arena();
            w.units[0].configure_hero(HeroConfig {
                streak: Some(streak.into()),
                no_shoot: true,
                ..HeroConfig::default()
            });
            w.units[1].configure_hero(HeroConfig {
                no_shoot: true,
                ..HeroConfig::default()
            });
            w.units[1].pos.x = w.units[0].pos.x + 200.;
            w.units[0].spawn_ticks = 0;
            w.units[0].streak_charge = 99.;
            assert!(w.activate_skill(0));
            let (mut smoke, mut hit) = (false, false);
            for _ in 0..90 {
                w.units[1].spawn_ticks = 0;
                w.units[1].hp = 1e9;
                w.units[1].status.frozen = 90;
                w.step(Input::default());
                for event in &w.events {
                    match event {
                        Event::Muzzle { weapon: id, .. } => {
                            assert_eq!(*id, weapon);
                            smoke = true;
                        }
                        Event::BulletImpact { weapon: id, .. } => {
                            assert_eq!(*id, weapon);
                            hit = true;
                        }
                        _ => {}
                    }
                }
            }
            assert!(smoke && hit, "{weapon}: smoke {smoke}, hit {hit}");
        }
    }
    #[test]
    fn countdown_uses_actual_player_aim_and_does_not_fire() {
        let mut w = arena();
        w.config.start_delay_ticks = 90;
        let pos = w.units[0].pos;
        w.step(Input {
            aim: Vec2::new(pos.x + 300., pos.y - 50.),
            fire: true,
            ..Input::default()
        });
        assert!(!w.units[0].facing_left);
        for _ in 0..6 {
            w.step(Input {
                aim: Vec2::new(pos.x - 300., pos.y - 50.),
                fire: true,
                ..Input::default()
            });
        }
        assert!(w.units[0].facing_left);
        assert!(!w
            .events
            .iter()
            .any(|event| matches!(event, Event::Shot { .. })));
    }
    #[test]
    fn visual_status_retains_final_tick_and_boots_rage_lingers_after_healing() {
        let mut w = arena();
        w.units[0].status.fire = 1;
        w.units[0].status.crit_boost = 1;
        w.update_abilities();
        assert_eq!(w.units[0].status.fire, 0);
        assert_eq!(w.units[0].status.crit_boost, 0);
        let visual = w.units[0].status_visual.as_ref().unwrap();
        assert_eq!(visual.fire, 1);
        assert_eq!(visual.crit_boost, 1);
        w.update_abilities();
        assert_eq!(w.units[0].status_visual.as_ref().unwrap().fire, 0);
        w.units[0].hero.skills.push("boots".into());
        w.units[0].hp = w.units[0].hp_max * 0.3;
        w.update_abilities();
        assert_eq!(w.units[0].status.rage_ticks, 5);
        assert_eq!(w.units[0].status_visual.as_ref().unwrap().rage_ticks, 0);
        w.units[0].hp = w.units[0].hp_max;
        for expected in (1..=5).rev() {
            w.update_abilities();
            assert_eq!(
                w.units[0].status_visual.as_ref().unwrap().rage_ticks,
                expected
            );
            assert_eq!(w.units[0].status.rage_ticks, expected - 1);
        }
        w.units[0].reset_status();
        assert!(w.units[0].status_visual.is_none());
    }
    fn hp_after_hit(w: &mut World, victim: usize, attacker: usize, amount: f64) -> f64 {
        w.units[victim].hp = 1000.;
        w.units[victim].hp_max = 1000.;
        w.units[victim].armor = 0.;
        w.weapon_hit(victim, attacker, plain_gun(), amount, false);
        1000. - w.units[victim].hp
    }
    #[test]
    fn corpses_stop_bullets_and_receive_hit_corpse_impulses() {
        let mut w = arena();
        prepare(&mut w, HeroConfig::default());
        w.units[0].recoil = 0.;
        let hp = w.units[1].hp;
        // A ragdoll torso between the shooter (x100) and the target (x400).
        w.corpses = vec![Vec2::new(250., w.units[0].shoulder().y)];
        w.fire(0);
        assert_eq!(w.units[1].hp, hp, "the corpse absorbs the shot");
        assert!(w
            .events
            .iter()
            .any(|e| matches!(e, Event::CorpseHit { corpse: 0, .. })));
        w.corpses.clear();
        w.events.clear();
        w.fire(0);
        assert!(!w
            .events
            .iter()
            .any(|e| matches!(e, Event::CorpseHit { .. })));
    }
    #[test]
    fn difficulty_is_a_truncated_uint_like_unit_diff() {
        let mut w = arena();
        for (level, expected) in [(1, 60.), (15, 60.), (29, 60.), (30, 100.), (31, 100.)] {
            w.units[1].hero.level = level;
            assert!(
                (hp_after_hit(&mut w, 0, 1, 100.) - expected).abs() < 1e-9,
                "level {level}"
            );
        }
    }
    #[test]
    fn campaign_bots_hit_player_team_like_the_player() {
        let mut w = arena();
        w.config.mode = GameMode::TeamDeathmatch;
        w.units
            .push(Unit::new(Vec2::new(200., 299.), w.units[0].team));
        let ally = w.units.len() - 1;
        w.units[ally].spawn_ticks = 0;
        w.units[1].hero.level = 1;
        assert!((hp_after_hit(&mut w, ally, 1, 100.) - 70.).abs() < 1e-9);
        w.config.campaign = true;
        assert!((hp_after_hit(&mut w, ally, 1, 100.) - 60.).abs() < 1e-9);
    }
    #[test]
    fn juggernaut_takes_less_damage_and_grows() {
        let mut w = arena();
        w.units[1].hero.level = 30;
        w.set_juggernaut(0);
        assert_eq!(w.units[0].jug_scale, 0.3);
        assert_eq!(w.units[1].jug_scale, 0.);
        assert!((hp_after_hit(&mut w, 0, 1, 100.) - 70.).abs() < 1e-9);
    }
    #[test]
    fn bevelled_ledge_stays_upright_but_real_slopes_still_tilt() {
        let settle = |surface: &dyn Fn(usize) -> Option<usize>, x0: f64| {
            let (w, h) = (1200, 400);
            let mut pixels = vec![0; w * h * 4];
            for x in 0..w {
                if let Some(top) = surface(x) {
                    for y in top..h {
                        pixels[(y * w + x) * 4..(y * w + x) * 4 + 4]
                            .copy_from_slice(&[90, 90, 90, 255]);
                    }
                }
            }
            let mut world = World::new(
                CollisionMask::new(w as u32, h as u32, pixels),
                vec![Vec2::new(100., 299.), Vec2::new(150., 299.)],
                vec![],
            );
            world.reset();
            let top = surface(x0 as usize).unwrap() as f64;
            world.units[0].pos = Vec2::new(x0, top - 1.);
            world.units[0].vel = Vec2::default();
            world.units[0].spawn_ticks = 0;
            for _ in 0..20 {
                world.step(Input::default());
            }
            let u = &world.units[0];
            assert!(u.grounded, "x0={x0} pos={:?}", u.pos);
            world.units[0].rotation
        };
        // Flat platform to x=500 with an 8px 45-degree lip.
        let ledge = |x: usize| match x {
            0..=499 => Some(300),
            500..=507 => Some(300 + x - 499),
            _ => None,
        };
        assert!(settle(&ledge, 497.).abs() < 0.5);
        // A long 1-in-3 slope keeps the source tilt.
        let slope = |x: usize| Some(100 + x / 3);
        assert!(settle(&slope, 600.) > 5.);
    }
    #[test]
    fn beam_countdown_hits_once_and_keeps_drawing_to_zero() {
        let mut w = arena();
        w.units[0].hero.streak = Some("firebeam".into());
        w.units[0].streak_charge = 99.;
        assert!(w.activate_skill(0));
        let mut seen = vec![];
        for _ in 0..95 {
            w.step(Input::default());
            seen.push(w.units[1].status.beam().map(|b| b.1));
        }
        assert!(seen.contains(&Some(0)));
        assert_eq!(seen.last(), Some(&None));
        assert!(w.units[1].status.fire > 0);
    }
    #[test]
    fn timed_streak_preserves_charge_while_active_and_clears_it_on_expiry() {
        for (id, ticks) in [
            ("akimbo", 210),
            ("aimbot", 240),
            ("wallhack", 240),
            ("mirror", 210),
            ("element", 210),
            ("heal", 240),
            ("critboost", 240),
            ("rofboost", 240),
            ("firebeam", 105),
            ("icebeam", 105),
        ] {
            let mut w = arena();
            w.units[0].hero.streak = Some(id.into());
            w.units[0].streak_charge = 5.;
            assert!(w.activate_skill(0), "{id}");
            assert_eq!(
                w.units[0].streak_ticks, ticks,
                "{id}: Unit.useKillstreak timer"
            );
            assert_eq!(
                w.units[0].streak_charge, 5.,
                "{id}: Score.addStreak does not spend on activation"
            );
            assert!(!w.units[0].streak_ready());
            w.reward_kill(0);
            assert_eq!(
                w.units[0].streak_charge, 6.,
                "{id}: active kills still enter the source counter"
            );
            w.units[0].streak_ticks = 1;
            w.update_abilities();
            assert_eq!(w.units[0].streak_ticks, 0, "{id}");
            assert_eq!(
                w.units[0].streak_charge, 0.,
                "{id}: endKillstreak resets the counter"
            );
        }
    }
    #[test]
    fn human_death_ends_active_streak_even_with_muscle_memory() {
        let mut w = arena();
        w.units[0].hero.streak = Some("mirror".into());
        w.units[0].hero.skills.push("streak2".into());
        w.units[0].streak_charge = 4.;
        assert!(w.activate_skill(0));
        assert_eq!(w.units[0].streak_ticks, 210);
        w.kill(0, 1);
        assert_eq!(
            w.units[0].streak_ticks, 0,
            "Unit.die calls endKillstreak for the human"
        );
        assert_eq!(w.units[0].streak_charge, 0.);
        assert!(w.units[0].dead);
    }
    #[test]
    fn beam_impacts_emit_the_original_effect_once_at_two_ticks() {
        for (fire, id) in [(true, "explosionTiny"), (false, "bulletsparkIce")] {
            let mut w = arena();
            w.units[1].status.beam = Some((0, fire, 3));
            w.update_abilities();
            assert_eq!(
                w.events
                    .iter()
                    .filter(|e| matches!(e, Event::Effect { id: effect, .. } if *effect == id))
                    .count(),
                1
            );
            w.events.clear();
            w.update_abilities();
            assert!(!w.events.iter().any(|e| matches!(e, Event::Effect { .. })));
        }
    }
    #[test]
    fn end_timeline_continues_combat_and_corpses_without_changing_results() {
        let mut w = arena();
        w.finished = true;
        let standings: Vec<_> = w
            .units
            .iter()
            .map(|u| (u.score, u.kills, u.deaths, u.headshots, u.streak_charge))
            .collect();
        // Ordinary step/damage calls remain locked once the match is over.
        assert!(!w.damage_result(1, 0, 100000., true));
        w.post_match = true;
        assert!(w.damage_result(1, 0, 100000., true));
        w.post_match = false;
        assert!(w.units[1].dead);
        assert!(w.events.iter().any(|e| matches!(
            e,
            Event::Death {
                unit: 1,
                attacker: 0,
                ..
            }
        )));
        assert!(!w
            .events
            .iter()
            .any(|e| matches!(e, Event::KillFeed { .. } | Event::Achievement { .. })));
        assert_eq!(
            standings,
            w.units
                .iter()
                .map(|u| (u.score, u.kills, u.deaths, u.headshots, u.streak_charge))
                .collect::<Vec<_>>()
        );
        let tick = w.tick;
        w.step_after_end(Input::default());
        assert_eq!(w.tick, tick + 1);
        assert_eq!(w.units[1].respawn_ticks, 149);
    }
    #[test]
    fn end_arena_keeps_pickups_and_objectives_running_but_scorebar_is_a_snapshot() {
        let mut w = arena();
        w.config.mode = GameMode::Domination;
        w.tick = 90;
        let pos = w.units[0].pos;
        w.units[0].hp = 10.;
        w.pickups = vec![Pickup::new(pos, PickupKind::Health, 90)];
        w.holdpoints = vec![HoldPoint {
            pos,
            owner: None,
            flag_position: -11.,
            captured_by: None,
        }];
        w.finish(Some((0, None)));
        let table = w.end_scoreboard.clone().unwrap();
        w.post_match = true;
        w.update_pickups();
        w.update_objectives();
        w.post_match = false;
        assert!(w.units[0].hp > 10.);
        assert_eq!(w.pickups[0].taken_ticks, 89);
        assert_eq!(w.holdpoints[0].owner, Some(0));
        assert_eq!(w.units[0].score, 1);
        assert_eq!(w.winner, Some(0));
        assert_eq!(w.end_scoreboard.as_ref(), Some(&table));
        assert_eq!(table.rows[0].1, 0);
    }
    #[test]
    fn beams_lock_each_other_out_for_120_ticks() {
        let mut w = arena();
        for unit in [0, 1] {
            w.units[unit].hero.streak = Some("firebeam".into());
            w.units[unit].streak_charge = 99.;
        }
        assert!(w.activate_skill(0));
        assert_eq!(w.beam_delay, 120);
        assert!(!w.activate_skill(1));
        w.beam_delay = 0;
        assert!(w.activate_skill(1));
    }
    #[test]
    fn confidence_raises_max_health_like_status_reset() {
        let base = HeroConfig::default();
        let mut plain = Unit::new(Vec2::default(), 0);
        plain.configure_hero(base.clone());
        let mut brave = Unit::new(Vec2::default(), 0);
        brave.configure_hero(HeroConfig {
            skills: vec!["sacrifice".into()],
            ..base
        });
        assert!((brave.hp_max - plain.hp_max * 1.1).abs() < 1e-9);
        assert_eq!(brave.hp, brave.hp_max);
    }
    #[test]
    fn all_nine_class_ranges_and_readiness_match_source() {
        assert_eq!(
            ClassId::ALL.map(|c| c.stats(1, 400).health),
            [85., 90., 130., 105., 70., 75., 90., 80., 115.]
        );
        assert_eq!(
            ClassId::ALL.map(|c| c.stats(30, 400).health),
            [185., 205., 300., 230., 140., 150., 195., 160., 255.]
        );
        assert_eq!(ClassId::Ninja.stats(30, 400).critical, 40.);
        assert_eq!(ClassId::Engineer.stats(1, 250).health, 68.);
        let h = HeroConfig {
            class: ClassId::Engineer,
            level: 2,
            captain: true,
            ..HeroConfig::default()
        };
        assert_eq!(h.stats().health, 102.);
        assert_eq!(h.stats().armor, 90.);
        assert_eq!(ClassId::from_id("akq"), Some(ClassId::Knight));
    }
    #[test]
    fn all_source_catalog_ids_round_trip_and_distinct_weapon_stats_survive() {
        let catalog = WeaponId::catalog();
        assert_eq!(catalog.len(), 57);
        assert_eq!(catalog.iter().filter(|id| id.family() < 11).count(), 55);
        let mut names = std::collections::HashSet::new();
        for id in catalog {
            assert!(names.insert(id.name()));
            assert_eq!(WeaponId::from_name(id.name()), Some(id));
            assert!(id.stats(1, 0, 0).damage > 0.);
        }
        assert!(WeaponId::from_name("RPG").is_none());
        assert_eq!(
            WeaponId::from_name("L115").unwrap().stats(1, 0, 0).damage,
            70.
        );
        assert_eq!(WeaponId::from_name("SAW").unwrap().capacity(), 80);
    }
    #[test]
    fn source_gun_level_rarity_upgrade_and_perfect_effects_are_effective() {
        let base = WeaponId::P99.stats(1, 0, 0);
        let upgraded = WeaponId::P99.stats(30, 3, 1 | 8);
        assert!((upgraded.damage - base.damage * 1.1 * 1.1 * 2.5).abs() < 1e-9);
        assert_eq!(upgraded.capacity, 13);
        assert_eq!(upgraded.head_damage, 0.5);
        assert_eq!(
            WeaponId::from_name("Five Seven")
                .unwrap()
                .stats(1, 3, 0)
                .burst,
            5
        );
        assert_eq!(
            WeaponId::from_name("MTS 255").unwrap().stats(1, 3, 0).fire,
            1.
        );
    }
    #[test]
    fn explicit_hero_stats_loadout_and_traits_survive_respawn() {
        let mut w = arena();
        let hero = HeroConfig {
            class: ClassId::Juggernaut,
            level: 30,
            primary: WeaponId::Katana,
            secondary: WeaponId::Vector,
            skills: vec!["streak2".into()],
            ..HeroConfig::default()
        };
        prepare(&mut w, hero.clone());
        assert_eq!(w.units[0].hp, 300.);
        assert_eq!(w.units[0].armor, 0.);
        assert_eq!(w.units[0].armor_max, 150.);
        // Muscle Memory keeps a bot's streak; Unit.die still ends the human's.
        w.controlled_unit = 1;
        w.units[0].streak_charge = 2.5;
        w.kill(0, 1);
        w.respawn(0);
        assert_eq!(w.units[0].hero, hero);
        assert_eq!(w.units[0].streak_charge, 2.5);
        w.controlled_unit = 0;
        w.kill(0, 1);
        w.respawn(0);
        assert_eq!(w.units[0].streak_charge, 0.);
        assert_eq!(w.units[0].loadout, [WeaponId::Katana, WeaponId::Vector]);
    }
    #[test]
    fn rocket_requires_travel_then_explodes_and_hurts_enemy() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::Smawg,
                ..HeroConfig::default()
            },
        );
        w.units[0].recoil = 0.;
        w.fire(0);
        assert_eq!(w.units[1].hp, 85.);
        assert_eq!(w.projectiles.len(), 1);
        for _ in 0..6 {
            w.update_projectiles();
        }
        assert!(w.units[1].dead);
        assert!(w.projectiles.is_empty());
        assert!(w
            .events
            .iter()
            .any(|e| matches!(e, Event::Explosion { .. })));
    }
    #[test]
    fn shotgun_uses_five_pellets_for_one_round_and_melee_uses_no_ammo() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::R870,
                ..HeroConfig::default()
            },
        );
        w.fire(0);
        assert_eq!(w.tracers.len(), 5);
        assert_eq!(w.units[0].ammo, 7);
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::Katana,
                ..HeroConfig::default()
            },
        );
        w.units[1].hp = 85.;
        w.units[1].dead = false;
        w.units[1].pos.x = 170.;
        w.units[0].aim = w.units[1].shoulder();
        w.fire(0);
        assert_eq!(w.units[0].ammo, 0);
        assert!(w.units[1].hp < 85.);
    }
    #[test]
    fn direct_rays_and_melee_pass_allies_in_every_team_mode_and_both_teams() {
        for mode in [
            GameMode::TeamDeathmatch,
            GameMode::TeamGunGame,
            GameMode::CaptureTheFlag,
            GameMode::Domination,
            GameMode::OneManArmy,
        ] {
            for team in [0, 1] {
                for friendly_fire in [false, true] {
                    for id in WeaponId::catalog() {
                        for rarity in 0..6 {
                            let mut gun = id.stats(1, rarity, 0);
                            if gun.is_projectile() {
                                continue;
                            }
                            let mut w = arena();
                            w.config.mode = mode;
                            w.config.friendly_fire = friendly_fire;
                            w.units[0].team = team;
                            w.units[1].team = 1 - team;
                            let mut ally = Unit::new(Vec2::new(200., 299.), team);
                            ally.spawn_ticks = 0;
                            ally.armor = 0.;
                            // A reflecting ally must not intercept or reflect the ray either.
                            ally.status.reflect = 200;
                            ally.aim = w.units[0].shoulder();
                            w.units.push(ally);
                            gun.splash = 0.; // Test direct collision independently of splash.
                            w.trace_ray(0, id, gun, Vec2::new(100., 254.), 0., 600., 1., false);
                            assert_eq!(
                                w.units[2].hp,
                                85.,
                                "{mode:?} team={team} {} rarity={rarity}",
                                id.name()
                            );
                            assert!(
                                w.units[1].hp < 85.,
                                "{mode:?} team={team} {} rarity={rarity}",
                                id.name()
                            );
                            assert_eq!(w.tracers.len(), 1);
                            assert!(w.tracers[0].to.x > 300.);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn spawn_protected_enemies_intercept_rays_without_damage_or_status() {
        let mut w = arena();
        w.units[0].hero.skills.push("tag".into());
        w.units[1].spawn_ticks = 30;
        let mut behind = Unit::new(Vec2::new(500., 299.), 1);
        behind.spawn_ticks = 0;
        behind.armor = 0.;
        w.units.push(behind);
        w.fire_ray(0, WeaponId::Xm8a1, Vec2::new(100., 254.), 0., 600., 50.);
        assert_eq!(w.units[1].hp, 85.);
        assert_eq!(w.units[2].hp, 85.);
        assert!(w.tracers[0].to.x < 400.);
        assert_eq!(w.units[1].status, StatusEffects::default());
    }
    #[test]
    fn spawn_protected_enemies_intercept_every_projectile_form() {
        let mut kinds = std::collections::HashSet::new();
        for id in WeaponId::catalog() {
            for rarity in 0..6 {
                if !id.stats(1, rarity, 0).is_projectile() {
                    continue;
                }
                let mut w = arena();
                prepare(
                    &mut w,
                    HeroConfig {
                        primary: id,
                        primary_rarity: rarity,
                        ..HeroConfig::default()
                    },
                );
                w.units[1].spawn_ticks = 30;
                w.fire(0);
                for p in &mut w.projectiles {
                    kinds.insert(p.stats.projectile);
                    p.pos = Vec2::new(400., 254.);
                    p.velocity = Vec2::new(5., 0.);
                    p.stats.splash = 0.;
                }
                w.update_projectiles();
                assert_eq!(w.units[1].hp, 85., "{} rarity={rarity}", id.name());
                assert!(
                    w.projectiles
                        .iter()
                        .all(|p| p.stuck && p.stuck_to == Some(1)),
                    "{} rarity={rarity}: enemy must absorb or catch projectile",
                    id.name()
                );
            }
        }
        assert_eq!(kinds.len(), 5);
    }
    #[test]
    fn every_projectile_form_passes_allies_without_sticking_or_detonating() {
        let mut kinds = std::collections::HashSet::new();
        for team in [0, 1] {
            for id in WeaponId::catalog() {
                for rarity in 0..6 {
                    if !id.stats(1, rarity, 0).is_projectile() {
                        continue;
                    }
                    let mut w = arena();
                    prepare(
                        &mut w,
                        HeroConfig {
                            primary: id,
                            primary_rarity: rarity,
                            ..HeroConfig::default()
                        },
                    );
                    w.units[0].team = team;
                    w.units[1].team = 1 - team;
                    let mut ally = Unit::new(Vec2::new(200., 299.), team);
                    ally.spawn_ticks = 0;
                    ally.armor = 0.;
                    w.units.push(ally);
                    w.units[0].recoil = 0.;
                    w.fire(0);
                    assert!(!w.projectiles.is_empty(), "{} rarity={rarity}", id.name());
                    for p in &mut w.projectiles {
                        kinds.insert(p.stats.projectile);
                        p.pos = Vec2::new(200., 254.);
                        p.velocity = Vec2::new(5., 0.);
                        p.stats.splash = 0.;
                    }
                    let count = w.projectiles.len();
                    w.update_projectiles();
                    assert_eq!(
                        w.units[2].hp,
                        85.,
                        "team={team} {} rarity={rarity}",
                        id.name()
                    );
                    assert_eq!(
                        w.projectiles.len(),
                        count,
                        "team={team} {} rarity={rarity}",
                        id.name()
                    );
                    assert!(w
                        .projectiles
                        .iter()
                        .all(|p| !p.stuck && p.stuck_to.is_none()));
                    assert!(!w
                        .events
                        .iter()
                        .any(|e| matches!(e, Event::Explosion { .. })));
                }
            }
        }
        assert_eq!(kinds.len(), 5);
    }
    #[test]
    fn free_for_all_direct_hits_still_hit_units_with_the_same_team_number() {
        for mode in [GameMode::Deathmatch, GameMode::GunGame] {
            let mut w = arena();
            w.config.mode = mode;
            w.config.friendly_fire = false;
            w.units[1].team = w.units[0].team;
            w.fire_ray(0, WeaponId::Xm8a1, Vec2::new(100., 254.), 0., 600., 1.);
            assert!(w.units[1].hp < 85.);
        }
    }
    #[test]
    fn killfeed_keeps_lethal_projectile_weapon_after_shooter_swaps_equipment() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::Smawg,
                ..HeroConfig::default()
            },
        );
        w.units[0].recoil = 0.;
        w.fire(0);
        World::equip(&mut w.units[0], WeaponId::P99);
        for _ in 0..6 {
            w.update_projectiles();
        }
        assert!(w.events.contains(&Event::KillFeed {
            unit: 1,
            attacker: 0,
            weapon: Some(WeaponId::Smawg.name()),
        }));
        assert_eq!(
            w.events
                .iter()
                .filter(|e| matches!(e, Event::KillFeed { unit: 1, .. }))
                .count(),
            1
        );
        let mut hazard = arena();
        hazard.kill(0, 0);
        assert!(hazard.events.contains(&Event::KillFeed {
            unit: 0,
            attacker: 0,
            weapon: None
        }));
    }
    #[test]
    fn bot_direct_fire_passes_its_own_teammates_and_hits_opposing_player() {
        let mut w = arena();
        w.units[0].pos.x = 400.;
        w.units[1].pos.x = 100.;
        let mut ally = Unit::new(Vec2::new(200., 299.), 1);
        ally.spawn_ticks = 0;
        ally.armor = 0.;
        w.units.push(ally);
        w.fire_ray(1, WeaponId::Xm8a1, Vec2::new(100., 254.), 0., 600., 1.);
        assert_eq!(w.units[2].hp, 85.);
        assert!(w.units[0].hp < 85.);
    }
    #[test]
    fn medic_streaks_affect_only_live_allies_and_heal_on_three_tick_cadence() {
        let mut w = arena();
        w.config.team_size = 2;
        w.reset();
        for u in &mut w.units {
            u.spawn_ticks = 0;
            u.hp = 10.;
            u.armor = 0.;
        }
        prepare(
            &mut w,
            HeroConfig {
                streak: Some("armor".into()),
                ..HeroConfig::default()
            },
        );
        w.units[0].streak_charge = 3.;
        assert!(w.activate_skill(0));
        assert_eq!(w.units[1].armor, 75.);
        assert_eq!(w.units[2].armor, 0.);
        w.units[0].hero.streak = Some("heal".into());
        w.units[0].streak_charge = 4.;
        assert!(w.activate_skill(0));
        w.tick = 3;
        w.update_abilities();
        assert_eq!(w.units[1].hp, 10.85);
        assert_eq!(w.units[2].hp, 10.);
    }
    #[test]
    fn elemental_damage_ticks_and_proof_expiry_match_source_timers() {
        let mut w = arena();
        w.units[1].status.fire = 60;
        w.units[1].status.fire_owner = 0;
        w.units[1].hero.trait_id = Some("proof".into());
        w.tick = 10;
        w.update_abilities();
        assert_eq!(w.units[1].status.fire, 58);
        assert_eq!(w.units[1].hp, 84.);
    }
    #[test]
    fn streak_charge_uses_source_perks_and_gunplay_reloads_other_weapon() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                secondary: WeaponId::Xm8a1,
                trait_id: Some("gunplay".into()),
                streak: Some("critboost".into()),
                skills: vec!["streak1".into(), "streak2".into()],
                streak_multiplier: 2.,
                ..HeroConfig::default()
            },
        );
        w.units[0].inventory[1][0] = 0;
        w.reward_kill(0);
        assert_eq!(w.units[0].inventory[1][0], 30);
        assert!((w.units[0].streak_charge - 1.2).abs() < 1e-9);
    }
    #[test]
    fn gunplay_fills_the_equipped_modified_clip_and_keeps_active_weapon() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                secondary: WeaponId::R870,
                secondary_upgrades: 8,
                skills: vec!["ammo1".into()],
                trait_id: Some("gunplay".into()),
                ..HeroConfig::default()
            },
        );
        let u = &mut w.units[0];
        u.weapon_slot = 1;
        let capacity = u.gun_stats().capacity;
        u.weapon_slot = 0;
        assert!(capacity > WeaponId::R870.capacity());
        u.inventory[1] = [0, 100];
        let active_ammo = u.ammo;
        w.reward_kill(0);
        assert_eq!(w.units[0].inventory[1], [capacity, 100 - capacity]);
        assert_eq!(w.units[0].weapon_slot, 0);
        assert_eq!(w.units[0].ammo, active_ammo);
    }
    #[test]
    fn ammo_mods_use_final_uint_clip_for_reserves_and_cap_total_at_999() {
        let mut u = Unit::new(Vec2::default(), 0);
        u.configure_hero(HeroConfig {
            primary: WeaponId::Bm9,
            skills: vec!["ammo1".into()],
            ..HeroConfig::default()
        });
        // uint(24 * 1.3) = 31; spare = 31 * 2 (not uint(48 * 1.3)).
        assert_eq!((u.gun_stats().capacity, u.gun_stats().spare), (31, 62));
        u.configure_hero(HeroConfig {
            primary: WeaponId::Tesla,
            skills: vec!["ammo1".into(), "ammo2".into(), "ammo3".into()],
            primary_upgrades: 8,
            ..HeroConfig::default()
        });
        // Tesla 300 -> 390 -> 507, then Bandolier consolidates the uint
        // clipSpare before noClip zeroes it; total is capped at 999.
        assert_eq!((u.gun_stats().capacity, u.gun_stats().spare), (999, 0));
        assert_eq!(u.ammo + u.spare_ammo, 999);
    }
    #[test]
    fn freeze_pauses_reload_and_streak_progress_but_status_buff_still_expires() {
        let mut w = arena();
        w.units[0].ammo = 0;
        w.units[0].spare_ammo = 60;
        w.units[0].reload_ticks = 1;
        w.units[0].streak_ticks = 40;
        w.units[0].status.frozen = 2;
        w.units[0].status.aim_boost = 4;
        for expected in [1, 0] {
            w.step(Input::default());
            assert_eq!(w.units[0].status.frozen, expected);
            assert_eq!(w.units[0].reload_ticks, 1);
            assert_eq!(w.units[0].ammo, 0);
            assert_eq!(w.units[0].streak_ticks, 40);
        }
        assert_eq!(w.units[0].status.aim_boost, 2);
        w.step(Input::default());
        assert_eq!(w.units[0].reload_ticks, 0);
        assert_eq!(w.units[0].ammo, 30);
        assert_eq!(w.units[0].streak_ticks, 39);
    }
    #[test]
    fn frozen_hero_keeps_pose_velocity_aim_and_skill_but_natural_regen_runs() {
        let mut w = arena();
        let u = &mut w.units[0];
        u.status.frozen = 2;
        u.vel = Vec2::new(3., -4.);
        u.hp = 10.;
        u.regen_delay = 0;
        u.streak_charge = 99.;
        let (pos, aim, velocity, animation) = (u.pos, u.aim, u.vel, u.anim_tick);
        w.tick = 8;
        w.step(Input {
            right: true,
            jump: true,
            skill: true,
            aim: Vec2::new(700., 0.),
            ..Input::default()
        });
        let u = &w.units[0];
        assert_eq!(
            (u.pos, u.aim, u.vel, u.anim_tick),
            (pos, aim, velocity, animation)
        );
        assert!(u.hp > 10.);
        assert_eq!(u.streak_charge, 99.);
        assert_eq!(u.status.frozen, 1);
        assert!(!w
            .events
            .iter()
            .any(|e| matches!(e, Event::Skill { unit: 0, .. })));
    }

    #[test]
    fn regen_boost_heals_on_its_final_source_tick() {
        let mut w = arena();
        w.units[0].hp = 10.;
        w.units[0].status.regen_boost = 1;
        w.tick = 3;
        w.update_abilities();
        assert_eq!(w.units[0].hp, 10.85);
        assert_eq!(w.units[0].status.regen_boost, 0);
    }
    #[test]
    fn inspire_refreshes_on_fifteen_tick_cadence_then_lingers_outside_range() {
        let mut w = arena();
        w.units[1].team = w.units[0].team;
        w.units[1].pos.x = w.units[0].pos.x + 100.;
        w.units[1].hero.trait_id = Some("inspire".into());
        w.tick = 14;
        w.update_abilities();
        assert_eq!(w.units[0].status.inspire_boost, 0);
        w.tick = 15;
        w.update_abilities();
        assert_eq!(w.units[0].status.inspire_boost, 15);
        assert_eq!(w.units[1].status.inspire_boost, 0);
        w.units[1].pos.x += 400.;
        for tick in 16..30 {
            w.tick = tick;
            w.update_abilities();
            assert!(w.units[0].status.inspire_boost > 0);
        }
        w.tick = 30;
        w.update_abilities();
        assert_eq!(w.units[0].status.inspire_boost, 0);
    }
    #[test]
    fn temporary_shuriken_weapon_restores_equipment_when_spent() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                streak: Some("shuriken".into()),
                ..HeroConfig::default()
            },
        );
        w.units[0].ammo = 17;
        w.units[0].streak_charge = 3.;
        assert!(w.activate_skill(0));
        assert_eq!(w.units[0].loadout[0], WeaponId::Shuriken);
        w.units[0].ammo = 0;
        w.update_abilities();
        assert_eq!(w.units[0].loadout[0], WeaponId::Xm8a1);
        assert_eq!(w.units[0].ammo, 17);
        assert_eq!(w.units[0].streak_ticks, 0);
        assert_eq!(w.units[0].streak_charge, 0.);
    }
    #[test]
    fn sentry_deploys_then_fires_and_ends_when_owner_dies() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                streak: Some("rockettur".into()),
                ..HeroConfig::default()
            },
        );
        w.units[0].streak_charge = 5.;
        assert!(w.activate_skill(0));
        // Lands, deploys for 33 frames, rescans every 20 and fires along rot.
        for _ in 0..200 {
            w.update_turrets();
            w.update_projectiles();
        }
        assert!(w.turrets[0].active);
        assert!(w.units[1].hp < 85., "hp {}", w.units[1].hp);
        w.units[0].dead = true;
        w.update_turrets();
        assert!(w.turrets.is_empty());
        assert!(w.events.iter().any(|e| matches!(
            e,
            Event::Effect {
                id: "explosionSmall",
                ..
            }
        )));
    }
    #[test]
    fn source_gun_game_tables_use_exact_score_index_and_perfect_variant_stages() {
        let mut w = arena();
        w.configure(MatchConfig {
            mode: GameMode::GunGame,
            score_limit: 10,
            ..MatchConfig::default()
        });
        assert_eq!(w.units[0].loadout[0], WeaponId::P99);
        w.units[0].score = 1;
        w.update_gun_game();
        assert_eq!(w.units[0].loadout[0].name(), "MTAR");
        w.configure(MatchConfig {
            mode: GameMode::GunGame,
            score_limit: 25,
            gun_game_variant: GunGameVariant::Reverse,
            ..MatchConfig::default()
        });
        assert_eq!(w.units[0].loadout[0], WeaponId::Shuriken);
        assert_eq!(w.units[0].hero.primary_rarity, 3);
        w.units[0].score = 24;
        w.update_gun_game();
        assert_eq!(w.units[0].loadout[0], WeaponId::Knife);
        w.configure(MatchConfig {
            mode: GameMode::GunGame,
            score_limit: 20,
            gun_game_variant: GunGameVariant::Rocket,
            ..MatchConfig::default()
        });
        assert_eq!(w.units[0].loadout[0].name(), "Desert Eagle");
        assert_eq!(w.units[0].hero.primary_rarity, 3);
        w.units[0].score = 9;
        w.update_gun_game();
        assert_eq!(w.units[0].loadout[0], WeaponId::Betsy);
        assert_eq!(w.units[0].hero.primary_rarity, 0);
    }
    #[test]
    fn unsupported_skill_and_custom_gun_game_limit_are_explicit() {
        let config = MatchConfig {
            mode: GameMode::GunGame,
            score_limit: 6,
            heroes: vec![HeroConfig {
                skills: vec!["invented_power".into()],
                ..HeroConfig::default()
            }],
            ..MatchConfig::default()
        };
        let warnings = config.source_warnings();
        assert_eq!(warnings.len(), 2);
        assert!(warnings[1].contains("invented_power"));
    }
    #[test]
    fn burst_continues_after_release_on_three_tick_source_timer() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::from_name("Five Seven").unwrap(),
                ..HeroConfig::default()
            },
        );
        w.units[1].spawn_ticks = 999;
        let aim = Vec2::new(800., 250.);
        w.step(Input {
            fire: true,
            aim,
            ..Input::default()
        });
        assert_eq!(w.units[0].ammo, 11);
        for _ in 0..6 {
            w.step(Input {
                aim,
                ..Input::default()
            });
        }
        assert_eq!(w.units[0].ammo, 9);
        assert_eq!(w.units[0].burst_remaining, 0);
    }
    #[test]
    fn source_adrenaline_requires_healthy_start_and_does_not_prevent_next_hit() {
        let mut w = arena();
        w.units[1].hero.skills.push("adren".into());
        w.damage(1, 0, 999., false);
        assert_eq!(w.units[1].hp, 1.);
        assert!(!w.units[1].dead);
        w.damage(1, 0, 2., false);
        assert!(w.units[1].dead);
    }
    #[test]
    fn focus_boosts_next_attack_and_is_reset_by_firing() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                skills: vec!["focus".into()],
                ..HeroConfig::default()
            },
        );
        w.units[0].critical_chance = 0.;
        w.units[0].status.focus_ticks = 31;
        let gun = w.units[0].gun_stats();
        w.weapon_hit(1, 0, gun, 10., false);
        assert_eq!(w.units[1].hp, 72.);
        w.fire(0);
        assert_eq!(w.units[0].status.focus_ticks, 0);
    }
    #[test]
    fn water_regions_extinguish_and_frozen_units_do_not_move() {
        let mut w = arena();
        w.config.map_rules.water.push(Rect {
            x: 50.,
            y: 200.,
            width: 100.,
            height: 120.,
        });
        w.units[0].status.fire = 60;
        w.units[0].status.acid = 60;
        w.units[0].status.frozen = 30;
        w.units[0].vel = Vec2::new(8., -10.);
        let pos = w.units[0].pos;
        w.step(Input {
            right: true,
            fire: true,
            ..Input::default()
        });
        assert_eq!(w.units[0].pos, pos);
        assert_eq!(w.units[0].status.fire, 0);
        assert_eq!(w.units[0].status.acid, 0);
        w.config.map_rules.killboxes.push(Rect {
            x: 50.,
            y: 200.,
            width: 100.,
            height: 120.,
        });
        w.step(Input::default());
        assert!(w.units[0].dead);
    }
    #[test]
    fn reload_perk_boosts_rate_and_butter_retries_without_filling_ammo() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                skills: vec!["reload".into()],
                ..HeroConfig::default()
            },
        );
        w.units[0].ammo = 0;
        w.units[0].reload_ticks = 1;
        w.step(Input::default());
        assert_eq!(w.units[0].ammo, 30);
        assert_eq!(w.units[0].status.rage_ticks, 59);
        w.units[0].hero.skills = vec!["butter".into()];
        w.units[0].ammo = 0;
        w.units[0].reload_ticks = 1;
        loop {
            let before = w.rng;
            if w.random() < 0.07 {
                w.rng = before;
                break;
            }
        }
        w.step(Input::default());
        assert_eq!(w.units[0].ammo, 0);
        assert_eq!(w.units[0].reload_ticks, w.rifle_reload_ticks);
    }
    #[test]
    fn projectile_visuals_and_no_shoot_source_flag_are_effective() {
        assert_eq!(WeaponId::Smawg.projectile_kind(), "Proj_Basic");
        assert_eq!(WeaponId::Smawg.projectile_visual(), "gas_rocket");
        assert_eq!(
            WeaponId::from_name("Freeze Ray")
                .unwrap()
                .projectile_visual(),
            "Ice"
        );
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                no_shoot: true,
                ..HeroConfig::default()
            },
        );
        w.step(Input {
            fire: true,
            aim: Vec2::new(500., 250.),
            ..Input::default()
        });
        assert_eq!(w.units[0].ammo, 30);
        assert!(w
            .events
            .iter()
            .all(|e| !matches!(e, Event::Shot { unit: 0, .. })));
    }
    #[test]
    fn grenade_has_exact_45_tick_source_fuse_even_without_impact() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::Mk32,
                ..HeroConfig::default()
            },
        );
        w.units[0].recoil = 0.;
        w.units[0].aim = Vec2::new(1000., 254.);
        w.units[1].spawn_ticks = 999;
        w.fire(0);
        // Keep the projectile on open air to isolate its fuse from geometry.
        w.projectiles[0].velocity = Vec2::new(0., 0.);
        w.projectiles[0].pos = Vec2::new(900., 100.);
        for _ in 0..44 {
            w.update_projectiles();
        }
        assert_eq!(w.projectiles.len(), 1);
        assert_eq!(w.projectiles[0].age_ticks, 44);
        w.update_projectiles();
        assert!(w.projectiles.is_empty());
        assert!(w
            .events
            .iter()
            .any(|e| matches!(e, Event::Explosion { .. })));
    }
    #[test]
    fn gl06_sticks_to_target_then_explodes_after_source_fuse() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::from_name("GL06").unwrap(),
                ..HeroConfig::default()
            },
        );
        w.units[1].pos.x = 240.;
        w.units[0].aim = w.units[1].shoulder();
        w.units[0].recoil = 0.;
        w.fire(0);
        for _ in 0..20 {
            w.update_projectiles();
            if w.projectiles.first().is_some_and(|p| p.stuck) {
                break;
            }
        }
        assert_eq!(w.units[1].hp, 85.);
        assert!(w.projectiles[0].stuck);
        assert_eq!(w.projectiles[0].stuck_to, Some(1));
        let old = w.projectiles[0].pos;
        w.units[1].pos.x += 50.;
        w.update_projectiles();
        assert_eq!(w.projectiles[0].pos.x, old.x + 50.);
        for _ in 1..44 {
            w.update_projectiles();
        }
        assert_eq!(w.units[1].hp, 85.);
        w.update_projectiles();
        assert!(w.units[1].hp < 85.);
        assert!(w.projectiles.is_empty());
    }
    #[test]
    fn flame_projectile_expires_with_original_15_frame_animation() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::FlameThrower,
                ..HeroConfig::default()
            },
        );
        w.units[0].recoil = 0.;
        w.units[1].spawn_ticks = 999;
        w.units[0].aim = Vec2::new(1000., 100.);
        w.fire(0);
        for _ in 0..14 {
            w.update_projectiles();
        }
        assert_eq!(w.projectiles[0].frame, 15);
        w.update_projectiles();
        assert!(w.projectiles.is_empty());
    }
    #[test]
    fn source_character_hitboxes_use_class_scale_and_neck_split() {
        let mut u = Unit::new(Vec2::new(100., 200.), 0);
        u.configure_hero(HeroConfig::for_class(ClassId::Juggernaut));
        let (min, max, neck) = u.hit_bounds();
        assert!((min.x - 85.7).abs() < 1e-9);
        assert!((max.x - 114.3).abs() < 1e-9);
        assert!((min.y - 114.2).abs() < 1e-9);
        assert!((neck - 129.6).abs() < 1e-9);
        u.crouching = true;
        let (min, _, neck) = u.hit_bounds();
        assert!((min.y - 145.).abs() < 1e-9);
        assert!((neck - 158.2).abs() < 1e-9);
    }
    #[test]
    fn first_zap_hit_does_not_receive_existing_zap_bonus_and_dodge_blocks_status() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::Tesla,
                ..HeroConfig::default()
            },
        );
        let gun = w.units[0].gun_stats();
        w.weapon_hit(1, 0, gun, 10., false);
        assert_eq!(w.units[1].hp, 75.);
        assert_eq!(w.units[1].status.zap, 60);
        w.weapon_hit(1, 0, gun, 10., false);
        assert_eq!(w.units[1].hp, 64.);
        w.units[1].status.zap = 0;
        w.units[1].hero.skills = vec!["dodge".into()];
        loop {
            let before = w.rng;
            w.random(); // critical roll is skipped by Tesla; deflect is also absent
            w.rng = before;
            if w.random() < 0.07 {
                w.rng = before;
                break;
            }
        }
        w.weapon_hit(1, 0, gun, 10., false);
        assert_eq!(w.units[1].status.zap, 0);
    }
    #[test]
    fn bomb_trait_preserves_provided_source_zero_splash_definition() {
        // Stats_Guns bomb is type11 with splash0. Bullet_Splash.checkSplash returns
        // immediately. A radius cannot be inferred from the perk's description.
        let mut w = arena();
        w.units[0].hero.trait_id = Some("bomb".into());
        w.units[1].pos.x = 110.;
        w.damage(0, 1, 999., false);
        assert!(w.units[0].dead);
        assert_eq!(w.units[1].hp, 85.);
        assert!(w.units[0].hero.unsupported_skills().is_empty());
    }
    #[test]
    fn enemy_level_35_extrapolates_and_appearance_survives_respawn() {
        let mut w = arena();
        let mut hero = HeroConfig::for_class(ClassId::Engineer);
        hero.level = 35;
        hero.primary_level = 35;
        hero.name = "Source enemy".into();
        hero.body_frame = 91;
        hero.head_frame = 81;
        hero.color = 4;
        prepare(&mut w, hero.clone());
        assert_eq!(w.units[0].hero.level, 35);
        assert_eq!(w.units[0].hp_max, 203.);
        assert!((w.units[0].gun_stats().damage - 10. * (1. + 34. * 1.5 / 29.)).abs() < 1e-9);
        w.kill(0, 1);
        w.respawn(0);
        assert_eq!(w.units[0].hero, hero);
    }
    #[test]
    fn chameleon_uses_source_325_pixel_proximity_and_fade_delay() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                trait_id: Some("stealth".into()),
                ..HeroConfig::default()
            },
        );
        w.units[0].status.stealth_delay = 0;
        w.tick = 5;
        w.update_abilities();
        assert_eq!(w.units[0].status.stealth_delay, 14);
        assert!(w.units[0].status.invisibility < 1.);
        assert!(!w.is_stealthed(0, 1));
        w.units[1].pos.x = 900.;
        for _ in 0..40 {
            w.tick += 1;
            w.update_abilities();
        }
        assert_eq!(w.units[0].status.invisibility, 1.);
        assert!(w.is_stealthed(0, 1));
        w.fire(0);
        assert_eq!(w.units[0].status.stealth_delay, 10);
        w.update_abilities();
        assert!(w.units[0].status.invisibility < 1.);
    }
    #[test]
    fn extracted_weapon_timings_follow_active_weapon_and_reload_callback() {
        let mut w = arena();
        w.config.weapon_timings = vec![
            WeaponTiming {
                weapon: WeaponId::Xm8a1,
                fire_ticks: 9,
                reload_ticks: 12,
            },
            WeaponTiming {
                weapon: WeaponId::P99,
                fire_ticks: 11,
                reload_ticks: 8,
            },
        ];
        w.fire(0);
        assert_eq!(w.units[0].fire_ticks, 9);
        w.units[0].cooldown = 0;
        w.units[0].ammo = 2;
        w.step(Input {
            reload: true,
            ..Input::default()
        });
        assert_eq!(w.units[0].reload_ticks, 12);
        for _ in 0..11 {
            w.step(Input::default());
        }
        assert_eq!(w.units[0].ammo, 2);
        w.step(Input::default());
        assert_eq!(w.units[0].ammo, 30);
        w.step(Input {
            switch_weapon: true,
            ..Input::default()
        });
        w.units[0].ammo = 2;
        w.step(Input {
            reload: true,
            ..Input::default()
        });
        assert_eq!(w.units[0].reload_ticks, 8);
        for _ in 0..8 {
            w.step(Input::default());
        }
        assert_eq!(w.units[0].ammo, 10);
        w.fire(0);
        assert_eq!(w.units[0].fire_ticks, 11);
    }
    #[test]
    fn mirror_spawns_a_real_victim_owned_ray_and_second_reflection_is_guarded() {
        let mut w = arena();
        w.units[0].critical_chance = 0.;
        w.units[1].critical_chance = 0.;
        w.units[1].status.reflect = 210;
        w.units[1].aim = Vec2::new(100., 254.);
        loop {
            let before = w.rng;
            if (w.random() - 0.5).abs() < 0.005 {
                w.rng = before;
                break;
            }
        }
        let gun = weapon(WeaponId::Xm8a1);
        w.trace_ray(
            0,
            WeaponId::Xm8a1,
            gun,
            Vec2::new(100., 289.),
            0.,
            660.,
            10.,
            false,
        );
        assert!(w.units[0].hp < 85.);
        assert!(w.units[1].hp < 85.);
        assert!(w
            .tracers
            .iter()
            // Source Line_Basic retreats one 10px step after sampled impact.
            .any(|t| t.team == 1 && t.from.x > 300. && t.to.x < 135.));
        w.units[1].hp = 85.;
        let len = w.tracers.len();
        w.trace_ray(
            0,
            WeaponId::Xm8a1,
            gun,
            Vec2::new(100., 289.),
            0.,
            660.,
            10.,
            true,
        );
        assert_eq!(w.units[1].hp, 85.);
        assert_eq!(w.tracers.len(), len + 1);
    }
    #[test]
    fn reflection_can_miss_shooter_and_facing_away_does_not_reflect() {
        let mut w = arena();
        w.units[1].status.reflect = 210;
        w.units[1].aim = Vec2::new(100., 254.);
        w.units[0].critical_chance = 0.;
        w.trace_ray(
            0,
            WeaponId::Xm8a1,
            weapon(WeaponId::Xm8a1),
            Vec2::new(100., 244.),
            0.,
            660.,
            10.,
            false,
        );
        assert_eq!(w.units[0].hp, 85.); // The reflected path hits the ground below the shooter.
        w.tracers.clear();
        w.units[1].aim = Vec2::new(800., 254.);
        w.trace_ray(
            0,
            WeaponId::Xm8a1,
            weapon(WeaponId::Xm8a1),
            Vec2::new(100., 254.),
            0.,
            660.,
            10.,
            false,
        );
        assert_eq!(w.tracers.len(), 1);
        assert_eq!(w.units[0].hp, 85.);
    }
    #[test]
    fn reflected_projectile_changes_owner_and_travels_before_return_damage() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::Smawg,
                ..HeroConfig::default()
            },
        );
        w.units[1].armor = 200.;
        w.units[1].status.reflect = 210;
        w.units[1].aim = Vec2::new(100., 254.);
        w.units[0].recoil = 0.;
        w.fire(0);
        for _ in 0..6 {
            w.update_projectiles();
            if w.projectiles.iter().any(|p| p.reflected) {
                break;
            }
        }
        assert!(w.projectiles.iter().any(|p| p.owner == 1 && p.reflected));
        assert_eq!(w.units[0].hp, w.units[0].hp_max);
    }
    #[test]
    fn source_sniper_and_laser_stop_at_first_actor_and_paths_follow_source_lifetimes() {
        for id in [
            WeaponId::Intervention,
            WeaponId::from_name("Flak Cannon").unwrap(),
        ] {
            let mut w = arena();
            w.units.push(Unit::new(Vec2::new(600., 299.), 1));
            w.units[2].spawn_ticks = 0;
            w.fire_ray(0, id, Vec2::new(100., 254.), 0., 800., 10.);
            assert!(w.units[1].hp < 85.);
            assert_eq!(w.units[2].hp, 85.);
            assert!(!w.ray_effects.is_empty());
            if id == WeaponId::Intervention {
                let y = w.ray_effects[0].paths[0].points[0].y;
                w.update_ray_effects();
                assert!(w.ray_effects[0].paths[0].points[0].y < y);
                for _ in 0..33 {
                    w.update_ray_effects();
                }
                assert!(w.ray_effects.is_empty());
            } else {
                w.update_ray_effects();
                assert_eq!(w.ray_effects.len(), 1);
                w.update_ray_effects();
                assert!(w.ray_effects.is_empty());
            }
        }
        let mut w = arena();
        w.fire_ray(0, WeaponId::Betsy, Vec2::new(100., 254.), 0., 400., 5.);
        let original = w.ray_effects[0].paths[0].points.clone();
        w.update_ray_effects();
        assert_ne!(original, w.ray_effects[0].paths[0].points);
    }
    #[test]
    fn perfect_weapon_forms_override_projectile_class_homing_and_consumption() {
        let panzer = WeaponId::Panzer.stats(1, 3, 0);
        assert_eq!(panzer.projectile_parameters(), &[2., 0., 180., 7.]);
        let m202 = WeaponId::from_name("M202").unwrap();
        assert!(m202.stats(1, 0, 0).is_projectile());
        assert!(!m202.stats(1, 3, 0).is_projectile());
        assert_eq!(m202.stats(1, 3, 0).projectile_kind(), "Line_Sniper");
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: m202,
                primary_rarity: 3,
                ..HeroConfig::default()
            },
        );
        w.units[0].recoil = 0.;
        w.fire(0);
        assert!(w.projectiles.is_empty());
        assert!(w.units[1].hp < 85.);
        assert_eq!(w.ray_effects[0].kind, "Line_Sniper");
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::Tesla,
                primary_rarity: 3,
                ..HeroConfig::default()
            },
        );
        assert_eq!(w.units[0].gun_stats().consume, 0.25);
        for _ in 0..4 {
            w.fire(0);
        }
        assert_eq!(w.units[0].ammo, 299);
    }
    #[test]
    fn katana_grants_exact_four_or_seven_tick_reflection_window() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::Katana,
                ..HeroConfig::default()
            },
        );
        w.fire(0);
        assert_eq!(w.units[0].status.reflect, 4);
        prepare(
            &mut w,
            HeroConfig {
                primary: WeaponId::Katana,
                primary_rarity: 3,
                ..HeroConfig::default()
            },
        );
        w.fire(0);
        assert_eq!(w.units[0].status.reflect, 7);
        for _ in 0..7 {
            w.update_abilities();
        }
        assert_eq!(w.units[0].status.reflect, 0);
    }
    #[test]
    fn flawed_rarity_jam_consumes_round_but_creates_no_bullet() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                primary_rarity: 4,
                ..HeroConfig::default()
            },
        );
        loop {
            let before = w.rng;
            if w.random() < 0.08 {
                w.rng = before;
                break;
            }
        }
        w.fire(0);
        assert_eq!(w.units[0].ammo, 29);
        assert_eq!(w.units[0].reload_ticks, w.rifle_reload_ticks);
        assert!(w.tracers.is_empty());
        assert!(w
            .events
            .iter()
            .all(|e| !matches!(e, Event::Shot { unit: 0, .. })));
    }
    #[test]
    fn source_level_zero_extrapolates_and_halves_outgoing_damage() {
        let mut w = arena();
        prepare(
            &mut w,
            HeroConfig {
                level: 0,
                primary_level: 0,
                ..HeroConfig::default()
            },
        );
        w.units[0].critical_chance = 0.;
        assert_eq!(w.units[0].hero.level, 0);
        assert_eq!(w.units[0].hp_max, 82.);
        assert_eq!(w.units[0].armor_max, 73.);
        assert!((w.units[0].gun_stats().damage - 11. * (1. - 1.5 / 29.)).abs() < 1e-9);
        let gun = w.units[0].gun_stats();
        w.weapon_hit(1, 0, gun, 10., false);
        assert_eq!(w.units[1].hp, 80.);
    }
    #[test]
    fn captain_initializes_and_respawns_at_full_scaled_health_with_source_ammo() {
        let mut w = arena();
        let hero = HeroConfig {
            captain: true,
            ..HeroConfig::for_class(ClassId::Engineer)
        };
        prepare(&mut w, hero);
        assert_eq!(w.units[0].hp_max, 98.);
        assert_eq!(w.units[0].hp, 98.);
        assert_eq!(w.units[0].armor_max, 87.);
        assert_eq!((w.units[0].ammo, w.units[0].spare_ammo), (30, 60));
        w.kill(0, 1);
        w.respawn(0);
        assert_eq!(w.units[0].hp, 98.);
        assert_eq!(w.units[0].hp, w.units[0].hp_max);
        assert_eq!((w.units[0].ammo, w.units[0].spare_ammo), (30, 60));
    }
    #[test]
    fn achievement_events_identify_turret_and_unaware_ninja_kills() {
        let mut w = arena();
        let mut gun = weapon(WeaponId::R870);
        gun.is_turret = true;
        w.weapon_hit(1, 0, gun, 999., false);
        assert!(w.events.iter().any(|e| matches!(
            e,
            Event::Achievement {
                id: "eng",
                amount: 1
            }
        )));
        let mut w = arena();
        w.units[0].hero.class = ClassId::Ninja;
        w.units[1].target = None;
        w.kill(1, 0);
        assert!(w.events.iter().any(|e| matches!(
            e,
            Event::Achievement {
                id: "nin",
                amount: 1
            }
        )));
        let mut w = arena();
        w.units[0].hero.class = ClassId::Ninja;
        w.units[1].target = Some(0);
        w.kill(1, 0);
        assert!(w
            .events
            .iter()
            .all(|e| !matches!(e, Event::Achievement { id: "nin", .. })));
    }
    #[test]
    fn source_secret_surface_and_ignition_wall_emit_exact_achievement_events() {
        let mut w = arena();
        let pixel = (300 * w.mask.width as usize + 100) * 4;
        w.mask.pixels[pixel..pixel + 4].copy_from_slice(&[255, 153, 0, 255]);
        w.units[0].pos.x = 100.;
        w.step(Input::default());
        assert!(w.events.iter().any(|e| matches!(
            e,
            Event::Achievement {
                id: "secret2",
                amount: 1
            }
        )));
        w.events.clear();
        for y in 200..290 {
            for x in 200..210 {
                let i = (y * w.mask.width as usize + x) * 4;
                w.mask.pixels[i..i + 4].copy_from_slice(&[255, 255, 32, 255]);
            }
        }
        let mut gun = weapon(WeaponId::Xm8a1);
        gun.fire = 1.;
        w.trace_ray(
            0,
            WeaponId::Xm8a1,
            gun,
            Vec2::new(100., 254.),
            0.,
            660.,
            10.,
            false,
        );
        assert!(w.events.iter().any(|e| matches!(
            e,
            Event::Achievement {
                id: "secret3",
                amount: 1
            }
        )));
    }
    #[test]
    fn gun_game_respawn_reapplies_current_stage_over_persistent_saved_equipment() {
        for mode in [GameMode::GunGame, GameMode::TeamGunGame] {
            for variant in [GunGameVariant::Standard, GunGameVariant::Reverse] {
                let mut w = arena();
                let hero = HeroConfig {
                    level: 7,
                    primary: WeaponId::HoneyBadger,
                    primary_rarity: 3,
                    ..HeroConfig::default()
                };
                w.configure(MatchConfig {
                    mode,
                    score_limit: if variant == GunGameVariant::Reverse {
                        25
                    } else {
                        10
                    },
                    team_size: 1,
                    enemy_team_size: 1,
                    heroes: vec![hero.clone(), hero],
                    gun_game_variant: variant,
                    ..MatchConfig::default()
                });
                w.units[0].score = 2;
                w.update_gun_game();
                let expected = w.units[0].loadout[0];
                let rarity = w.units[0].hero.primary_rarity;
                let capacity = w.units[0].gun_stats().capacity;
                assert_ne!(expected, WeaponId::HoneyBadger);
                w.kill(0, 1);
                w.respawn(0);
                assert_eq!(w.units[0].loadout[0], expected);
                assert_eq!(w.units[0].hero.primary_rarity, rarity);
                assert_eq!(w.units[0].hero.primary_level, 7);
                assert_eq!(w.units[0].ammo, capacity);
            }
        }
    }
    #[test]
    fn splash_rays_damage_nearby_units_on_wall_impact_with_source_ten_pixel_probe() {
        for (id, rarity) in [
            (WeaponId::from_name("Flak Cannon").unwrap(), 0),
            (WeaponId::from_name("M202").unwrap(), 3),
        ] {
            let mut w = arena();
            w.units[0].critical_chance = 0.;
            w.units[1].pos = Vec2::new(270., 330.);
            let mut shadow = Unit::new(Vec2::new(340., 330.), 1);
            shadow.spawn_ticks = 0;
            shadow.armor = 0.;
            w.units.push(shadow);
            for y in 180..350 {
                for x in 300..320 {
                    let i = (y * w.mask.width as usize + x) * 4;
                    w.mask.pixels[i..i + 4].copy_from_slice(&[90, 90, 90, 255]);
                }
            }
            let gun = id.stats(1, rarity, 0);
            w.trace_ray(
                0,
                id,
                gun,
                Vec2::new(100., 254.),
                0.,
                gun.range,
                gun.damage,
                false,
            );
            assert!(
                (w.units[1].hp - (85. - gun.damage * gun.splash_multiplier)).abs() < 1e-9,
                "{} hp={} expected={} events={:?}",
                id.name(),
                w.units[1].hp,
                85. - gun.damage * gun.splash_multiplier,
                w.events
            );
            assert_eq!(w.units[2].hp, 85.);
            assert!(w
                .events
                .iter()
                .any(|e| matches!(e, Event::Explosion { .. })));
        }
    }
    #[test]
    fn source_freeze_expiry_clears_ice_and_does_not_restart_without_another_hit() {
        let mut w = arena();
        w.units[0].status.ice = 60;
        for _ in 0..60 {
            w.update_abilities();
        }
        assert!(w.units[0].status.frozen > 0);
        for _ in 0..60 {
            w.update_abilities();
        }
        assert_eq!((w.units[0].status.frozen, w.units[0].status.ice), (0, 0));
        for _ in 0..120 {
            w.update_abilities();
        }
        assert_eq!((w.units[0].status.frozen, w.units[0].status.ice), (0, 0));
    }
    #[test]
    fn custom_ammo_skips_consumption_akimbo_cost_and_flawed_gun_jams() {
        let mut w = arena();
        w.config.custom_modifier = "ammo".into();
        prepare(
            &mut w,
            HeroConfig {
                primary_rarity: 4,
                ..HeroConfig::default()
            },
        );
        w.units[0].status.akimbo = 210;
        for _ in 0..100 {
            w.fire(0);
        }
        assert_eq!(w.units[0].ammo, 30);
        assert_eq!(w.units[0].reload_ticks, 0);
        assert_eq!(
            w.events
                .iter()
                .filter(|e| matches!(e, Event::Shot { unit: 0, .. }))
                .count(),
            100
        );
    }
    #[test]
    fn custom_clips_transfers_available_ammo_but_preserves_spare_inventory() {
        let mut w = arena();
        w.config.custom_modifier = "clips".into();
        w.units[0].ammo = 20;
        w.units[0].spare_ammo = 4;
        w.units[0].reload_ticks = 1;
        w.step(Input::default());
        assert_eq!((w.units[0].ammo, w.units[0].spare_ammo), (24, 4));
        w.units[0].hero.trait_id = Some("gunplay".into());
        w.units[0].loadout[1] = WeaponId::Xm8a1;
        w.units[0].inventory[1] = [10, 5];
        w.reward_kill(0);
        assert_eq!(w.units[0].inventory[1], [15, 5]);
    }
    #[test]
    fn blocked_final_graph_node_selects_a_connected_route_instead_of_waiting_forever() {
        let mut w = arena();
        w.config.mode = GameMode::Domination;
        w.holdpoints = vec![HoldPoint {
            pos: Vec2::new(100., 299.),
            owner: Some(1),
            flag_position: -65.,
            captured_by: Some(1),
        }];
        w.units[0].pos = Vec2::new(200., 299.);
        w.units[0].grounded = true;
        for y in 200..300 {
            let i = (y * w.mask.width as usize + 150) * 4;
            w.mask.pixels[i..i + 4].copy_from_slice(&[90, 90, 90, 255]);
        }
        w.waypoints = vec![
            Waypoint {
                id: "end".into(),
                pos: Vec2::new(200., 299.),
                connections: vec!["detour".into()],
                ..Waypoint::default()
            },
            Waypoint {
                id: "detour".into(),
                pos: Vec2::new(400., 299.),
                connections: vec!["end".into()],
                ..Waypoint::default()
            },
        ];
        w.units[0].nav = Some(0);
        w.units[0].hero.dont_stop = true;
        // AI.EnterFrame presses no direction key on the arrival tick.
        w.bot_input(0);
        assert_eq!(w.units[0].nav, Some(1));
        assert!(w.bot_input(0).right);
    }
    #[test]
    fn source_jump_boxes_control_takeoff_instead_of_jumping_early_toward_high_node() {
        let mut w = arena();
        w.config.mode = GameMode::Domination;
        w.holdpoints = vec![HoldPoint {
            pos: Vec2::new(400., 199.),
            owner: Some(1),
            flag_position: -65.,
            captured_by: Some(1),
        }];
        w.units[0].pos = Vec2::new(100., 299.);
        w.units[0].grounded = true;
        w.waypoints = vec![Waypoint {
            id: "high".into(),
            pos: Vec2::new(400., 199.),
            actions: vec![WaypointAction {
                pos: Vec2::new(250., 240.),
                size: Vec2::new(100., 100.),
                action: "j".into(),
            }],
            ..Waypoint::default()
        }];
        assert!(!w.bot_input(0).jump);
        w.units[0].pos.x = 260.;
        assert!(w.bot_input(0).jump);
    }
    #[test]
    fn source_waypoint_arrival_does_not_advance_midair_on_another_floor() {
        let mut w = arena();
        // A committed CTF flag run is the source's only objective path.
        w.config.mode = GameMode::CaptureTheFlag;
        w.reset();
        let enemy = w
            .flags
            .iter()
            .position(|f| f.team != w.units[0].team)
            .unwrap();
        w.flags[enemy].home = Vec2::new(400., 299.);
        w.units[0].ai.roam = 0;
        w.units[0].spawn_ticks = 0;
        w.units[0].pos = Vec2::new(100., 299.);
        w.units[0].grounded = false;
        w.waypoints = vec![
            Waypoint {
                id: "above".into(),
                // getClosestWp looks less than 100px up or down.
                pos: Vec2::new(100., 190.),
                connections: vec!["end".into()],
                ..Waypoint::default()
            },
            Waypoint {
                id: "end".into(),
                pos: Vec2::new(400., 299.),
                ..Waypoint::default()
            },
        ];
        w.units[0].nav = Some(0);
        w.bot_input(0);
        assert_eq!(w.units[0].nav, Some(0));
        assert_eq!(w.units[0].nav_ticks, 0);
        w.units[0].grounded = true;
        w.bot_input(0);
        assert_eq!(w.units[0].nav, Some(1));
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Projectile {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub owner: usize,
    pub weapon: WeaponId,
    pub distance: f64,
    pub remaining: f64,
    pub(super) travel: Vec2,
    pub damage: f64,
    pub stats: WeaponStats,
    pub visual_id: &'static str,
    pub age_ticks: u32,
    pub frame: u32,
    pub stuck_to: Option<usize>,
    /// Last known torso of the ragdoll a grenade is stuck to.
    pub(super) stuck_corpse: Option<Vec2>,
    pub stuck: bool,
    pub(super) stuck_offset: Vec2,
    pub fuse_ticks: u32,
    pub reflected: bool,
    /// Bullet_Proj_Frames keeps one random BH rotation for its whole flight.
    pub(super) pose: u32,
    /// Bullet.remove: it hit something, but the current frame still finishes.
    pub(super) spent: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Turret {
    pub pos: Vec2,
    pub owner: usize,
    pub rocket: bool,
    pub health: f64,
    pub ticks: u32,
    pub deploy_ticks: u32,
    /// World::tick of the last shot, for MC.head's fire animation.
    pub shot_tick: Option<u64>,
    /// Head direction in radians (Killstreak_Turret.rot); shots follow it.
    pub rot: f64,
    /// Killstreak_Turret.active: false while falling to the ground.
    pub active: bool,
    target: Option<usize>,
    shoot_timer: u32,
    fc: u32,
    y_vel: f64,
    /// GunInfo upgrade bits: 1 damage, 2 fire rate.
    upgrades: u32,
    /// Killstreak_Turret.laserX/laserY: eased end of the red aiming line.
    pub laser: Vec2,
}
impl Turret {
    /// The red laser line is only drawn while a target is held.
    pub fn has_target(&self) -> bool {
        self.target.is_some()
    }
}
impl Unit {
    pub fn configure_hero(&mut self, hero: HeroConfig) {
        self.status_visual = None;
        self.source_geometry = true;
        let stats = hero.stats();
        // Status.reset: hpMax *= skills.sacrifice (1.1), despite the tooltip.
        self.hp_max = stats.health * if hero.has("sacrifice") { 1.1 } else { 1. };
        self.hp = self.hp_max;
        self.armor_max = stats.armor;
        // Status.reset begins with an empty armor bar; armor pickups/streaks fill it.
        self.armor = 0.;
        self.critical_chance = stats.critical / 100.;
        self.mobility = stats.mobility;
        self.loadout = [hero.primary, hero.secondary];
        self.hero = hero;
        if self.hero.has("stealth") || self.hero.has("stealth_") {
            self.status.invisibility = 1.;
        }
        self.status.stealth_delay = 60;
        for slot in 0..2 {
            self.weapon_slot = slot;
            let stats = self.gun_stats();
            self.inventory[slot] = if stats.no_clip {
                [stats.capacity, 0]
            } else {
                [stats.capacity, stats.spare]
            };
        }
        self.weapon_slot = 0;
        // Guns.setGuns clears dualFire.
        self.dual_fire = false;
        [self.ammo, self.spare_ammo] = self.inventory[0];
        self.weapon_name = self.loadout[0].name();
        self.recoil = self.gun_stats().recoil;
        self.apply_permanent_status();
    }
    /// Status.reset: clear timed effects, refill HP, empty the armor bar and
    /// reapply stealth/permanent extras from the (possibly changed) hero.
    pub fn reset_status(&mut self) {
        self.status = StatusEffects::default();
        self.status_visual = None;
        self.hp = self.hp_max;
        self.armor = 0.;
        if self.hero.has("stealth") || self.hero.has("stealth_") {
            self.status.invisibility = 1.;
        }
        self.status.stealth_delay = 60;
        self.apply_permanent_status();
    }
    fn apply_permanent_status(&mut self) {
        if self.hero.permanent_regen {
            self.status.regen_boost = u32::MAX;
        }
        if self.hero.permanent_reflect {
            self.status.reflect = u32::MAX;
        }
        if self.hero.permanent_wallhack {
            self.status.wallhack = u32::MAX;
        }
        if self.hero.permanent_akimbo {
            self.status.akimbo = u32::MAX;
        }
    }
    pub(super) fn add_ammo(&mut self, fraction: f64) {
        let active = self.weapon_slot;
        self.inventory[active] = [self.ammo, self.spare_ammo];
        for slot in 0..2 {
            self.weapon_slot = slot;
            let gun = self.gun_stats();
            if gun.infinite_spare || self.loadout[slot].is_melee() {
                continue;
            }
            let part = if gun.no_clip { 0 } else { 1 };
            let max = if gun.no_clip { gun.capacity } else { gun.spare };
            self.inventory[slot][part] =
                (self.inventory[slot][part] + (max as f64 * fraction).ceil() as u32).min(max);
        }
        self.weapon_slot = active;
        [self.ammo, self.spare_ammo] = self.inventory[active];
    }
    pub fn streak_ready(&self) -> bool {
        !self.dead
            && self.streak_ticks == 0
            && self
                .hero
                .streak
                .as_deref()
                .and_then(streak_cost)
                .is_some_and(|cost| self.streak_charge >= cost)
    }
}
impl World {
    pub fn activate_skill(&mut self, index: usize) -> bool {
        if index >= self.units.len()
            || !self.units[index].streak_ready()
            || self.units[index].spawn_ticks > 0
            || self.units[index].status.frozen > 0
            || (self.finished && !self.post_match)
        {
            return false;
        }
        let id = self.units[index].hero.streak.clone().unwrap();
        // Unit.useKillstreak: game.beamDelay blocks a second beam for 120 ticks.
        if self.beam_delay > 0 && matches!(id.as_str(), "firebeam" | "icebeam") {
            return false;
        }
        let origin = self.units[index].pos;
        let hero = self.units[index].hero.clone();
        let duration = |ticks: u32| -> u32 {
            (ticks as f64
                * if hero.has("length1") { 1.3 } else { 1. }
                * if hero.has("length0") { 0.8 } else { 1. }) as u32
        };
        let allies: Vec<_> = (0..self.units.len())
            .filter(|&i| !self.enemies(index, i) && !self.units[i].dead)
            .collect();
        let enemies: Vec<_> = (0..self.units.len())
            .filter(|&i| self.enemies(index, i) && !self.units[i].dead)
            .collect();
        match id.as_str() {
            "armor" => {
                self.units[index].streak_charge = 0.;
                for i in allies {
                    self.units[i].armor = self.units[i].armor_max;
                }
            }
            "heal" | "critboost" | "rofboost" => {
                let ticks = duration(240);
                self.units[index].streak_ticks = ticks;
                for i in allies {
                    let s = &mut self.units[i].status;
                    match id.as_str() {
                        "heal" => s.regen_boost = ticks,
                        "critboost" => s.crit_boost = ticks,
                        _ => s.aim_boost = ticks,
                    };
                }
            }
            "mirror" | "element" => {
                let u = &mut self.units[index];
                u.streak_ticks = duration(210);
                u.armor = u.armor_max;
                if id == "mirror" {
                    u.status.reflect = u.streak_ticks;
                } else {
                    u.status.element = u.streak_ticks;
                }
            }
            "aimbot" | "wallhack" | "akimbo" => {
                let u = &mut self.units[index];
                u.streak_ticks = duration(if id == "akimbo" { 210 } else { 240 });
                match id.as_str() {
                    "aimbot" => u.status.aimbot = u.streak_ticks,
                    "wallhack" => u.status.wallhack = u.streak_ticks,
                    _ => u.status.akimbo = u.streak_ticks,
                };
            }
            "smoke" => {
                self.units[index].streak_charge = 0.;
                let n = (self.random() * self.spawns.len() as f64) as usize;
                let node = self.spawns[n.min(self.spawns.len() - 1)];
                // Unit.as:1046-1049: x = node.x + UT.rand(-5, 5), and
                // setAiSpawnNode re-targets the bot at the node's waypoint.
                let jitter = self.random() * 10. - 5.;
                let nav = self.spawn_waypoint(node);
                let u = &mut self.units[index];
                u.pos = Vec2::new(node.x + jitter, node.y);
                u.vel = Vec2::default();
                u.status.stealth = duration(60);
                if nav.is_some() {
                    self.enter_waypoint(index, nav);
                }
            }
            "firebeam" | "icebeam" => {
                self.units[index].streak_ticks = 105;
                self.beam_delay = 120;
                for i in enemies {
                    self.units[i].status.beam = Some((index, id == "firebeam", 90));
                }
            }
            "dualtur" | "rockettur" => {
                // Unit.useKillstreak: streakInProgress = setTimer(300)*turret2,
                // and Killstreak's own timer = setTimer(360)*turret2.
                let heavy = if hero.has("turret2") { 1.5 } else { 1. };
                self.units[index].streak_ticks = (duration(300) as f64 * heavy) as u32;
                let shoot_timer = (self.random() * 26.) as u32;
                // Killstreak.as:56: the turret gun is a fresh GunInfo too.
                let upgrades = self.roll_gun_upgrades();
                self.turrets.push(Turret {
                    pos: self.units[index].pos,
                    owner: index,
                    rocket: id == "rockettur",
                    health: ClassId::Juggernaut.stats(hero.level, 400).health * heavy,
                    ticks: (duration(360) as f64 * heavy) as u32,
                    deploy_ticks: 33,
                    shot_tick: None,
                    rot: 0.,
                    active: false,
                    target: None,
                    shoot_timer,
                    fc: 0,
                    y_vel: 0.,
                    upgrades,
                    laser: Vec2::new(self.units[index].pos.x, self.units[index].pos.y - 40.),
                });
            }
            "betsy" | "shuriken" => {
                // Guns.as:191: new GunInfo(id, level, 0) rolls random upgrades.
                let upgrades = self.roll_gun_upgrades();
                let u = &mut self.units[index];
                u.temp_upgrades = upgrades;
                u.inventory[u.weapon_slot] = [u.ammo, u.spare_ammo];
                u.saved_loadout = Some((u.loadout, u.inventory));
                let temp = if id == "betsy" {
                    WeaponId::Betsy
                } else {
                    WeaponId::Shuriken
                };
                u.loadout = [temp, temp];
                u.weapon_slot = 0;
                // Guns.setTempGun clears dualFire.
                u.dual_fire = false;
                u.ammo = temp.capacity();
                u.spare_ammo = 0;
                u.reload_ticks = 0;
                u.cooldown = 0;
                u.weapon_name = temp.name();
                u.streak_ticks = u32::MAX;
            }
            _ => return false,
        }
        self.events.push(Event::Skill {
            unit: index,
            id,
            origin,
        });
        true
    }
    pub(super) fn reward_kill(&mut self, index: usize) {
        let ready = self.units[index].streak_ready();
        let u = &mut self.units[index];
        // Score.as:85 addStreak only while !streakReady().
        if !ready && u.hero.streak.as_deref().and_then(streak_cost).is_some() {
            let mut charge = 1.;
            for (id, mult) in [
                ("streak0", 0.8),
                ("streak1", 1.2),
                ("streak2", 0.5),
                ("streak_", 2.),
                ("streak__", 3.),
            ] {
                if u.hero.has(id) {
                    charge *= mult;
                }
            }
            u.streak_charge += charge * u.hero.streak_multiplier.max(0.);
        }
        let pos = Vec2::new(u.pos.x, u.pos.y);
        let now_ready = !ready && u.streak_ready();
        let (gunplay, theif) = (u.hero.has("gunplay"), u.hero.has("theif"));
        let mut texts = vec![];
        if now_ready {
            // Unit.startKillstreak: "killstreak" / "ready" slowText.
            texts.push((Vec2::new(pos.x, pos.y - 70.), "killstreak"));
            texts.push((Vec2::new(pos.x, pos.y - 60.), "ready"));
        }
        if gunplay {
            texts.push((Vec2::new(pos.x, pos.y - 52.), "gunplay"));
        }
        if theif {
            texts.push((Vec2::new(pos.x, pos.y - 52.), "ammo"));
        }
        let u = &mut self.units[index];
        if u.hero.has("gunplay") {
            let other = 1 - u.weapon_slot;
            // Guns.reloadOther uses the already modified otherGun.clipSize.
            let active = u.weapon_slot;
            u.weapon_slot = other;
            let capacity = u.gun_stats().capacity;
            u.weapon_slot = active;
            let needed = capacity.saturating_sub(u.inventory[other][0]);
            let fill = needed.min(u.inventory[other][1]);
            u.inventory[other][0] += fill;
            if !u.gun_stats().infinite_spare && self.config.custom_modifier != "clips" {
                u.inventory[other][1] -= fill;
            }
        }
        // Source passes Stats_Perks.theif=1.1 directly to addAmmo (despite its 10% description).
        if u.hero.has("theif") {
            u.add_ammo(1.1);
        }
        for (pos, id) in texts {
            self.events.push(Event::BigText { pos, id });
        }
    }
    #[cfg(test)]
    pub(super) fn update_abilities(&mut self) {
        for i in 0..self.units.len() {
            self.update_status(i);
        }
    }
    /// Status.EnterFrame plus the streak timer of Unit.UnitEnterFrame.
    pub(super) fn update_status(&mut self, i: usize) {
        if self.units[i].dead {
            self.units[i].status_visual = None;
            return;
        }
        let nearby = self.tick.is_multiple_of(5)
            && self.units[i].hero.has("stealth")
            && (0..self.units.len()).any(|j| {
                self.enemies(i, j)
                    && !self.units[j].dead
                    && self.units[i].pos.distance(self.units[j].pos) < 325.
            });
        let has_flag = self.flags.iter().any(|f| f.carrier == Some(i));
        let u = &mut self.units[i];
        u.status_frame += 1;
        u.status_visual = Some(u.status.clone());
        let proof = if u.hero.has("proof") { 2 } else { 1 };
        if nearby {
            u.status.stealth_delay = 15;
        }
        if has_flag {
            u.status.stealth_delay = 60;
        }
        if u.status.stealth > 0 {
            u.status.invisibility = 1.;
        } else if u.hero.has("stealth") || u.hero.has("stealth_") {
            if u.status.stealth_delay > 0 {
                u.status.stealth_delay -= 1;
                u.status.invisibility = (u.status.invisibility - 0.05).max(0.);
            } else {
                u.status.invisibility = (u.status.invisibility + 0.05).min(1.);
            }
        } else {
            u.status.invisibility = (u.status.invisibility - 0.05).max(0.);
        }
        // AI.as:294-297 only calls Status.EnterFrame while frozen;
        // UnitEnterFrame's streakInProgress counter remains paused.
        if u.status.frozen == 0 {
            if u.streak_ticks == 1 {
                u.streak_charge = 0.;
            }
            u.streak_ticks = u.streak_ticks.saturating_sub(1);
        }
        u.status.focus_ticks = u.status.focus_ticks.saturating_add(1);
        // Status.as:609-615: "focus" once, after one second without firing.
        let focus_text =
            u.status.focus_ticks == 30 && u.hero.has("focus") && u.status.invisibility < 0.7;
        let focus_pos = Vec2::new(u.pos.x, u.pos.y - 52.);
        u.status.rage_ticks = u.status.rage_ticks.saturating_sub(1);
        u.status.tag = u.status.tag.saturating_sub(1);
        let regen_boost = u.status.regen_boost > 0;
        for ticks in [
            &mut u.status.regen_boost,
            &mut u.status.crit_boost,
            &mut u.status.inspire_boost,
            &mut u.status.aim_boost,
            &mut u.status.reflect,
            &mut u.status.element,
            &mut u.status.stealth,
            &mut u.status.aimbot,
            &mut u.status.wallhack,
            &mut u.status.akimbo,
        ] {
            *ticks = ticks.saturating_sub(1);
        }
        if regen_boost && self.tick.is_multiple_of(3) {
            u.hp = (u.hp + u.hp_max * 0.01).min(u.hp_max);
        } else if !regen_boost {
            // Status.as:1038-1057 runs even during AI's frozen early
            // return. A boost's final tick still excludes natural regen.
            if u.regen_delay > 0 {
                u.regen_delay -= 1;
            } else if !u.hero.has("regen0")
                && self
                    .tick
                    .is_multiple_of(if u.hero.has("regen2") { 3 } else { 9 })
            {
                u.hp = (u.hp + u.hp_max * 0.01).min(u.hp_max);
            }
        }
        if u.hero.has("energy") && self.tick.is_multiple_of(90) {
            u.add_ammo(0.01);
        }
        if u.in_water {
            if u.status.ice > 0 {
                u.status.ice += 1;
            }
            if u.status.zap > 0 {
                u.status.zap += 1;
            }
        }
        if u.status.ice > 0 {
            u.status.ice -= 1;
            u.status.ice_buildup += 1;
            if u.status.ice_buildup >= 60 {
                u.status.frozen = 60;
                u.status.ice = 60;
                u.status.ice_buildup = 0;
            }
        } else {
            u.status.ice_buildup = 0;
        }
        let was_frozen = u.status.frozen > 0;
        u.status.frozen = u.status.frozen.saturating_sub(proof);
        if was_frozen && u.status.frozen == 0 {
            u.status.ice = 0;
            u.status.ice_buildup = 0;
        }
        u.status.zap = u.status.zap.saturating_sub(proof);
        u.status.crap = u.status.crap.saturating_sub(proof);
        u.status.dodge = u.status.dodge.saturating_sub(1);
        let fire = u.status.fire > 0;
        let acid = u.status.acid > 0;
        let fire_owner = u.status.fire_owner;
        let acid_owner = u.status.acid_owner;
        u.status.fire = u.status.fire.saturating_sub(proof);
        u.status.acid = u.status.acid.saturating_sub(proof);
        if let Some((loadout, inventory)) = u.saved_loadout {
            if u.ammo == 0 {
                // Guns.checkReload: curGun = null, so swapGuns takes the
                // primary, or the sidearm while a flag is held.
                let slot = usize::from(has_flag);
                u.loadout = loadout;
                u.inventory = inventory;
                u.weapon_slot = slot;
                u.dual_fire = false;
                [u.ammo, u.spare_ammo] = inventory[slot];
                u.weapon_name = loadout[slot].name();
                u.streak_ticks = 0;
                u.streak_charge = 0.;
                u.saved_loadout = None;
            }
        }
        let beam = u.status.beam.take();
        if focus_text {
            self.events.push(Event::BigText {
                pos: focus_pos,
                id: "focus",
            });
        }
        if let Some((owner, fire, ticks)) = beam.filter(|b| b.2 > 0) {
            // Status.as:717-776: the countdown keeps running to 0 so the
            // post-hit flash (widths 15/7/4) is still drawn.
            self.units[i].status.beam = Some((owner, fire, ticks - 1));
            if ticks - 1 == 2 {
                let kind = if fire { "firebeam" } else { "icebeam" };
                self.events.push(Event::Effect {
                    pos: Vec2::new(self.units[i].pos.x, self.units[i].pos.y - 50.),
                    id: if fire {
                        "explosionTiny"
                    } else {
                        "bulletsparkIce"
                    },
                    detail: false,
                });
                self.status_hit(i, owner, self.level_multiplier(owner), kind);
                if fire {
                    self.units[i].status.fire = 60;
                    self.units[i].status.fire_owner = owner;
                } else {
                    self.units[i].status.ice = 60;
                    self.units[i].status.frozen = 60;
                }
            }
        }
        // Source getDamageAtLevel("fire"/"acid") returns the level multiplier itself.
        if self.tick.is_multiple_of(10) {
            if fire {
                self.status_hit(
                    i,
                    fire_owner,
                    self.level_multiplier(fire_owner)
                        * if self.units[i].hero.has("burn1") {
                            0.75
                        } else if self.units[i].hero.has("burn0") {
                            1.25
                        } else {
                            1.
                        },
                    "fire",
                );
            }
            if acid {
                self.status_hit(
                    i,
                    acid_owner,
                    self.level_multiplier(acid_owner)
                        * if self.units[i].hero.has("burn1") {
                            0.75
                        } else if self.units[i].hero.has("burn0") {
                            1.25
                        } else {
                            1.
                        },
                    "acid",
                );
            }
        }
        if self.tick.is_multiple_of(90)
            && self.units[i].hero.has("aura")
            && (self.config.mode.is_team() || self.config.mode == GameMode::OneManArmy)
        {
            for j in 0..self.units.len() {
                if i != j
                    && !self.enemies(i, j)
                    && !self.units[j].dead
                    && self.units[i].pos.distance(self.units[j].pos) < 200.
                {
                    let u = &mut self.units[j];
                    u.hp = (u.hp + u.hp_max * 0.15).min(u.hp_max);
                    self.events.push(Event::Effect {
                        pos: Vec2::new(u.pos.x, u.pos.y - 40.),
                        id: "healthPickup",
                        detail: false,
                    });
                }
            }
        }
        // Status.as:1108-1125 grants a timed, non-stacking buff. Moving
        // away from the Gunslinger does not immediately remove it.
        if self.tick.is_multiple_of(15)
            && self.units[i].hero.has("inspire")
            && (self.config.mode.is_team() || self.config.mode == GameMode::OneManArmy)
        {
            for j in 0..self.units.len() {
                if i != j
                    && !self.enemies(i, j)
                    && self.units[i].pos.distance(self.units[j].pos) < 200.
                {
                    self.units[j].status.inspire_boost = 15;
                }
            }
        }
        if self.units[i].hero.has("love")
            && (self.config.mode.is_team() || self.config.mode == GameMode::OneManArmy)
        {
            for j in 0..self.units.len() {
                if i != j
                    && !self.enemies(i, j)
                    && self.units[j].dead
                    && self.units[i].pos.distance(self.units[j].pos) < 200.
                {
                    // AI.as:256-273 adds 2 after the per-tick decrement, so
                    // Loving Spirit really slows nearby allied respawns.
                    self.units[j].respawn_ticks = self.units[j].respawn_ticks.saturating_add(2);
                }
            }
        }
        if self.units[i].status.element > 0 && !self.tick.is_multiple_of(20) {
            for j in 0..self.units.len() {
                if self.enemies(i, j)
                    && !self.units[j].dead
                    && self.units[j].spawn_ticks == 0
                    && self.units[i].pos.distance(self.units[j].pos) < 230.
                {
                    self.units[j].status.fire = self.units[j].status.fire.max(20);
                    self.units[j].status.fire_owner = i;
                    self.units[j].status.acid = self.units[j].status.acid.max(20);
                    self.units[j].status.acid_owner = i;
                }
            }
        }
        // Status.as:1124-1126 runs after this frame's filters were built.
        // The five-frame refresh also preserves the visual after healing.
        if self.units[i].hero.has("boots") && self.units[i].hp / self.units[i].hp_max < 0.4 {
            self.units[i].status.rage_ticks = 5;
        }
    }
    pub(super) fn level_multiplier(&self, index: usize) -> f64 {
        1. + 1.5 * (self.units[index].hero.level as f64 - 1.) / 29.
    }
    pub(super) fn apply_weapon_status(&mut self, victim: usize, owner: usize, gun: WeaponStats) {
        let mut chance = self.random();
        if self.units[owner].hero.has("coating") {
            chance -= 0.15;
        }
        if self.units[owner].hero.has("coating_") {
            chance -= 1.;
        }
        if self.units[victim].hero.has("status1") {
            chance += 0.15;
        }
        if self.units[victim].hero.has("status0") {
            chance -= 0.15;
        }
        // Status.damage: `if (rand < 0) rand = 0`, so 0% statuses never apply.
        let chance = chance.max(0.);
        let fire = chance < gun.fire;
        let acid = chance < gun.acid;
        let u = &mut self.units[victim];
        if fire {
            u.status.fire = 60;
            u.status.fire_owner = owner;
        }
        if acid {
            u.status.acid = 300;
            u.status.acid_owner = owner;
        }
        if chance < gun.zap {
            u.status.zap = 60;
        }
        if chance < gun.ice {
            u.status.ice = 60;
        }
    }
    /// Bullet_Proj_* constructor, once the muzzle sweep has reached `pos`.
    #[expect(clippy::too_many_arguments)]
    pub(super) fn launch_projectile(
        &mut self,
        owner: usize,
        weapon: WeaponId,
        gun: WeaponStats,
        pos: Vec2,
        angle: f64,
        distance: f64,
        range: f64,
    ) {
        let damage = gun.damage / gun.pellets.max(1) as f64;
        let p = self.new_projectile(owner, weapon, gun, pos, angle, distance, range, damage);
        self.projectiles.push(p);
    }
    #[expect(clippy::too_many_arguments)]
    fn new_projectile(
        &mut self,
        owner: usize,
        weapon: WeaponId,
        gun: WeaponStats,
        pos: Vec2,
        angle: f64,
        distance: f64,
        range: f64,
        damage: f64,
    ) -> Projectile {
        let mut p = Projectile {
            pos,
            velocity: Vec2::new(angle.cos() * 10., angle.sin() * 10.),
            owner,
            weapon,
            distance,
            travel: Vec2::new(angle.cos().abs() * distance, angle.sin().abs() * distance),
            remaining: range - distance,
            damage,
            stats: gun,
            visual_id: gun.projectile_visual(),
            age_ticks: 0,
            frame: 1,
            stuck: false,
            stuck_to: None,
            stuck_corpse: None,
            stuck_offset: Vec2::default(),
            fuse_ticks: 0,
            reflected: false,
            pose: 0,
            spent: false,
        };
        // The sweep stopped inside something. All classes but Stick call
        // doHitEffect here, at the full 10px velocity, and EnterFrame still
        // runs this frame, so a point-blank shot hits twice. A grenade sticks
        // with no offset.
        let hit = self.bullet_hit(owner, pos, false);
        if hit.any() {
            if gun.projectile == "Proj_Stick" {
                self.stick_projectile(&mut p, hit);
                p.stuck_offset = Vec2::default();
            } else {
                self.projectile_hit(&mut p, hit);
            }
        }
        if gun.projectile == "Proj_Frames" {
            p.pose = (self.random() * 6.) as u32;
        } else {
            p.velocity.x *= 0.5;
            p.velocity.y *= 0.5;
        }
        p
    }
    fn stick_projectile(&mut self, p: &mut Projectile, hit: rays::BulletHit) {
        p.stuck = true;
        p.fuse_ticks = 0;
        p.stuck_to = hit.unit.map(|h| h.0);
        p.stuck_corpse = hit.corpse.map(|c| self.corpses[c]);
        if let Some(anchor) = p.stuck_to.map(|i| self.units[i].pos).or(p.stuck_corpse) {
            p.stuck_offset = Vec2::new(p.pos.x - anchor.x, p.pos.y - anchor.y);
        }
    }
    /// Bullet.doHitEffect for the projectile classes: effects at the contact,
    /// one velocity step back, then damage and checkSplash.
    fn projectile_hit(&mut self, p: &mut Projectile, hit: rays::BulletHit) {
        let gun = p.stats;
        let contact = p.pos;
        let victim = hit.unit.map(|h| h.0);
        if let Some(i) = victim {
            if let Some(angle) = self.reflection_angle(i, contact, p.velocity, gun) {
                // An already reflected bullet returns before any effect and
                // is not removed.
                if p.reflected {
                    return;
                }
                self.reflect_projectile(p, i, angle);
            }
        }
        p.pos = Vec2::new(contact.x - p.velocity.x, contact.y - p.velocity.y);
        p.spent = true;
        if hit.corpse.is_some() || p.stuck_corpse.is_some() {
            let shooter = self.units[p.owner].pos;
            self.corpse_impact(hit.corpse, contact, p.pos, shooter, gun);
        }
        self.record_bullet_impact(contact, p.pos, gun, victim, hit.turret, hit.wall);
        if hit.wall {
            self.record_wall_hit(p.owner, contact, gun);
        }
        if let Some((i, headshot)) = hit.unit {
            self.weapon_hit_at(i, p.owner, gun, p.damage, headshot, p.pos);
        }
        if let Some(i) = hit.turret {
            self.turrets[i].health -= p.damage;
        }
        if gun.splash > 0. {
            self.explode(p.pos, p.owner, p.damage, gun, victim);
        }
    }
    fn reflect_projectile(&mut self, p: &Projectile, owner: usize, angle: f64) {
        let gun = p.stats;
        // The reflected bullet is a new Bullet with distance 0.
        let pos = self.bullet_origin(
            owner,
            WeaponStats {
                muzzle_x: 0.,
                ..gun
            },
            p.pos,
            angle,
        );
        self.events.push(Event::Muzzle {
            pos,
            weapon: gun.name,
        });
        let range = self.bullet_range(gun.range);
        let mut reflected =
            self.new_projectile(owner, p.weapon, gun, pos, angle, 0., range, p.damage);
        reflected.reflected = true;
        self.projectiles.push(reflected);
        self.reflect_feedback(p.pos);
    }
    pub(super) fn update_projectiles(&mut self) {
        let mut flying = Vec::new();
        // Game.bullets grows while it is walked, so a bullet reflected in this
        // frame also moves in this frame. A reflected bullet never reflects.
        loop {
            let active = std::mem::take(&mut self.projectiles);
            if active.is_empty() {
                break;
            }
            for p in active {
                flying.extend(self.step_projectile(p));
            }
        }
        self.projectiles = flying;
    }
    /// One Bullet_Proj_*.EnterFrame. None once the bullet is removed.
    fn step_projectile(&mut self, mut p: Projectile) -> Option<Projectile> {
        if p.owner >= self.units.len() {
            return None;
        }
        let gun = p.stats;
        let kind = gun.projectile;
        let steps = gun.params.first().copied().unwrap_or(1.).ceil().max(1.) as u32;
        p.age_ticks += 1;
        if p.stuck {
            self.step_stuck_projectile(&mut p);
            return (!p.spent).then_some(p);
        }
        p.velocity.y += gun.params.get(1).copied().unwrap_or(0.) * 0.1;
        if kind == "Proj_Follow" {
            let radius = gun.params.get(2).copied().unwrap_or(180.);
            let turn = gun.params.get(3).copied().unwrap_or(3.).to_radians();
            let mut rotation = p.velocity.y.atan2(p.velocity.x);
            for (i, u) in self.units.iter().enumerate() {
                let target = Vec2::new(u.pos.x, u.pos.y - 40.);
                if self.enemies(p.owner, i) && !u.dead && p.pos.distance(target) < radius {
                    let angle = (target.y - p.pos.y).atan2(target.x - p.pos.x);
                    let delta = (angle - rotation).sin().atan2((angle - rotation).cos());
                    // UT.rotateDirection chooses -1 even for exact alignment.
                    rotation += if delta > 0. { turn } else { -turn };
                }
            }
            p.velocity = Vec2::new(rotation.cos() * 5., rotation.sin() * 5.);
        }
        if kind == "Proj_Frames" && p.frame >= 15 {
            return None;
        }
        for _ in 0..steps {
            let old = p.pos;
            let to = Vec2::new(old.x + p.velocity.x * 2., old.y + p.velocity.y * 2.);
            // Bullet_Proj_Basic/Follow/Stick/Bounce spawn their effect at
            // the step origin before advancing; Bullet_Proj_Frames moves
            // one velocity step first and paints its own bitmap there.
            // SD.graphPart (Stats_Misc default 2) duplicates that call one
            // velocity step later; the renderer drops `detail` when the
            // particle setting is Low.
            if kind == "Proj_Frames" {
                self.events.push(Event::Paint {
                    pos: Vec2::new(old.x + p.velocity.x, old.y + p.velocity.y),
                    id: p.visual_id,
                    frame: p.frame.saturating_sub(1),
                    pose: p.pose,
                    detail: false,
                });
            } else {
                self.events.push(Event::Effect {
                    pos: old,
                    id: p.visual_id,
                    detail: false,
                });
                self.events.push(Event::Effect {
                    pos: Vec2::new(old.x + p.velocity.x, old.y + p.velocity.y),
                    id: p.visual_id,
                    detail: true,
                });
            }
            p.pos = to;
            // Original projectiles test only after their two velocity
            // advances, not a continuous sweep through intervening pixels.
            let old_distance = p.distance;
            p.travel.x += p.velocity.x.abs() * 2.;
            p.travel.y += p.velocity.y.abs() * 2.;
            p.distance = p.travel.x.hypot(p.travel.y);
            p.remaining -= p.distance - old_distance;
            let can_hit = if kind == "Proj_Frames" {
                p.frame = (p.frame + 1).min(15);
                // The graphPart repaint uses the already advanced frame.
                self.events.push(Event::Paint {
                    pos: to,
                    id: p.visual_id,
                    frame: p.frame - 1,
                    pose: p.pose,
                    detail: true,
                });
                p.frame < 15 - gun.params.get(2).copied().unwrap_or(1.) as u32
            } else {
                true
            };
            self.tracers.push(Tracer {
                from: old,
                to,
                team: self.units[p.owner].team,
                // Proj_* paints its original bitmap/effect; no yellow line.
                life: 1,
                segments: vec![],
                layers: vec![],
            });
            let hit = if can_hit {
                self.bullet_hit(p.owner, to, kind == "Proj_Bounce")
            } else {
                rays::BulletHit::default()
            };
            if hit.any() {
                if kind == "Proj_Stick" {
                    self.stick_projectile(&mut p, hit);
                } else {
                    if kind == "Proj_Frames" {
                        self.events.push(Event::EffectAt {
                            pos: to,
                            id: p.visual_id,
                            frame: p.frame - 1,
                        });
                    }
                    self.projectile_hit(&mut p, hit);
                }
                break;
            }
            if kind == "Proj_Bounce" && self.mask.solid(p.pos.x, p.pos.y) {
                // Bullet_Proj_Bounce probes down/up/right/left independently.
                for off_y in [15., -15.] {
                    if self.mask.solid(p.pos.x, p.pos.y + off_y) {
                        p.pos.y -= p.velocity.y * 4.;
                        p.velocity.y *= -0.5;
                        p.velocity.x *= 0.8;
                    }
                }
                for off_x in [10., -10.] {
                    if self.mask.solid(p.pos.x + off_x, p.pos.y - 10.) {
                        p.pos.x -= p.velocity.x * 2.;
                        p.velocity.x *= -0.6;
                        p.velocity.y *= 0.7;
                    }
                }
            }
        }
        if kind == "Proj_Bounce"
            && p.age_ticks == (gun.params.get(2).copied().unwrap_or(1.5) * 30.) as u32
            && !p.spent
        {
            // Bullet_Proj_Bounce forces a wall-style hit at fuse expiry.
            let wall = rays::BulletHit {
                wall: true,
                ..Default::default()
            };
            self.projectile_hit(&mut p, wall);
        }
        let outside = p.pos.x < 0.
            || p.pos.x > self.mask.width as f64
            || p.pos.y < 0.
            || p.pos.y > self.mask.height as f64;
        let expired = matches!(kind, "Proj_Basic" | "Proj_Follow") && p.remaining <= 0.;
        (!p.spent && !outside && !expired).then_some(p)
    }
    /// Bullet_Proj_Stick after its hit: follow the unit or its ragdoll,
    /// re-create the grenade effect each frame, explode when the fuse ends.
    fn step_stuck_projectile(&mut self, p: &mut Projectile) {
        if let Some(i) = p.stuck_to {
            let anchor = self.units[i].pos;
            if self.units[i].dead {
                // hitObject = hitObject.dead, with the offset kept.
                p.stuck_to = None;
                p.stuck_corpse = Some(anchor);
            } else {
                p.pos = Vec2::new(anchor.x + p.stuck_offset.x, anchor.y + p.stuck_offset.y);
            }
        }
        // World::corpses is rebuilt every tick, so its indices move; follow
        // the ragdoll nearest to where this one was.
        let corpse = p.stuck_corpse.and_then(|last| {
            (0..self.corpses.len())
                .filter(|c| self.corpses[*c].distance(last) < 80.)
                .min_by(|a, b| {
                    let far = |c: usize| self.corpses[c].distance(last);
                    far(*a).total_cmp(&far(*b))
                })
        });
        if let Some(c) = corpse {
            let torso = self.corpses[c];
            p.stuck_corpse = Some(torso);
            p.pos = Vec2::new(torso.x + p.stuck_offset.x, torso.y + p.stuck_offset.y);
        }
        self.events.push(Event::Effect {
            pos: p.pos,
            id: p.visual_id,
            detail: false,
        });
        p.fuse_ticks += 1;
        let fuse = (p.stats.params.get(2).copied().unwrap_or(1.5) * 30.) as u32;
        if p.fuse_ticks < fuse {
            return;
        }
        let unit = p.stuck_to.map(|i| (i, false));
        let turret = if unit.is_none() && p.stuck_corpse.is_none() {
            self.projectile_collision(p.owner, p.pos, false).1
        } else {
            None
        };
        let hit = rays::BulletHit {
            unit,
            turret,
            wall: unit.is_none() && turret.is_none() && p.stuck_corpse.is_none(),
            corpse,
        };
        self.projectile_hit(p, hit);
        p.spent = true;
    }
    pub(super) fn explode(
        &mut self,
        pos: Vec2,
        owner: usize,
        damage: f64,
        gun: WeaponStats,
        direct: Option<usize>,
    ) {
        self.events.push(Event::Explosion {
            pos,
            radius: gun.splash,
        });
        // Stats_Guns: explosives (type 8) use hitSound S_rocketExplode.
        if gun.family == 8 {
            self.events.push(Event::Sound {
                id: "S_rocketExplode",
                pos: Some(pos),
            });
        }
        for i in 0..self.units.len() {
            if direct == Some(i)
                || self.units[i].dead
                || !self.config.friendly_fire && !self.enemies(owner, i) && i != owner
            {
                continue;
            }
            let target = Vec2::new(self.units[i].pos.x, self.units[i].pos.y - 45.);
            let d = pos.distance(target);
            // Source checkSplash probes one point ten pixels toward the unit,
            // rather than rejecting an impact because its origin is in a wall.
            let probe = Vec2::new(
                pos.x + (target.x - pos.x) / d.max(0.001) * 10.,
                pos.y + (target.y - pos.y) / d.max(0.001) * 10.,
            );
            if d < gun.splash && !self.mask.solid(probe.x, probe.y) {
                self.weapon_hit_at(i, owner, gun, damage * gun.splash_multiplier, false, pos);
            }
        }
    }
    /// Killstreak_Turret.EnterFrame.
    pub(super) fn update_turrets(&mut self) {
        let active = std::mem::take(&mut self.turrets);
        // Bullets test every turret, so they leave once the list is whole.
        let mut shots = Vec::new();
        for mut t in active {
            let owner = t.owner;
            if self.units[owner].dead || t.health <= 0. || t.fc >= t.ticks {
                // Killstreak_Turret.end(): endKillstreak, explosionSmall, S_rocketExplode.
                self.units[owner].streak_ticks = 0;
                self.units[owner].streak_charge = 0.;
                self.events.push(Event::Effect {
                    pos: Vec2::new(t.pos.x, t.pos.y - 20.),
                    id: "explosionSmall",
                    detail: false,
                });
                self.events.push(Event::Sound {
                    id: "S_rocketExplode",
                    pos: Some(Vec2::new(t.pos.x, t.pos.y - 20.)),
                });
                continue;
            }
            if !t.active {
                t.y_vel = (t.y_vel + 1.).min(25.);
                t.pos.y += t.y_vel;
                if self.mask.solid(t.pos.x, t.pos.y + 2.) {
                    while self.mask.solid(t.pos.x, t.pos.y + 2.) && t.pos.y > 0. {
                        t.pos.y -= 1.;
                    }
                    t.active = true;
                    self.events.push(Event::Sound {
                        id: "S_Deploy",
                        pos: Some(t.pos),
                    });
                }
                self.turrets.push(t);
                continue;
            }
            t.fc += 1;
            t.deploy_ticks = 33u32.saturating_sub(t.fc);
            if t.fc < 33 {
                self.turrets.push(t);
                continue;
            }
            t.shoot_timer += 1;
            // Stats_Guns "turret" range 30 / "sentry" 66, times 10.
            let range = if t.rocket { 660. } else { 300. };
            if t.fc % 20 == 0 {
                let base = t.pos;
                let mut candidates: Vec<(f64, usize)> = (0..self.units.len())
                    .filter(|&i| {
                        let u = &self.units[i];
                        i != owner
                            && !u.dead
                            && self.enemies(owner, i)
                            && u.status.invisibility < 1.
                            && u.spawn_ticks == 0
                            && base.distance(u.pos) < range
                    })
                    .map(|i| (base.distance(self.units[i].pos), i))
                    .filter(|&(dist, i)| {
                        // Wall samples every 20px along the line, 40px up.
                        let to = self.units[i].pos;
                        let angle = (to.y - base.y).atan2(to.x - base.x);
                        let mut d = 0.;
                        while d < dist {
                            if self
                                .mask
                                .solid(base.x + angle.cos() * d, base.y + angle.sin() * d - 40.)
                            {
                                return false;
                            }
                            d += 20.;
                        }
                        true
                    })
                    .collect();
                candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
                t.target = candidates.first().map(|c| c.1);
            }
            if let Some(target) = t.target {
                let to = self.units[target].pos;
                t.laser.x += (to.x - t.laser.x) * 0.5;
                t.laser.y += (to.y - 40. - t.laser.y) * 0.5;
                let rot_to = (to.y - 35. - (t.pos.y - 40.)).atan2(to.x - t.pos.x);
                let diff = ((rot_to - t.rot).to_degrees() + 540.).rem_euclid(360.) - 180.;
                if diff.abs() > 5. {
                    t.rot += 6f64.to_radians() * diff.signum();
                } else {
                    t.rot = rot_to;
                }
                if self.units[target].dead || t.pos.distance(to) > range {
                    t.target = None;
                }
            } else {
                t.laser.x += (t.pos.x - t.laser.x) * 0.7;
                t.laser.y += (t.pos.y - 40. - t.laser.y) * 0.7;
            }
            // gun.shootDelay = (10 - rps + 0.2) * 2 + 0.8 with rps 7 / 5.
            let mut delay = if t.rocket { 11.2 } else { 7.2 };
            if t.upgrades & 2 != 0 {
                // rps * 1.1 shortens shootDelay = (10 - rps + 0.2) * 2 + 0.8.
                let rps = if t.rocket { 5. } else { 7. } * 1.1;
                delay = (10. - rps + 0.2) * 2. + 0.8;
            }
            let upgrade_damage = if t.upgrades & 1 != 0 { 1.1 } else { 1. };
            if self.units[owner].hero.has("turret1") {
                delay *= 0.75;
            }
            if t.target.is_some() && t.shoot_timer as f64 > delay {
                t.shoot_timer = 0;
                t.shot_tick = Some(self.tick);
                // Killstreak_Turret.as:195-198: rot = MC.head.rotation - 90, no
                // flip, at MC.head.y (symbols 3532 and 3564).
                self.events.push(Event::Shell {
                    pos: Vec2::new(t.pos.x, t.pos.y - if t.rocket { 53.3 } else { 46.8 }),
                    rot: t.rot.to_degrees() - 90.,
                    flip: 0.,
                    weapon: if t.rocket { "sentry" } else { "turret" },
                });
                self.events.push(Event::Sound {
                    id: if t.rocket { "S_Panzer" } else { "S_TAC12" },
                    pos: Some(t.pos),
                });
                shots.push((t.owner, t.rocket, t.pos, t.rot, range, upgrade_damage));
            }
            self.turrets.push(t);
        }
        for (owner, rocket, pos, rot, range, upgrade_damage) in shots {
            self.fire_turret(owner, rocket, pos, rot, range, upgrade_damage);
        }
    }
    /// The "turret" and "sentry" bullets: from y-40 with extra.noUnit (no yOff)
    /// and distance 5, so up to six 5px steps before effShoot.
    fn fire_turret(
        &mut self,
        owner: usize,
        rocket: bool,
        pos: Vec2,
        rot: f64,
        range: f64,
        upgrade_damage: f64,
    ) {
        let level = self.units[owner].hero.level;
        let multiplier = self.level_multiplier(owner) * upgrade_damage;
        let head = Vec2::new(pos.x, pos.y - 40.);
        let (id, mut stats, shots) = if rocket {
            // "sentry": dmg 45, Bullet_Proj_Follow, explosive but no splash.
            let mut stats = WeaponId::Panzer.stats(level, 0, 0);
            stats.name = "sentry";
            stats.damage = 45. * multiplier;
            stats.splash = 0.;
            stats.no_head = true;
            stats.no_crit = true;
            stats.projectile = "Proj_Follow";
            stats.params = &[2., 0., 160., 7.];
            (WeaponId::Panzer, stats, 1)
        } else {
            // "turret": dmg 65 over multiShots 5.
            let mut stats = WeaponId::R870.stats(level, 0, 0);
            stats.name = "turret";
            (WeaponId::R870, stats, 5)
        };
        stats.is_turret = true;
        // Type 11 keeps addItem's default force.
        stats.corpse_force = 3.;
        for _ in 0..shots {
            let angle = rot + (self.random() * 10. - 5.).to_radians();
            let origin = self.muzzle_sweep(owner, head, angle, 5);
            self.events.push(Event::Muzzle {
                pos: origin,
                weapon: stats.name,
            });
            let travel = self.bullet_range(range);
            if rocket {
                self.launch_projectile(owner, id, stats, origin, angle, 25., travel);
            } else {
                self.trace_ray(
                    owner,
                    id,
                    stats,
                    origin,
                    angle,
                    travel,
                    13. * multiplier,
                    false,
                );
            }
        }
    }
}
