//! Persistent ray paths follow the visual-only classes in Bullet_Line_*.as.
//! Every source line class still stops at its first collision; none grants piercing.
use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct RayPath {
    pub points: Vec<Vec2>,
    pub width: f64,
    pub color: u32,
    pub opacity: f64,
    lifts: Vec<Vec2>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RayEffect {
    pub kind: &'static str,
    pub team: usize,
    pub alpha: f64,
    pub age_ticks: u32,
    pub paths: Vec<RayPath>,
    /// The constructor's own stroke. EnterFrame draws the aged one over it in
    /// the same frame, so both show once.
    pub first: Vec<RayPath>,
    bend: Option<[Vec2; 7]>,
}
/// What Bullet.hitTestAll found at one sample; at most one field is set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct BulletHit {
    /// The victim and whether the head was hit.
    pub unit: Option<(usize, bool)>,
    pub turret: Option<usize>,
    pub wall: bool,
    pub corpse: Option<usize>,
}
impl BulletHit {
    pub(super) fn any(&self) -> bool {
        self.unit.is_some() || self.turret.is_some() || self.wall || self.corpse.is_some()
    }
}
impl World {
    pub(super) fn record_bullet_impact(
        &mut self,
        pos: Vec2,
        effect_pos: Vec2,
        gun: WeaponStats,
        victim: Option<usize>,
        turret: Option<usize>,
        wall: bool,
    ) {
        let target = if let Some(i) = victim {
            BulletImpactTarget::Unit {
                shielded: self.units[i].armor > 0.,
                spawn_protected: self.units[i].spawn_ticks > 0,
            }
        } else if turret.is_some() {
            BulletImpactTarget::Turret
        } else if wall {
            let [r, g, b, _] = self.mask.sample(pos.x, pos.y);
            BulletImpactTarget::Wall {
                color: (r as u32) << 16 | (g as u32) << 8 | b as u32,
            }
        } else {
            return;
        };
        self.events.push(Event::BulletImpact {
            pos,
            effect_pos,
            weapon: gun.name,
            target,
        });
    }

