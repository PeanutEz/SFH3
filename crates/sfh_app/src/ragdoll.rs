//! PhysActor's source skeleton, cosmetics and terrain with a local articulated
//! solver. Source fixtures/limits are retained; this is not a Box2D port.
use super::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Deserialize)]
struct PartSpec {
    id: String,
    position: [f32; 2],
    rotation_pi: f32,
    width: f32,
    height: f32,
    source_class: String,
    shape: String,
}
#[derive(Deserialize)]
struct JointSpec {
    parent: String,
    child: String,
    anchor: [f32; 2],
    lower_angle_pi: f32,
    upper_angle_pi: f32,
}
#[derive(Clone, Deserialize)]
struct Art {
    texture: String,
    width: f32,
    height: f32,
    pivot: [f32; 2],
}
#[derive(Deserialize)]
struct ClassArt {
    id: String,
    parts: HashMap<String, Art>,
}
#[derive(Deserialize)]
struct Tint {
    mult: [f32; 4],
    add: [f32; 4],
}
#[derive(Deserialize)]
struct Node {
    symbol: u32,
    matrix: [f32; 6],
    depth: u32,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    visible: Option<bool>,
    #[serde(default)]
    color_transform: Option<Tint>,
}
#[derive(Deserialize)]
struct Catalog {
    parts: Vec<PartSpec>,
    joints: Vec<JointSpec>,
    draw_order: Vec<String>,
    classes: Vec<ClassArt>,
    #[serde(default)]
    rigs: HashMap<String, Vec<Vec<Node>>>,
    #[serde(default)]
    cosmetic_parts: HashMap<String, Art>,
    #[serde(default)]
    holster_parts: HashMap<String, Art>,
    #[serde(default)]
    secondary_slots: HashMap<String, String>,
    lifetime_source_ticks: u32,
}
#[derive(Clone, Deserialize)]
struct StaticBox {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    rotation_degrees: f32,
}
#[derive(Deserialize)]
struct PhysicsMap {
    id: String,
    physics_profile: String,
    static_physics_boxes: Vec<StaticBox>,
}
#[derive(Deserialize)]
struct Maps {
    maps: Vec<PhysicsMap>,
}
#[derive(Resource)]
pub(super) struct Ragdolls {
    catalog: Option<Catalog>,
    maps: Vec<PhysicsMap>,
    images: HashMap<String, Handle<Image>>,
}
impl Ragdolls {
    pub(super) fn load(root: &std::path::Path, assets: &AssetServer) -> Self {
        let catalog: Option<Catalog> = std::fs::read(root.join("derived/scripts/ragdolls.json"))
            .ok()
            .and_then(|v| serde_json::from_slice(&v).ok());
        let maps = std::fs::read(root.join("derived/scripts/map_runtime.json"))
            .ok()
            .and_then(|v| serde_json::from_slice::<Maps>(&v).ok())
            .map_or_else(Vec::new, |m| m.maps);
        let mut images = HashMap::new();
        if let Some(c) = &catalog {
            for art in c
                .classes
                .iter()
                .flat_map(|c| c.parts.values())
                .chain(c.cosmetic_parts.values())
                .chain(c.holster_parts.values())
            {
                images
                    .entry(art.texture.clone())
                    .or_insert_with(|| assets.load(art.texture.clone()));
            }
        }
        Self {
            catalog,
            maps,
            images,
        }
    }
}
#[derive(Clone)]
struct BodyState {
    pos: Vec2,
    vel: Vec2,
    angle: f32,
    spin: f32,
    half: Vec2,
    circle: bool,
    inv_mass: f32,
    inv_inertia: f32,
}
#[derive(Clone)]
struct Joint {
    a: usize,
    b: usize,
    local_a: Vec2,
    local_b: Vec2,
    reference: f32,
    lower: f32,
    upper: f32,
}
#[derive(Component)]
pub(super) struct Ragdoll {
    bodies: Vec<BodyState>,
    joints: Vec<Joint>,
    map: String,
    age: u32,
    lifetime: u32,
    frigate_swept: bool,
    unit_index: usize,
}
#[derive(Component)]
pub(super) struct Limb {
    root: Entity,
    index: usize,
}
fn rotate(v: Vec2, angle: f32) -> Vec2 {
    let (s, c) = angle.sin_cos();
    Vec2::new(c * v.x - s * v.y, s * v.x + c * v.y)
}
fn cross(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}
fn random(seed: &mut u64) -> f32 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*seed >> 40) as f32) / (1u32 << 24) as f32
}
fn part_bodies(c: &Catalog, u: &sfh_core::Unit) -> Vec<BodyState> {
    let scale = u.size_scale() as f32;
    let flip = if u.facing_left { -1. } else { 1. };
    c.parts
        .iter()
        .map(|p| {
            // PhysActor scales visual art/positions, but its fixture dimensions
            // and createVec joint anchors remain in original pixels.
            let area = if p.shape == "circle" {
                PI * (p.width / 60.).powi(2)
            } else {
                p.width * p.height / 900.
            };
            let mass = area * if p.id == "body" { 1.5 } else { 1. };
            let inertia = if p.shape == "circle" {
                mass * p.width * p.width / 8.
            } else {
                mass * (p.width * p.width + p.height * p.height) / 12.
            };
            BodyState {
                pos: Vec2::new(
                    u.pos.x as f32 + p.position[0] * scale * flip,
                    u.pos.y as f32 - 40. + p.position[1] * scale,
                ),
                vel: Vec2::ZERO,
                angle: p.rotation_pi * PI * flip,
                spin: 0.,
                half: Vec2::new(p.width / 2., p.height / 2.),
                circle: p.shape == "circle",
                inv_mass: 1. / mass,
                inv_inertia: 1. / inertia,
            }
        })
        .collect()
}
fn part_joints(
    c: &Catalog,
    bodies: &[BodyState],
    u: &sfh_core::Unit,
    body_break: f32,
    blood: u8,
    modifier: &str,
    seed: &mut u64,
) -> Vec<Joint> {
    if !custom_runtime::corpse_has_joints(modifier) {
        return Vec::new();
    }
    let flip = if u.facing_left { -1. } else { 1. };
    c.joints
        .iter()
        .filter_map(|j| {
            if blood == 2 && (random(seed) < body_break || u.status.frozen > 0) {
                return None;
            }
            let a = c.parts.iter().position(|p| p.id == j.parent)?;
            let b = c.parts.iter().position(|p| p.id == j.child)?;
            let anchor = Vec2::new(
                u.pos.x as f32 + j.anchor[0] * flip,
                u.pos.y as f32 - 40. + j.anchor[1],
            );
            let (lower, upper) = if flip < 0. {
                (-j.upper_angle_pi * PI, -j.lower_angle_pi * PI)
            } else {
                (j.lower_angle_pi * PI, j.upper_angle_pi * PI)
            };
            Some(Joint {
                a,
                b,
                local_a: rotate(anchor - bodies[a].pos, -bodies[a].angle),
                local_b: rotate(anchor - bodies[b].pos, -bodies[b].angle),
                reference: bodies[b].angle - bodies[a].angle,
                lower,
                upper,
            })
        })
        .collect()
}
pub(super) fn spawn(
    commands: &mut Commands,
    assets: &Ragdolls,
    u: &sfh_core::Unit,
    killer: &sfh_core::Unit,
    modifier: &str,
    blood: u8,
    tick: u64,
    map: &str,
    impact: sfh_core::CorpseImpact,
    unit_index: usize,
) -> bool {
    let Some(c) = &assets.catalog else {
        return false;
    };
    let Some(class) = c
        .classes
        .iter()
        .find(|a| a.id == u.hero.class.id())
        .or_else(|| c.classes.iter().find(|a| a.id == "gun"))
    else {
        return false;
    };
    let mut seed = tick ^ (u.pos.x.to_bits()).rotate_left(17) ^ u.pos.y.to_bits();
    let mut bodies = part_bodies(c, u);
    let joints = part_joints(
        c,
        &bodies,
        u,
        impact.break_chance as f32,
        blood,
        modifier,
        &mut seed,
    );
    for b in &mut bodies {
        b.vel = Vec2::new(random(&mut seed) * 2. - 1., random(&mut seed) * 2. - 1.) * b.inv_mass;
    }
    let force = custom_runtime::corpse_initial_force(modifier, impact.force) as f32;
    // PhysWorld.createCorpse pushes away from the impact for splash
    // weapons and away from the killer for direct hits.
    let (origin, target_y) = if let Some(mut explosion) = impact.explosion {
        if explosion == u.pos {
            explosion.y += 1.;
        }
        (explosion, u.pos.y - 40.)
    } else {
        (
            killer.pos,
            if killer.pos == u.pos {
                u.pos.y - 5.
            } else {
                u.pos.y
            },
        )
    };
    let direction = Vec2::new((u.pos.x - origin.x) as f32, (target_y - origin.y) as f32)
        .try_normalize()
        .unwrap_or(Vec2::X);
    if let Some(body) = bodies.first_mut() {
        body.vel += (Vec2::new(u.vel.x as f32, u.vel.y as f32) + direction * force) * body.inv_mass;
    }
    if impact.headshot
        && let Some(head) = bodies.get_mut(1)
    {
        head.vel += Vec2::new(
            (u.pos.x - killer.pos.x) as f32,
            (u.pos.y - 10. - killer.pos.y) as f32,
        )
        .try_normalize()
        .unwrap_or(Vec2::X)
            * 8.
            * head.inv_mass;
    }
    if let Some(m) = assets.maps.iter().find(|m| m.id == map) {
        for b in &mut bodies {
            let f = match m.physics_profile.as_str() {
                "canyon" => Vec2::new(-2., 0.),
                "frigate" => Vec2::new(-1., -1.),
                _ => Vec2::ZERO,
            };
            b.vel += f * b.inv_mass / 30.;
        }
    }
    let root = commands
        .spawn((
            Transform::default(),
            Visibility::Visible,
            Ragdoll {
                bodies,
                joints,
                map: map.into(),
                age: 0,
                lifetime: c.lifetime_source_ticks,
                frigate_swept: false,
                unit_index,
            },
        ))
        .id();
    let scale = u.size_scale() as f32;
    let flip = if u.facing_left { -1. } else { 1. };
    let body_frame = u.hero.body_frame + u.hero.color.saturating_sub(1);
    let head_frame = u.hero.head_frame + u.hero.color.saturating_sub(1);
    let offhand = 1 - u.weapon_slot;
    // Gun Game secondary is "Empty": no holstered gun on the corpse.
    let gun = if u.gun_game {
        ""
    } else {
        weapon_key(u.loadout[offhand])
    };
    let rarity = if offhand == 0 {
        u.hero.primary_rarity
    } else {
        u.hero.secondary_rarity
    };
    commands.entity(root).with_children(|parent| {
        for (index, spec) in c.parts.iter().enumerate() {
            let depth = c
                .draw_order
                .iter()
                .position(|id| id == &spec.id)
                .unwrap_or(index) as f32
                * 0.01;
            parent
                .spawn((
                    Transform::default(),
                    Visibility::Visible,
                    Limb { root, index },
                ))
                .with_children(|limb| {
                    let frame = if spec.source_class == "PhysHead" {
                        head_frame
                    } else {
                        body_frame
                    };
                    if let Some(nodes) = c
                        .rigs
                        .get(&spec.source_class)
                        .and_then(|frames| frames.get(frame.saturating_sub(1) as usize))
                    {
                        for node in nodes {
                            if node.visible == Some(false) {
                                continue;
                            }
                            let selector = match node.kind.as_str() {
                                "face" => u.hero.face,
                                "hair" => u.hero.hair,
                                _ => 1,
                            };
                            let skin = if node.kind == "hair" { 1 } else { u.hero.skin };
                            let art = if node.kind == "holster" {
                                let slot = c
                                    .secondary_slots
                                    .get(gun)
                                    .map(String::as_str)
                                    .unwrap_or("body");
                                if !((spec.id == "body" && slot == "body")
                                    || (spec.id == "legUp1" && slot != "body"))
                                {
                                    continue;
                                }
                                c.holster_parts
                                    .get(&format!("{gun}:{rarity}:{}", node.symbol))
                            } else {
                                c.cosmetic_parts
                                    .get(&format!("{}:{selector}:{skin}", node.symbol))
                            };
                            if let Some(art) = art {
                                spawn_art(
                                    limb,
                                    assets,
                                    art,
                                    node.matrix,
                                    scale,
                                    flip,
                                    depth + node.depth as f32 * 0.000001,
                                    node.color_transform.as_ref(),
                                );
                            }
                        }
                    } else if let Some(art) = class.parts.get(&spec.source_class) {
                        spawn_art(
                            limb,
                            assets,
                            art,
                            [1., 0., 0., 1., 0., 0.],
                            scale,
                            flip,
                            depth,
                            None,
                        );
                    }
                });
        }
    });
    true
}
fn spawn_art(
    parent: &mut ChildSpawnerCommands,
    assets: &Ragdolls,
    art: &Art,
    m: [f32; 6],
    scale: f32,
    flip: f32,
    z: f32,
    tint: Option<&Tint>,
) {
    let Some(image) = assets.images.get(&art.texture) else {
        return;
    };
    let center = Vec2::new(
        art.width / 2. - art.pivot[0],
        art.height / 2. - art.pivot[1],
    );
    let pos = Vec2::new(
        m[0] * center.x + m[2] * center.y + m[4],
        m[1] * center.x + m[3] * center.y + m[5],
    );
    let sx = m[0].hypot(m[1]);
    let sy = if sx > 0.0001 {
        (m[0] * m[3] - m[1] * m[2]) / sx
    } else {
        0.
    };
    let color = tint.map_or(Color::WHITE, |t| {
        Color::srgba(
            (t.mult[0] + t.add[0] / 255.).clamp(0., 1.),
            (t.mult[1] + t.add[1] / 255.).clamp(0., 1.),
            (t.mult[2] + t.add[2] / 255.).clamp(0., 1.),
            (t.mult[3] + t.add[3] / 255.).clamp(0., 1.),
        )
    });
    parent.spawn((
        Sprite {
            image: image.clone(),
            custom_size: Some(Vec2::new(art.width, art.height)),
            color,
            ..default()
        },
        Transform {
            translation: Vec3::new(pos.x * scale * flip, -pos.y * scale, z),
            rotation: Quat::from_rotation_z(-m[1].atan2(m[0]) * flip),
            scale: Vec3::new(sx * scale * flip, sy * scale, 1.),
        },
    ));
}
fn constrain(bodies: &mut [BodyState], j: &Joint) {
    let (a, b) = if j.a < j.b {
        let (left, right) = bodies.split_at_mut(j.b);
        (&mut left[j.a], &mut right[0])
    } else {
        let (left, right) = bodies.split_at_mut(j.a);
        (&mut right[0], &mut left[j.b])
    };
    let ra = rotate(j.local_a, a.angle);
    let rb = rotate(j.local_b, b.angle);
    for n in [Vec2::X, Vec2::Y] {
        let error = b.pos + rotate(j.local_b, b.angle) - a.pos - rotate(j.local_a, a.angle);
        let ca = cross(ra, n);
        let cb = cross(rb, n);
        let weight = a.inv_mass + b.inv_mass + ca * ca * a.inv_inertia + cb * cb * b.inv_inertia;
        let lambda = error.dot(n) / weight * 0.9;
        a.pos += n * lambda * a.inv_mass;
        b.pos -= n * lambda * b.inv_mass;
        a.angle += ca * lambda * a.inv_inertia;
        b.angle -= cb * lambda * b.inv_inertia;
    }
    // 0/0 means an unlimited shoulder, as in enableLimit=false.
    if j.lower != 0. || j.upper != 0. {
        let relative = (b.angle - a.angle - j.reference + PI).rem_euclid(TAU) - PI;
        let error = relative - relative.clamp(j.lower, j.upper);
        let correction = error / (a.inv_inertia + b.inv_inertia) * 0.7;
        a.angle += correction * a.inv_inertia;
        b.angle -= correction * b.inv_inertia;
    }
}
fn collide(body: &mut BodyState, terrain: &StaticBox) -> Vec2 {
    let angle = terrain.rotation_degrees.to_radians();
    let center = Vec2::new(terrain.x, terrain.y);
    let half = Vec2::new(terrain.width / 2., terrain.height / 2.);
    if body.pos.distance_squared(center) > (half.length() + body.half.length() + 2.).powi(2) {
        return Vec2::ZERO;
    }
    if body.circle {
        let local = rotate(body.pos - center, -angle);
        let nearest = local.clamp(-half, half);
        let delta = local - nearest;
        let radius = body.half.x;
        if delta.length_squared() < radius * radius {
            let (normal, depth) = if delta.length_squared() > 0.000001 {
                (delta.normalize(), radius - delta.length())
            } else {
                let d = half - local.abs();
                if d.x < d.y {
                    (
                        Vec2::new(if local.x < 0. { -1. } else { 1. }, 0.),
                        radius + d.x,
                    )
                } else {
                    (
                        Vec2::new(0., if local.y < 0. { -1. } else { 1. }),
                        radius + d.y,
                    )
                }
            };
            let normal = rotate(normal, angle);
            body.pos += normal * depth;
            return normal;
        }
        return Vec2::ZERO;
    }
    let mut contact = Vec2::ZERO;
    for corner in [
        Vec2::new(-1., -1.),
        Vec2::new(1., -1.),
        Vec2::new(1., 1.),
        Vec2::new(-1., 1.),
        Vec2::new(0., 1.),
        Vec2::new(0., -1.),
    ] {
        let arm = rotate(body.half * corner, body.angle);
        let point = rotate(body.pos + arm - center, -angle);
        if point.x.abs() < half.x && point.y.abs() < half.y {
            let d = half - point.abs();
            let (n, depth) = if d.x < d.y {
                (Vec2::new(if point.x < 0. { -1. } else { 1. }, 0.), d.x)
            } else {
                (Vec2::new(0., if point.y < 0. { -1. } else { 1. }), d.y)
            };
            let n = rotate(n, angle);
            let torque = cross(arm, n);
            let impulse = depth / (body.inv_mass + torque * torque * body.inv_inertia);
            body.pos += n * impulse * body.inv_mass;
            body.angle += torque * impulse * body.inv_inertia;
            contact += n;
        }
    }
    contact.normalize_or_zero()
}
fn step(ragdoll: &mut Ragdoll, map: Option<&PhysicsMap>) {
    // b2Island limits each 30 Hz step to two metres and half a pi.
    // PhysWorld renders at 30 pixels/metre.
    const MAX_SPEED: f32 = 60.;
    const MAX_SPIN: f32 = PI * 0.5;
    let gravity = if map.is_some_and(|m| m.physics_profile == "space") {
        0.
    } else {
        10. * 30. / (30. * 30.)
    };
    let boxes = map.map_or(&[][..], |m| m.static_physics_boxes.as_slice());
    if map.is_some_and(|m| m.physics_profile == "frigate")
        && !ragdoll.frigate_swept
        && ragdoll.bodies.first().is_some_and(|b| b.pos.y > 1030.)
    {
        ragdoll.frigate_swept = true;
        for b in &mut ragdoll.bodies {
            b.vel += (Vec2::new(-5., 1.) + Vec2::new(-8., 4.) / 30.) * b.inv_mass;
        }
    }
    for _ in 0..3 {
        let previous: Vec<_> = ragdoll
            .bodies
            .iter()
            .map(|b| (b.pos, b.angle, b.vel))
            .collect();
        let mut contacts = vec![Vec2::ZERO; ragdoll.bodies.len()];
        for b in &mut ragdoll.bodies {
            b.vel.y += gravity / 3.;
            b.vel = b.vel.clamp_length_max(MAX_SPEED);
            b.spin = b.spin.clamp(-MAX_SPIN, MAX_SPIN);
            b.pos += b.vel / 3.;
            b.angle += b.spin / 3.;
        }
        for _ in 0..16 {
            for j in &ragdoll.joints {
                constrain(&mut ragdoll.bodies, j);
            }
            for (index, b) in ragdoll.bodies.iter_mut().enumerate() {
                for terrain in boxes {
                    contacts[index] += collide(b, terrain);
                }
            }
        }
        // Contact projection can separate two limbs across the edge of an
        // overlapping source terrain box. Finish with joint projection so a
        // connected corpse never appears dismembered merely by terrain.
        for _ in 0..8 {
            for j in &ragdoll.joints {
                constrain(&mut ragdoll.bodies, j);
            }
        }
        for ((b, (pos, angle, old_vel)), contact) in
            ragdoll.bodies.iter_mut().zip(previous).zip(contacts)
        {
            // Inelastic/frictional contact follows the corrected displacement.
            // This stabilizes resting limbs without the old upright-body clamp.
            b.vel = ((b.pos - pos) * 3.).clamp_length_max(MAX_SPEED) * 0.997;
            let normal = contact.normalize_or_zero();
            if normal != Vec2::ZERO {
                let incoming = old_vel.dot(normal);
                let tangent = b.vel - normal * b.vel.dot(normal);
                // Source fixture restitution=.2, friction=.5 against .3
                // terrain: Box2D combines the friction geometrically.
                // Depenetration moves a limb out of terrain without giving
                // it extra rebound speed.
                let outgoing = if incoming < -1. {
                    -incoming * 0.2
                } else {
                    incoming.max(0.)
                };
                b.vel = tangent * (1. - (0.5_f32 * 0.3).sqrt()) + normal * outgoing;
            }
            b.spin = ((b.angle - angle) * 3.).clamp(-MAX_SPIN, MAX_SPIN) * 0.98;
        }
    }
}
fn unlock_gorge_secret(corpse: &Ragdoll, controlled_unit: usize, secrets: &mut Vec<String>) {
    // PhysActor.EnterFrame uses rdBody, not the living unit's foot origin.
    // UT.inBox excludes all four boundaries.
    // Game.changePlayer updates Unit.human when switching heroes, including
    // a unit whose corpse already exists; retain identity instead of a bool
    // snapshot at death.
    if corpse.unit_index == controlled_unit
        && corpse.map == "gorge"
        && corpse.bodies.first().is_some_and(|body| {
            body.pos.x > 300. && body.pos.x < 430. && body.pos.y > -1000. && body.pos.y < 60.
        })
        && !secrets.iter().any(|id| id == "secret1")
    {
        secrets.push("secret1".into());
    }
}
pub(super) fn advance(
    mut commands: Commands,
    mut game: ResMut<Match>,
    assets: Res<Ragdolls>,
    mut corpses: Query<(Entity, &mut Ragdoll)>,
    mut order: Local<Vec<Entity>>,
) {
    if game.paused || !game.arena_visible() {
        return;
    }
    let focus = game.spectate.unwrap_or(game.world.controlled_unit);
    let mut newest: Option<(u32, Point)> = None;
    // PhysWorld.hitCorpse for hits the core registered against last tick's
    // corpse list (World::corpses order == `order`).
    let hits: Vec<(usize, Point, Point, f64)> = game
        .world
        .events
        .iter()
        .filter_map(|e| match e {
            sfh_core::Event::CorpseHit {
                corpse,
                pos,
                from,
                force,
            } => Some((*corpse, *pos, *from, *force)),
            _ => None,
        })
        .collect();
    for (index, _pos, from, force) in hits {
        let Some(&entity) = order.get(index) else {
            continue;
        };
        if let Ok((_, mut corpse)) = corpses.get_mut(entity) {
            let mut seed = (game.world.tick ^ index as u64).wrapping_mul(0x9e3779b97f4a7c15) | 1;
            // impulseAll(null, -0.5, 0.5)
            for body in &mut corpse.bodies {
                let kick = Vec2::new(random(&mut seed) - 0.5, random(&mut seed) - 0.5);
                body.vel += kick * body.inv_mass;
            }
            if force != 0.
                && let Some(torso) = corpse.bodies.first_mut()
            {
                let target = Vec2::new(torso.pos.x, torso.pos.y);
                let dir = (target - Vec2::new(from.x as f32, from.y as f32))
                    .try_normalize()
                    .unwrap_or(Vec2::X);
                torso.vel += dir * force as f32 * torso.inv_mass;
            }
        }
    }
    order.clear();
    let mut torsos = Vec::new();
    let mut unit_torsos: Vec<Option<(u32, Point)>> = vec![None; game.world.units.len()];
    for (entity, mut corpse) in &mut corpses {
        corpse.age += 1;
        let map = assets.maps.iter().find(|m| m.id == corpse.map);
        step(&mut corpse, map);
        if corpse.unit_index == focus
            && newest.is_none_or(|(age, _)| corpse.age < age)
            && let Some(torso) = corpse.bodies.first()
        {
            newest = Some((
                corpse.age,
                Point::new(torso.pos.x as f64, torso.pos.y as f64),
            ));
        }
        let controlled_unit = game.world.controlled_unit;
        unlock_gorge_secret(&corpse, controlled_unit, &mut game.achievements.secrets);
        if corpse.age >= corpse.lifetime {
            commands.entity(entity).despawn();
            continue;
        }
        if let Some(torso) = corpse.bodies.first() {
            let torso = Point::new(torso.pos.x as f64, torso.pos.y as f64);
            order.push(entity);
            torsos.push(torso);
            if let Some(newest) = unit_torsos.get_mut(corpse.unit_index)
                && newest.is_none_or(|(age, _)| corpse.age < age)
            {
                *newest = Some((corpse.age, torso));
            }
        }
    }
    game.corpse_focus = newest.map(|(_, torso)| torso);
    game.world.corpses = torsos;
    // AI.as:547-548: bots aim at the dead target's ragdoll.
    for (unit, torso) in game.world.units.iter_mut().zip(unit_torsos) {
        unit.corpse = torso.map(|(_, pos)| pos);
    }
}
pub(super) fn present(
    game: Res<Match>,
    corpses: Query<&Ragdoll>,
    mut limbs: Query<(&Limb, &mut Transform)>,
) {
    for (limb, mut transform) in &mut limbs {
        if let Ok(corpse) = corpses.get(limb.root)
            && let Some(body) = corpse.bodies.get(limb.index)
        {
            *transform = xy(
                body.pos.x - game.camera.x as f32,
                body.pos.y - game.camera.y as f32,
                6.,
            );
            transform.rotation = Quat::from_rotation_z(-body.angle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn source() -> Catalog {
        read_json(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/derived/scripts/ragdolls.json"),
        )
    }
    fn corpse(c: &Catalog, u: &sfh_core::Unit) -> Ragdoll {
        let bodies = part_bodies(c, u);
        let joints = part_joints(c, &bodies, u, 0., 0, "none", &mut 1);
        Ragdoll {
            bodies,
            joints,
            map: "test".into(),
            age: 0,
            lifetime: c.lifetime_source_ticks,
            frigate_swept: false,
            unit_index: 0,
        }
    }
    #[test]
    fn gorge_secret_uses_human_torso_and_unlocks_once() {
        let c = source();
        // Feet y=80 are outside, while the source torso y=40 is inside.
        let u = sfh_core::Unit::new(Point::new(350., 80.), 0);
        let mut r = corpse(&c, &u);
        r.map = "gorge".into();
        r.unit_index = 2;
        let mut secrets = vec!["secret2".into()];
        unlock_gorge_secret(&r, 2, &mut secrets);
        unlock_gorge_secret(&r, 2, &mut secrets);
        assert_eq!(secrets, vec!["secret2", "secret1"]);
        let mut bots = Vec::new();
        unlock_gorge_secret(&r, 1, &mut bots);
        assert!(bots.is_empty());
        r.map = "canyon".into();
        unlock_gorge_secret(&r, 2, &mut bots);
        assert!(bots.is_empty());
        r.map = "gorge".into();
        unlock_gorge_secret(&r, 2, &mut bots);
        assert_eq!(
            bots,
            vec!["secret1"],
            "switching back restores source human ownership"
        );
    }
    #[test]
    fn gorge_secret_excludes_every_source_inbox_boundary() {
        let c = source();
        let u = sfh_core::Unit::new(Point::new(350., 80.), 0);
        let mut r = corpse(&c, &u);
        r.map = "gorge".into();
        for point in [
            Vec2::new(300., 0.),
            Vec2::new(430., 0.),
            Vec2::new(350., -1000.),
            Vec2::new(350., 60.),
            Vec2::new(299., 0.),
            Vec2::new(431., 0.),
            Vec2::new(350., -1001.),
            Vec2::new(350., 61.),
        ] {
            r.bodies[0].pos = point;
            let mut secrets = Vec::new();
            unlock_gorge_secret(&r, 0, &mut secrets);
            assert!(secrets.is_empty(), "source excludes {point:?}");
        }
        for point in [
            Vec2::new(300.001, 0.),
            Vec2::new(429.999, 0.),
            Vec2::new(350., -999.999),
            Vec2::new(350., 59.999),
        ] {
            r.bodies[0].pos = point;
            let mut secrets = Vec::new();
            unlock_gorge_secret(&r, 0, &mut secrets);
            assert_eq!(secrets, vec!["secret1"], "source includes {point:?}");
        }
    }
    #[test]
    fn source_skeleton_mirrors_and_blood_controls_joint_breaks() {
        let c = source();
        let mut u = sfh_core::Unit::new(Point::new(200., 300.), 0);
        let right = part_bodies(&c, &u);
        u.facing_left = true;
        let left = part_bodies(&c, &u);
        assert_eq!(right.len(), 14);
        assert_eq!(c.lifetime_source_ticks, 150);
        for (r, l) in right.iter().zip(&left) {
            assert!((r.pos.x + l.pos.x - 400.).abs() < 0.001);
            assert_eq!(r.pos.y, l.pos.y);
            assert!((r.angle + l.angle).abs() < 0.001);
        }
        assert_eq!(part_joints(&c, &left, &u, 1., 0, "none", &mut 1).len(), 13);
        assert_eq!(part_joints(&c, &left, &u, 1., 2, "none", &mut 1).len(), 0);
        assert_eq!(
            part_joints(&c, &left, &u, 0., 0, "bodypop", &mut 1).len(),
            0
        );
    }
    #[test]
    fn freefall_uses_source_gravity_and_space_is_weightless() {
        let c = source();
        let u = sfh_core::Unit::new(Point::new(200., 300.), 0);
        let mut falling = corpse(&c, &u);
        falling.joints.clear();
        let start = falling.bodies[0].pos.y;
        for _ in 0..30 {
            step(&mut falling, None)
        }
        assert!(falling.bodies[0].pos.y > start + 130. && falling.bodies[0].pos.y < start + 160.);
        let mut floating = corpse(&c, &u);
        floating.joints.clear();
        let map = PhysicsMap {
            id: "space".into(),
            physics_profile: "space".into(),
            static_physics_boxes: vec![],
        };
        for _ in 0..30 {
            step(&mut floating, Some(&map))
        }
        assert_eq!(floating.bodies[0].pos.y, start);
    }
    #[test]
    fn large_corpse_impulses_respect_box2d_motion_limits() {
        let c = source();
        let u = sfh_core::Unit::new(Point::new(200., 300.), 0);
        let mut ragdoll = corpse(&c, &u);
        ragdoll.joints.clear();
        ragdoll.bodies.truncate(1);
        let body = &mut ragdoll.bodies[0];
        let origin = body.pos;
        let angle = body.angle;
        body.vel = Vec2::new(500., -500.);
        body.spin = 10.;

        step(&mut ragdoll, None);

        let body = &ragdoll.bodies[0];
        assert!(body.pos.distance(origin) <= 60.01);
        assert!((body.angle - angle).abs() <= PI * 0.5 + 0.001);
    }
    #[test]
    fn articulated_body_falls_and_settles_without_losing_its_limbs() {
        let c = source();
        let u = sfh_core::Unit::new(Point::new(200., 200.), 0);
        let mut r = corpse(&c, &u);
        r.bodies[0].vel = Vec2::new(9., -2.);
        let map = PhysicsMap {
            id: "test".into(),
            physics_profile: "".into(),
            static_physics_boxes: vec![StaticBox {
                x: 200.,
                y: 320.,
                width: 1000.,
                height: 40.,
                rotation_degrees: 0.,
            }],
        };
        for _ in 0..149 {
            step(&mut r, Some(&map));
        }
        for b in &r.bodies {
            assert!(b.pos.is_finite() && b.angle.is_finite());
            assert!(b.pos.y < 330., "limb tunneled through floor: {:?}", b.pos);
        }
        for j in &r.joints {
            let a = &r.bodies[j.a];
            let b = &r.bodies[j.b];
            let gap =
                (a.pos + rotate(j.local_a, a.angle) - b.pos - rotate(j.local_b, b.angle)).length();
            assert!(gap < 3., "joint stretched {gap}");
        }
        assert!(
            r.bodies.iter().any(|b| b.angle.abs() > 0.5),
            "corpse still uses a rigid standing pose"
        );
    }
    #[test]
    fn all_source_maps_keep_articulated_corpses_finite_for_their_full_lifetime() {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/derived/scripts");
        let c = source();
        let maps: Maps = read_json(root.join("map_runtime.json"));
        assert_eq!(maps.maps.len(), 13);
        for map in &maps.maps {
            let manifest: serde_json::Value = read_json(root.join(format!("{}.json", map.id)));
            let spawns = manifest["spawns"].as_array().unwrap();
            for spawn in [spawns.first().unwrap(), spawns.last().unwrap()] {
                let u = sfh_core::Unit::new(
                    Point::new(spawn["x"].as_f64().unwrap(), spawn["y"].as_f64().unwrap()),
                    0,
                );
                let mut r = corpse(&c, &u);
                r.bodies[0].vel = Vec2::new(15., -4.);
                for _ in 0..149 {
                    step(&mut r, Some(map));
                }
                for b in &r.bodies {
                    assert!(
                        b.pos.is_finite() && b.vel.is_finite() && b.angle.is_finite(),
                        "{} produced unstable corpse",
                        map.id
                    );
                }
                for j in &r.joints {
                    let a = &r.bodies[j.a];
                    let b = &r.bodies[j.b];
                    let gap =
                        (a.pos + rotate(j.local_a, a.angle) - b.pos - rotate(j.local_b, b.angle))
                            .length();
                    assert!(gap < 10., "{} detached a constrained limb by {gap}", map.id);
                }
            }
        }
    }
    #[test]
    fn source_phys_rigs_keep_every_saved_costume_and_skin_selector() {
        let c = source();
        for class in sfh_core::ClassId::ALL {
            for costume in class.frames() {
                for color in 1..=6 {
                    let frame = costume + color - 1;
                    for frames in c.rigs.values() {
                        let nodes = frames
                            .get(frame as usize - 1)
                            .expect("source costume frame");
                        for node in nodes {
                            if node.kind == "holster" {
                                continue;
                            }
                            let selectors = match node.kind.as_str() {
                                "face" => 3,
                                "hair" => 13,
                                _ => 1,
                            };
                            for selector in 1..=selectors {
                                for skin in 1..=if node.kind == "hair" { 1 } else { 8 } {
                                    assert!(
                                        c.cosmetic_parts.contains_key(&format!(
                                            "{}:{selector}:{skin}",
                                            node.symbol
                                        )),
                                        "missing corpse cosmetic {class:?}/{frame}/{}:{selector}:{skin}",
                                        node.symbol
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
