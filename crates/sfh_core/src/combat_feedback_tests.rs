use super::*;

#[test]
fn headshot_feedback_keeps_victim_position_even_for_a_lethal_hit() {
    let mut w = arena();
    assert!(w.damage_result(1, 0, 999., true));
    assert!(w.units[1].dead);
    let position = w
        .events
        .iter()
        .find_map(|event| match event {
            Event::Headshot { pos } => Some(*pos),
            _ => None,
        })
        .unwrap();
    w.units[1].pos = Vec2::new(900., 400.);
    assert_eq!(position, Vec2::new(400., 247.5));
    w.events.clear();
    assert!(!w.damage_result(1, 0, 20., true));
    assert!(!w
        .events
        .iter()
        .any(|event| matches!(event, Event::Headshot { .. })));
}

fn arena() -> World {
    let mut world = World::new(
        CollisionMask::new(1000, 500, vec![0; 1000 * 500 * 4]),
        vec![Vec2::new(100., 300.), Vec2::new(400., 300.)],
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
    world.units[0].pos = Vec2::new(100., 300.);
    world.units[1].pos = Vec2::new(400., 300.);
    world.events.clear();
    world
}

#[test]
fn impact_snapshots_armor_before_a_lethal_hit_and_keeps_exact_sample() {
    let mut w = arena();
    w.units[1].armor = 1.;
    let gun = WeaponId::Xm8a1.stats(1, 0, 0);
    w.trace_ray(
        0,
        WeaponId::Xm8a1,
        gun,
        Vec2::new(200., 260.),
        0.,
        600.,
        999.,
        false,
    );
    assert!(w.units[1].dead);
    assert_eq!(w.units[1].armor, 0.);
    let impact = w
        .events
        .iter()
        .find(|e| matches!(e, Event::BulletImpact { .. }))
        .unwrap();
    assert_eq!(
        *impact,
        Event::BulletImpact {
            pos: Vec2::new(390., 260.),
            effect_pos: Vec2::new(380., 260.),
            weapon: gun.name,
            target: BulletImpactTarget::Unit {
                shielded: true,
                spawn_protected: false
            },
        }
    );
    w.units[1].pos.x = 800.;
    assert!(matches!(impact, Event::BulletImpact { pos, .. } if pos.x == 390.));
}

#[test]
fn spawn_protected_collision_still_emits_surface_feedback_without_damage() {
    let mut w = arena();
    w.units[1].spawn_ticks = 60;
    let hp = w.units[1].hp;
    let gun = WeaponId::Xm8a1.stats(1, 0, 0);
    w.trace_ray(
        0,
        WeaponId::Xm8a1,
        gun,
        Vec2::new(200., 260.),
        0.,
        600.,
        20.,
        false,
    );
    assert_eq!(w.units[1].hp, hp);
    assert!(w.events.iter().any(|e| matches!(
        e,
        Event::BulletImpact {
            target: BulletImpactTarget::Unit {
                spawn_protected: true,
                ..
            },
            ..
        }
    )));
    assert!(!w.events.iter().any(|e| matches!(e, Event::Hit { .. })));
}

#[test]
fn wall_impacts_keep_collision_color_and_source_retreat_but_misses_do_not_spark() {
    for (rgba, rgb) in [
        ([153, 51, 0, 255], 0x993300),
        ([255, 255, 255, 255], 0xffffff),
        ([0, 102, 0, 255], 0x006600),
    ] {
        let mut w = arena();
        w.units[1].pos.y = 450.;
        for y in 0..500 {
            let p = (y * 1000 + 300) * 4;
            w.mask.pixels[p..p + 4].copy_from_slice(&rgba);
        }
        let gun = WeaponId::Xm8a1.stats(1, 0, 0);
        w.trace_ray(
            0,
            WeaponId::Xm8a1,
            gun,
            Vec2::new(200., 260.),
            0.,
            600.,
            20.,
            false,
        );
        assert!(w.events.iter().any(|e| matches!(e,
            Event::BulletImpact { pos, effect_pos, target: BulletImpactTarget::Wall { color }, .. }
                if *pos == Vec2::new(300., 260.) && *effect_pos == Vec2::new(290., 260.) && *color == rgb
        )));
        w.events.clear();
        w.trace_ray(
            0,
            WeaponId::Xm8a1,
            gun,
            Vec2::new(200., 260.),
            0.,
            30.,
            20.,
            false,
        );
        assert!(!w
            .events
            .iter()
            .any(|e| matches!(e, Event::BulletImpact { .. })));
    }
}

#[test]
fn every_pellet_has_a_muzzle_event_at_its_actual_tracer_origin() {
    let mut w = arena();
    w.units[0].loadout[0] = WeaponId::R870;
    w.units[0].weapon_slot = 0;
    w.units[0].aim = Vec2::new(700., 260.);
    w.fire(0);
    let muzzles: Vec<_> = w
        .events
        .iter()
        .filter_map(|e| match e {
            Event::Muzzle { pos, weapon } => {
                assert_eq!(*weapon, "R870");
                Some(*pos)
            }
            _ => None,
        })
        .collect();
    assert_eq!(muzzles.len(), 5);
    assert_eq!(
        muzzles,
        w.tracers.iter().map(|t| t.from).collect::<Vec<_>>()
    );
}

#[test]
fn projectile_impact_uses_original_weapon_after_shooter_switches() {
    let mut w = arena();
    w.units[0].loadout[0] = WeaponId::Smawg;
    w.units[0].weapon_slot = 0;
    w.units[0].aim = Vec2::new(400., 260.);
    w.fire(0);
    w.units[0].loadout[0] = WeaponId::Knife;
    w.events.clear();
    let p = &mut w.projectiles[0];
    p.pos = Vec2::new(380., 260.);
    p.velocity = Vec2::new(5., 0.);
    w.update_projectiles();
    assert!(w.events.iter().any(|e| matches!(e,
        Event::BulletImpact { weapon: "SMAWG", pos, target: BulletImpactTarget::Unit { .. }, .. }
            if pos.x == 390. && (pos.y - 260.1).abs() < 1e-9
    )), "{:?}", w.events);
}