    /// Bullet.hitTestAll: within 30px of a PhysWorld actor's rdBody.
    pub(super) fn corpse_at(&self, point: Vec2) -> Option<usize> {
        self.corpses.iter().position(|c| c.distance(point) < 30.)
    }
    /// Bullet.doHitEffect "corpse" + PhysWorld.hitCorpse. Splash weapons
    /// push from the hit point, others from the shooter. The blood appears at
    /// the contact, effHit at the retreated `effect_pos`. `corpse` is None
    /// when a stuck grenade's ragdoll has already been removed.
    pub(super) fn corpse_impact(
        &mut self,
        corpse: Option<usize>,
        pos: Vec2,
        effect_pos: Vec2,
        shooter: Vec2,
        gun: WeaponStats,
    ) {
        let force = gun.corpse_force
            * if self.config.custom_modifier == "sky9" {
                1.5
            } else {
                1.
            };
        let from = if gun.splash > 0. {
            Vec2::new(effect_pos.x, effect_pos.y + 40.)
        } else {
            shooter
        };
        self.events.push(Event::BulletImpact {
            pos,
            effect_pos,
            weapon: gun.name,
            target: BulletImpactTarget::Corpse,
        });
        if let Some(corpse) = corpse {
            self.events.push(Event::CorpseHit {
                corpse,
                pos,
                from,
                force,
            });
        }
    }
    /// Bullet.hitTestAll in source order: wall, enemies, ragdolls, turrets.
    pub(super) fn bullet_hit(&self, index: usize, point: Vec2, physical: bool) -> BulletHit {
        let (unit, turret, wall) = self.projectile_collision(index, point, physical);
        let corpse = if unit.is_none() && !wall {
            self.corpse_at(point)
        } else {
            None
        };
        BulletHit {
            unit,
            turret: turret.filter(|_| corpse.is_none()),
            wall,
            corpse,
        }
    }
    pub(super) fn projectile_collision(
        &self,
        index: usize,
        point: Vec2,
        physical: bool,
    ) -> (Option<(usize, bool)>, Option<usize>, bool) {
        // Bullet.hitTestAll accepts every opaque pixel, including black;
        // Movement.hitTest/Bullet.hitTestWall have a separate RGB exception.
        if !physical
            && self.units[index].status.wallhack == 0
            && self.mask.sample(point.x, point.y)[3] == 255
        {
            return (None, None, true);
        }
        for (i, u) in self.units.iter().enumerate() {
            if u.dead || !self.enemies(index, i) {
                continue;
            }
            let (min, max, neck) = u.hit_bounds();
            if point.x > min.x && point.x < max.x && point.y > min.y && point.y < max.y {
                return (Some((i, point.y <= neck)), None, false);
            }
        }
        for (i, t) in self.turrets.iter().enumerate() {
            if self.enemies(index, t.owner)
                && point.x > t.pos.x - 15.
                && point.x < t.pos.x + 15.
                && point.y > t.pos.y - 55.
                && point.y < t.pos.y
            {
                return (None, Some(i), false);
            }
        }
        (None, None, false)
    }
    pub(super) fn bullet_origin(
        &self,
        index: usize,
        gun: WeaponStats,
        shoulder: Vec2,
        angle: f64,
    ) -> Vec2 {
        let u = &self.units[index];
        let scale = u.size_scale();
        let flip = if u.facing_left { -1. } else { 1. };
        // Bullet's perpendicular yOff and inclusive 5px constructor sweep.
        let base = Vec2::new(
            shoulder.x - angle.sin() * gun.muzzle_y * scale * flip,
            shoulder.y + angle.cos() * gun.muzzle_y * scale * flip,
        );
        self.muzzle_sweep(index, base, angle, (gun.muzzle_x * scale).floor() as u32)
    }
    /// The inclusive 5px loop of Bullet's constructor, stopping at a hit.
    pub(super) fn muzzle_sweep(&self, index: usize, base: Vec2, angle: f64, steps: u32) -> Vec2 {
        let mut endpoint = base;
        for _ in 0..=steps {
            endpoint.x += angle.cos() * 5.;
            endpoint.y += angle.sin() * 5.;
            if self.bullet_hit(index, endpoint, false).any() {
                break;
            }
        }
        endpoint
    }
    pub(super) fn add_basic_tracer(
        &mut self,
        index: usize,
        gun: WeaponStats,
        from: Vec2,
        to: Vec2,
    ) {
        let mut segments = vec![];
        let mut layers = vec![];
        if gun.projectile == "Line_Basic" {
            let distance = from.distance(to).round();
            let direction = Vec2::new(
                (to.x - from.x) / from.distance(to).max(0.001),
                (to.y - from.y) / from.distance(to).max(0.001),
            );
            let mut points = vec![];
            if gun.line_flag {
                let mut d = (self.random() * 101.).floor();
                while d < distance {
                    points.push(Vec2::new(
                        from.x + direction.x * d,
                        from.y + direction.y * d,
                    ));
                    d += 50. + (self.random() * 201.).floor();
                }
            } else {
                points.push(from);
            }
            for pair in points.chunks(2) {
                segments.push([pair[0], pair.get(1).copied().unwrap_or(to)]);
            }
            layers = gun
                .params
                .as_chunks::<3>()
                .0
                .iter()
                .map(|p| TracerLayer {
                    width: p[0],
                    color: p[1] as u32,
                    alpha: p[2],
                })
                .collect();
        }
        self.tracers.push(Tracer {
            from,
            to,
            team: self.units[index].team,
            life: 1,
            segments,
            layers,
        });
    }
    pub(super) fn record_wall_hit(&mut self, owner: usize, point: Vec2, gun: WeaponStats) {
        let [r, g, b, a] = self.mask.sample(point.x, point.y);
        if owner == self.controlled_unit
            && [r, g, b, a] == [255, 255, 32, 255]
            && self.random() < gun.fire
        {
            self.events.push(Event::Achievement {
                id: "secret3",
                amount: 1,
            });
        }
    }
    pub(super) fn reflection_angle(
        &mut self,
        victim: usize,
        hit: Vec2,
        velocity: Vec2,
        gun: WeaponStats,
    ) -> Option<f64> {
        if gun.family == 2 || self.units[victim].dead {
            return None;
        }
        let u = &self.units[victim];
        let mirror = u.status.reflect > 0;
        let deflect = u.hero.has("deflect");
        let aim = source_rotation(u.shoulder(), u.aim);
        let incoming = source_rotation(u.pos, hit);
        // Deliberately raw subtraction: Bullet.doHitEffect does not wrap rotDiff.
        if !mirror && !(deflect && self.random() < 0.08) || (aim - incoming).abs() >= 100. {
            return None;
        }
        let pre = Vec2::new(hit.x - velocity.x * 10., hit.y - velocity.y * 10.);
        let center = Vec2::new(self.units[victim].pos.x, self.units[victim].pos.y - 10.);
        // UT.rotBounceOff simplifies to bearing(pre,center)+180 degrees.
        let angle = (center.y - pre.y).atan2(center.x - pre.x)
            + std::f64::consts::PI
            + (self.random() * 20. - 10.).to_radians();
        Some(angle)
    }
    /// Bullet.as:149-150, after the reflected bullet exists: one of
    /// S_Reflect1..3 and an extra spark at the contact.
    pub(super) fn reflect_feedback(&mut self, hit: Vec2) {
        let cue = ["S_Reflect1", "S_Reflect2", "S_Reflect3"][(self.random() * 3.) as usize % 3];
        self.events.push(Event::Sound {
            id: cue,
            pos: Some(hit),
        });
        self.events.push(Event::Effect {
            pos: hit,
            id: "bulletspark",
            detail: false,
        });
    }
    pub(super) fn add_ray_effect(
        &mut self,
        index: usize,
        gun: WeaponStats,
        from: Vec2,
        to: Vec2,
        hit: bool,
        max_range: f64,
    ) {
        let kind = gun.projectile;
        if !matches!(
            kind,
            "Line_Sniper" | "Line_Electric" | "Line_Bend" | "Line_Laser" | "Line_Zapper"
        ) {
            return;
        }
        let mut effect = RayEffect {
            kind,
            team: self.units[index].team,
            alpha: 1.,
            age_ticks: 0,
            paths: vec![],
            first: vec![],
            bend: None,
        };
        let distance = from.distance(to);
        let dir = Vec2::new(
            (to.x - from.x) / distance.max(0.001),
            (to.y - from.y) / distance.max(0.001),
        );
        match kind {
            "Line_Bend" => {
                let mid = Vec2::new((from.x + to.x) / 2., (from.y + to.y) / 2.);
                let c1 = Vec2::new((from.x + mid.x) / 2., (from.y + mid.y) / 2.);
                let c2 = Vec2::new((mid.x + to.x) / 2., (mid.y + to.y) / 2.);
                let random = Vec2::new(self.random() * 180. - 90., self.random() * 180. - 90.);
                effect.bend = Some([
                    from,
                    c1,
                    mid,
                    c2,
                    to,
                    Vec2::new(c1.x + random.x, c1.y + random.y),
                    Vec2::new(c2.x - random.x, c2.y - random.y),
                ]);
                for chunk in gun.params.as_chunks::<3>().0 {
                    effect.paths.push(RayPath {
                        points: bend_points(effect.bend.unwrap()),
                        width: chunk[0],
                        color: chunk[1] as u32,
                        opacity: chunk[2],
                        lifts: vec![],
                    });
                }
            }
            "Line_Laser" | "Line_Zapper" => {
                let strength = if hit {
                    ((max_range - distance) / max_range.max(0.001) + 0.1) * 5.
                } else {
                    1.7
                };
                if kind == "Line_Zapper" && !hit {
                    effect.alpha = 0.8;
                }
                for layer in 0..2 {
                    let (width, color, opacity) = if kind == "Line_Zapper" {
                        (
                            (if layer == 0 { 3. } else { 2. }) * strength,
                            gun.params.get(layer).copied().unwrap_or(0.) as u32,
                            if layer == 0 { 0.5 } else { 0.8 },
                        )
                    } else {
                        let p = &gun.params[layer * 3..];
                        (p[0], p[1] as u32, p[2])
                    };
                    let mut points = vec![from];
                    for sample in 1..=(distance / 10.).round() as u32 {
                        let d = sample as f64 * 10.;
                        let mut p = Vec2::new(
                            from.x + dir.x * d + self.random() * 2. - 1.,
                            from.y + dir.y * d + self.random() * 2. - 1.,
                        );
                        if kind == "Line_Zapper" && !hit {
                            let i = points.len() as f64;
                            p.x += (self.random() * 2. - 1.) * i;
                            p.y += (self.random() * 2. - 1.) * i;
                        }
                        points.push(p);
                    }
                    effect.paths.push(RayPath {
                        points,
                        width,
                        color,
                        opacity,
                        lifts: vec![],
                    });
                }
            }
            _ => {
                let layers = if kind == "Line_Electric" {
                    3
                } else {
                    gun.params.len() / 3
                };
                for layer in 0..layers {
                    let style = if kind == "Line_Electric" {
                        match layer {
                            0 => 0,
                            1 => 3,
                            _ => 6,
                        }
                    } else {
                        layer * 3
                    };
                    let p = gun.params.get(style..).unwrap_or(&[]);
                    let (width, color, opacity) = (
                        p.first().copied().unwrap_or(1.),
                        p.get(1).copied().unwrap_or(0xffffff as f64) as u32,
                        p.get(2).copied().unwrap_or(1.),
                    );
                    if kind == "Line_Sniper" && layer > 0 {
                        let mut path = effect.paths[0].clone();
                        path.width = width;
                        path.color = color;
                        path.opacity = opacity;
                        effect.paths.push(path);
                        continue;
                    }
                    let mut points = vec![from];
                    let mut lifts = vec![];
                    let mut d = 0.;
                    while d < distance {
                        points.push(Vec2::new(from.x + dir.x * d, from.y + dir.y * d));
                        d += 30.;
                    }
                    points.push(to);
                    for point in &mut points {
                        let lift = if kind == "Line_Sniper" {
                            if gun.line_flag {
                                0.2 + self.random() * 0.3
                            } else {
                                self.random() * 0.4 - 0.2
                            }
                        } else {
                            self.random() * 0.6 - 0.3
                        };
                        if kind == "Line_Electric" {
                            if gun.line_flag {
                                // Source intentionally offsets the third path
                                // by path2's lift, then drifts by its own lift.
                                let shift = if layer == 2 {
                                    effect.paths[1].lifts[lifts.len()].x
                                } else {
                                    lift
                                };
                                point.x += shift * 10.;
                                point.y += shift * 10.;
                            }
                            lifts.push(Vec2::new(lift, lift));
                        } else {
                            lifts.push(Vec2::new(0., -lift));
                        }
                    }
                    effect.paths.push(RayPath {
                        points,
                        width,
                        color,
                        opacity,
                        lifts,
                    });
                }
            }
        }
        self.ray_effects.push(effect);
    }
    pub(super) fn update_ray_effects(&mut self) {
        let active = std::mem::take(&mut self.ray_effects);
        for mut effect in active {
            effect.first.clear();
            // Line_Laser and Line_Zapper draw nothing in their constructor.
            if effect.age_ticks == 0 && !matches!(effect.kind, "Line_Laser" | "Line_Zapper") {
                effect.first.clone_from(&effect.paths);
                if let ("Line_Electric", [_, second, third]) =
                    (effect.kind, effect.first.as_mut_slice())
                {
                    // The constructor uses line2's style for the third path.
                    (third.width, third.color, third.opacity) =
                        (second.width, second.color, second.opacity);
                }
            }
            effect.age_ticks += 1;
            match effect.kind {
                "Line_Bend" => {
                    effect.alpha -= 0.1;
                    if let Some(mut b) = effect.bend {
                        b[1].x += (b[5].x - b[1].x) * 0.1;
                        b[1].y += (b[5].y - b[1].y) * 0.1;
                        b[3].x += (b[6].x - b[3].x) * 0.1;
                        b[3].y += (b[6].y - b[3].y) * 0.1;
                        effect.bend = Some(b);
                        for path in &mut effect.paths {
                            path.points = bend_points(b);
                        }
                    }
                }
                "Line_Laser" | "Line_Zapper" => {
                    if effect.age_ticks > 1 {
                        continue;
                    }
                    for path in &mut effect.paths {
                        for p in path.points.iter_mut().skip(1) {
                            p.x += self.random() * 2. - 1.;
                            p.y += self.random() * 2. - 1.;
                        }
                    }
                }
                _ => {
                    effect.alpha -= 0.03;
                    for path in &mut effect.paths {
                        for (p, lift) in path.points.iter_mut().zip(&path.lifts) {
                            p.x += lift.x;
                            p.y += lift.y;
                        }
                    }
                }
            }
            if effect.alpha > 0. {
                self.ray_effects.push(effect);
            }
        }
    }
}
fn source_rotation(from: Vec2, to: Vec2) -> f64 {
    let degrees = (to.y - from.y).atan2(to.x - from.x).to_degrees() + 90.;
    if degrees > 180. {
        degrees - 360.
    } else if degrees < -180. {
        degrees + 360.
    } else {
        degrees
    }
}
fn bend_points(b: [Vec2; 7]) -> Vec<Vec2> {
    let mut points = vec![b[0]];
    for (start, control, end) in [(b[0], b[1], b[2]), (b[2], b[3], b[4])] {
        for i in 1..=12 {
            let t = i as f64 / 12.;
            points.push(Vec2::new(
                (1. - t).powi(2) * start.x + 2. * (1. - t) * t * control.x + t * t * end.x,
                (1. - t).powi(2) * start.y + 2. * (1. - t) * t * control.y + t * t * end.y,
            ));
        }
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;
    fn arena() -> World {
        let mut w = World::new(
            CollisionMask::new(1000, 600, vec![0; 1000 * 600 * 4]),
            vec![Vec2::new(100., 300.), Vec2::new(800., 300.)],
            vec![],
        );
        w.units.truncate(1);
        w.units[0].pos = Vec2::new(100., 300.);
        w
    }
    #[test]
    fn muzzle_uses_animation_shoulder_scaled_gun_offsets_and_mirrored_normal() {
        let mut w = arena();
        w.units[0].set_source_weapon_shoulder(Some(Vec2::new(2., -60.)));
        let gun = weapon(WeaponId::Xm8a1);
        let shoulder = w.units[0].shoulder();
        assert_eq!(shoulder, Vec2::new(102., 240.));
        assert_eq!(w.bullet_origin(0, gun, shoulder, 0.), Vec2::new(182., 232.));
        w.units[0].facing_left = true;
        let left = w.bullet_origin(0, gun, shoulder, std::f64::consts::PI);
        assert!((left.x - 22.).abs() < 1e-9);
        assert!((left.y - 232.).abs() < 1e-9);
        w.units[0].hero.scale_modifier = -0.5;
        w.units[0].facing_left = false;
        assert_eq!(w.bullet_origin(0, gun, shoulder, 0.), Vec2::new(142., 236.));
    }
    #[test]
    fn muzzle_sweep_cannot_start_beyond_near_wall_or_enemy() {
        let mut w = arena();
        for y in 0..600 {
            let i = (y * 1000 + 120) * 4;
            w.mask.pixels[i..i + 4].copy_from_slice(&[90, 90, 90, 255]);
        }
        let origin = w.bullet_origin(0, weapon(WeaponId::Xm8a1), Vec2::new(100., 240.), 0.);
        assert_eq!(origin.x, 120.);
        w.mask.pixels.fill(0);
        w.units.push(Unit::new(Vec2::new(140., 270.), 1));
        let origin = w.bullet_origin(0, weapon(WeaponId::Xm8a1), Vec2::new(100., 240.), 0.);
        assert_eq!(origin.x, 130.);
    }
    #[test]
    fn basic_ray_uses_shared_source_dashes_layers_and_single_tick_lifetime() {
        let mut w = arena();
        let from = Vec2::new(100., 200.);
        let to = Vec2::new(760., 200.);
        w.add_basic_tracer(0, weapon(WeaponId::Xm8a1), from, to);
        let t = &w.tracers[0];
        assert_eq!(t.life, 1);
        assert_eq!(
            t.layers,
            vec![
                TracerLayer {
                    width: 3.5,
                    color: 16777156,
                    alpha: 0.3
                },
                TracerLayer {
                    width: 1.5,
                    color: 16777156,
                    alpha: 0.6
                }
            ]
        );
        assert!(!t.segments.is_empty());
        assert!(t.segments[0][0].x >= 100. && t.segments[0][0].x <= 200.);
        for p in &t.segments {
            assert!(p[0].x <= p[1].x && p[1].x <= 760.);
            assert_eq!(p[0].y, 200.);
        }
        for pair in t.segments.windows(2) {
            assert!(pair[0][1].x < pair[1][0].x);
        }
        w.units[0].dead = true;
        w.units[0].respawn_ticks = 100;
        w.step(Input::default());
        assert!(w.tracers.is_empty());
        for id in [WeaponId::Katana, WeaponId::Intervention, WeaponId::Panzer] {
            w.add_basic_tracer(0, weapon(id), from, to);
            assert!(w.tracers.last().unwrap().layers.is_empty());
            assert!(w.tracers.last().unwrap().segments.is_empty());
        }
    }
    #[test]
    fn literal_source_registration_keeps_separate_aim_and_pre_move_fire_origins() {
        let mut w = arena();
        w.units[0].set_source_weapon_registration(Some(Vec2::new(12., -60.)));
        w.units[0].pos = Vec2::new(150., 350.);
        w.units[0].aim = Vec2::new(1000., 240.);
        w.units[0].recoil = 0.;
        // Snapshot is from before movement; source x adds rotation*1.2,
        // but not arm1.x. Aim uses the separate pivot (124,240).
        w.fire_from(0, Vec2::new(100., 300.), 10.);
        assert_eq!(w.tracers[0].from, Vec2::new(192., 232.));
        let range = w.tracers[0].from.distance(w.tracers[0].to);
        assert!((630. ..=690.).contains(&range));
        assert!((range / 10. - (range / 10.).round()).abs() < 1e-9);
    }
    #[test]
    fn original_five_and_ten_pixel_samples_skip_gaps_and_retreat_from_impacts() {
        let mut w = arena();
        let gun = weapon(WeaponId::Xm8a1);
        // Constructor probes x105,110,... rather than a continuous ray.
        for y in 0..600 {
            let i = (y * 1000 + 103) * 4;
            w.mask.pixels[i..i + 4].copy_from_slice(&[90, 90, 90, 255]);
        }
        assert_eq!(w.bullet_origin(0, gun, Vec2::new(100., 240.), 0.).x, 180.);
        w.mask.pixels.fill(0);
        // Line_Basic probes x110,120,...; a 1px wall at115 is missed
        // by the original game. A wall at120 is hit and backs the line10px.
        for y in 0..600 {
            let i = (y * 1000 + 115) * 4;
            w.mask.pixels[i..i + 4].copy_from_slice(&[90, 90, 90, 255]);
        }
        w.trace_ray(
            0,
            WeaponId::Xm8a1,
            gun,
            Vec2::new(100., 200.),
            0.,
            200.,
            1.,
            false,
        );
        assert_eq!(w.tracers.last().unwrap().to.x, 300.);
        for y in 0..600 {
            let i = (y * 1000 + 120) * 4;
            w.mask.pixels[i..i + 4].copy_from_slice(&[90, 90, 90, 255]);
        }
        w.trace_ray(
            0,
            WeaponId::Xm8a1,
            gun,
            Vec2::new(100., 200.),
            0.,
            200.,
            1.,
            false,
        );
        assert_eq!(w.tracers.last().unwrap().to.x, 110.);
    }
    fn launch(w: &mut World, id: WeaponId) {
        w.units[0].configure_hero(HeroConfig {
            primary: id,
            ..HeroConfig::default()
        });
        w.units[0].spawn_ticks = 0;
        w.units[0].aim = Vec2::new(1000., 255.);
        w.fire(0);
        let p = w.projectiles.last_mut().unwrap();
        p.pos = Vec2::new(100., 200.);
        p.velocity = Vec2::new(
            if id == WeaponId::FlameThrower {
                10.
            } else {
                5.
            },
            0.,
        );
    }
    #[test]
    fn projectile_checks_endpoints_and_backs_explosion_up_one_velocity_step() {
        let mut w = arena();
        launch(&mut w, WeaponId::Smawg);
        for y in 0..600 {
            let i = (y * 1000 + 105) * 4;
            w.mask.pixels[i..i + 4].copy_from_slice(&[90, 90, 90, 255]);
        }
        w.update_projectiles();
        assert_eq!(w.projectiles[0].pos.x, 170.);
        let mut w = arena();
        launch(&mut w, WeaponId::Smawg);
        for y in 0..600 {
            let i = (y * 1000 + 110) * 4;
            w.mask.pixels[i..i + 4].copy_from_slice(&[90, 90, 90, 255]);
        }
        w.update_projectiles();
        assert!(w.projectiles.is_empty());
        assert!(w
            .events
            .iter()
            .any(|e| matches!(e,Event::Explosion{pos,..} if (pos.x-105.).abs()<1e-9)));
    }
    #[test]
    fn frame_projectile_skips_all_collision_tests_during_final_frames() {
        let mut w = arena();
        launch(&mut w, WeaponId::FlameThrower);
        w.projectiles[0].frame = 13;
        for y in 0..600 {
            let i = (y * 1000 + 120) * 4;
            w.mask.pixels[i..i + 4].copy_from_slice(&[90, 90, 90, 255]);
        }
        w.update_projectiles();
        assert_eq!(w.projectiles[0].pos.x, 120.);
        assert_eq!(w.projectiles[0].frame, 14);
        w.update_projectiles();
        assert_eq!(w.projectiles[0].frame, 15);
        w.update_projectiles();
        assert!(w.projectiles.is_empty());
    }
    #[test]
    fn bullet_opaque_black_is_wall_and_source_hitboxes_exclude_their_edges() {
        let mut w = arena();
        let i = (200 * 1000 + 110) * 4;
        w.mask.pixels[i..i + 4].copy_from_slice(&[0, 0, 0, 255]);
        assert!(!w.mask.solid(110., 200.));
        assert!(w.bullet_hit(0, Vec2::new(110., 200.), false).wall);
        w.units.push(Unit::new(Vec2::new(140., 270.), 1));
        assert_eq!(w.bullet_hit(0, Vec2::new(125., 240.), false).unit, None);
        assert_eq!(
            w.bullet_hit(0, Vec2::new(130., 240.), false).unit,
            Some((1, false))
        );
    }
    /// Bullet_Proj_Basic.as:20-40: the rocket has no sprite or line of its
    /// own; params[1] fully animated `params[0]` effects spawn at every
    /// movement step, giving the exhaust trail. SD.graphPart is 2 by default
    /// and repeats the call one velocity step later.
    #[test]
    fn cannon_trails_seven_source_effect_samples_per_tick_instead_of_a_line() {
        let mut w = arena();
        launch(&mut w, WeaponId::Smawg);
        let start = w.projectiles[0].pos;
        w.update_projectiles();
        let samples: Vec<(Vec2, bool)> = w
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Effect { pos, id, detail } if *id == "gas_rocket" => Some((*pos, *detail)),
                _ => None,
            })
            .collect();
        let trail: Vec<Vec2> = samples
            .iter()
            .filter(|(_, detail)| !detail)
            .map(|(pos, _)| *pos)
            .collect();
        assert_eq!(trail.len(), 7);
        assert_eq!(trail[0], start);
        for (i, pos) in trail.iter().enumerate() {
            assert!((pos.x - (start.x + i as f64 * 10.)).abs() < 1e-9);
        }
        let detail: Vec<Vec2> = samples
            .iter()
            .filter(|(_, detail)| *detail)
            .map(|(pos, _)| *pos)
            .collect();
        assert_eq!(detail.len(), 7);
        for (i, pos) in detail.iter().enumerate() {
            assert!((pos.x - (start.x + 5. + i as f64 * 10.)).abs() < 1e-9);
        }
        // Projectiles still push a diagnostic tracer, never a yellow line.
        assert!(w
            .tracers
            .iter()
            .all(|t| t.layers.is_empty() && t.segments.is_empty()));
    }
    /// Bullet_Proj_Stick.as:72: the stuck grenade re-creates its effect every
    /// tick until the fuse expires.
    #[test]
    fn stuck_gl06_grenade_recreates_its_source_effect_each_tick() {
        let mut w = arena();
        launch(&mut w, WeaponId::from_name("GL06").unwrap());
        w.projectiles[0].stuck = true;
        w.projectiles[0].stuck_to = None;
        w.projectiles[0].fuse_ticks = 0;
        let pos = w.projectiles[0].pos;
        w.events.clear();
        w.update_projectiles();
        assert!(w.events.iter().any(|event| matches!(
            event,
            Event::Effect { pos: at, id: "grenade", detail: false } if *at == pos
        )));
    }
    /// Bullet_Proj_Frames.as:31-45: the projectile paints its own bitmap one
    /// velocity step after the previous tick's position, using source frame
    /// `this.frame` (1-based) and the graphPart duplicate with the next frame.
    #[test]
    fn chemical_frames_projectile_paints_source_bitmap_frames_at_the_half_step() {
        let mut w = arena();
        launch(&mut w, WeaponId::from_name("Acid Hound").unwrap());
        w.projectiles[0].velocity = Vec2::new(10., 0.);
        let start = w.projectiles[0].pos;
        w.update_projectiles();
        let paints: Vec<(Vec2, u32, bool)> = w
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Paint {
                    pos,
                    id,
                    frame,
                    detail,
                    ..
                } if *id == "acid" => Some((*pos, *frame, *detail)),
                _ => None,
            })
            .collect();
        assert_eq!(paints.len(), 2);
        // params[1] is 0.7, so the uint loop paints once per tick: 10px ahead.
        assert!((paints[0].0.x - (start.x + 10.)).abs() < 1e-9);
        assert_eq!(paints[0].1, 0);
        assert!(!paints[0].2);
        assert!((paints[1].0.x - (start.x + 20.)).abs() < 1e-9);
        assert_eq!(paints[1].1, 1);
        assert!(paints[1].2);
        // The animation still stops after the source's 15 frames.
        for _ in 0..14 {
            w.update_projectiles();
        }
        assert!(w.projectiles.is_empty());
    }
    /// Bullet_Line_Bend.as:42-48 skips the leading flag: each layer reads
    /// params[j * 3 + 1..=j * 3 + 3]. Ion Cannon therefore strokes 10px
    /// 0x99cc00 at 0.5 and 5px 0xcd00cc at 0.6, then fades 0.1 per frame.
    #[test]
    fn ion_cannon_bend_keeps_source_layer_triples_and_ten_frame_fade() {
        let gun = weapon(WeaponId::from_name("Ion Cannon").unwrap());
        assert_eq!(gun.projectile_kind(), "Line_Bend");
        assert_eq!(
            gun.projectile_parameters(),
            &[10., 10079232., 0.5, 5., 13434828., 0.6]
        );
        let mut w = arena();
        let from = Vec2::new(100., 200.);
        w.add_ray_effect(0, gun, from, Vec2::new(400., 200.), true, 300.);
        let effect = &w.ray_effects[0];
        assert_eq!(effect.paths.len(), 2);
        assert_eq!(
            (
                effect.paths[0].width,
                effect.paths[0].color,
                effect.paths[0].opacity
            ),
            (10., 10079232, 0.5)
        );
        assert_eq!(
            (
                effect.paths[1].width,
                effect.paths[1].color,
                effect.paths[1].opacity
            ),
            (5., 13434828, 0.6)
        );
        // The constructor curve is straight; the random control points only
        // pull it in later frames.
        assert!(effect.paths[0]
            .points
            .iter()
            .all(|p| (p.y - 200.).abs() < 1e-9));
        for _ in 0..10 {
            w.update_ray_effects();
        }
        // Binary subtraction still leaves 1.4e-16 after ten 0.1 fades, so the
        // source (and this port) remove the bend one frame later.
        assert_eq!(w.ray_effects.len(), 1);
        w.update_ray_effects();
        assert!(w.ray_effects.is_empty());
    }
    #[test]
    fn special_ray_equations_preserve_electric_lifts_zapper_strength_and_laser_nodes() {
        let mut w = arena();
        let from = Vec2::new(100., 200.);
        let to = Vec2::new(160., 200.);
        let mut gun = weapon(WeaponId::Intervention);
        gun.projectile = "Line_Electric";
        gun.line_flag = true;
        gun.params = &[3., 1., 0.5, 2., 2., 0.6, 1., 3., 0.7];
        w.add_ray_effect(0, gun, from, to, false, 200.);
        let e = &w.ray_effects[0];
        assert_eq!(e.paths[1].points, e.paths[2].points);
        assert_ne!(e.paths[1].lifts, e.paths[2].lifts);
        let original = e.paths[2].points[0];
        let lift = e.paths[2].lifts[0];
        w.update_ray_effects();
        assert!((w.ray_effects[0].alpha - 0.97).abs() < 1e-9);
        assert_eq!(
            w.ray_effects[0].paths[2].points[0],
            Vec2::new(original.x + lift.x, original.y + lift.y)
        );
        w.ray_effects.clear();
        gun.projectile = "Line_Zapper";
        gun.params = &[1., 2.];
        w.add_ray_effect(0, gun, from, to, true, 300.);
        assert!((w.ray_effects[0].paths[0].width - 13.5).abs() < 1e-9);
        assert_eq!(w.ray_effects[0].paths[0].points.len(), 7);
        w.ray_effects.clear();
        gun.projectile = "Line_Laser";
        gun.params = &[2., 1., 0.5, 1., 2., 0.8];
        w.add_ray_effect(0, gun, from, to, false, 300.);
        assert_eq!(w.ray_effects[0].paths[0].points.len(), 7);
        assert_eq!(w.ray_effects[0].paths[0].width, 2.);
    }
}
