//! UnitMC1970's source display lists composed with the saved cosmetics.
//! A persistent sprite pool avoids replacing actors while images load.
use super::*;
#[path = "gameplay_status.rs"]
mod status_filters;

type Matrix = [f32; 6];
#[derive(Clone, Deserialize)]
struct Part {
    texture: String,
    width: f32,
    height: f32,
    pivot: [f32; 2],
}
#[derive(Clone, Deserialize)]
struct Tint {
    mult: [f32; 4],
    add: [f32; 4],
}
#[derive(Clone, Deserialize)]
struct Node {
    #[serde(default)]
    name: String,
    symbol: u32,
    matrix: Matrix,
    depth: u32,
    #[serde(default)]
    visible: Option<bool>,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    part_id: Option<String>,
    #[serde(default)]
    color_transform: Option<Tint>,
    #[serde(default)]
    draw_before_parent: bool,
}
#[derive(Deserialize)]
struct ArmFrame {
    front: Vec<Node>,
    back: Vec<Node>,
    hidden_clip: bool,
}
#[derive(Deserialize)]
struct Catalog {
    body_parts: HashMap<String, Part>,
    heads: HashMap<String, Vec<Node>>,
    faces: HashMap<String, Part>,
    hairs: HashMap<String, Part>,
    textures: HashMap<String, Part>,
    body_frames: Vec<Vec<Node>>,
    source_frames: Vec<u32>,
    #[serde(default)]
    rappel_arms: Vec<Node>,
    weapons: HashMap<String, HashMap<String, Vec<ArmFrame>>>,
    weapon_parts: HashMap<String, Part>,
    #[serde(default)]
    weapon_effects: HashMap<String, Vec<Part>>,
    #[serde(default)]
    weapon_effect_random: Vec<u32>,
    #[serde(default)]
    holsters: HashMap<String, Vec<Node>>,
    #[serde(default)]
    holster_parts: HashMap<String, Part>,
    #[serde(default)]
    secondary_slots: HashMap<String, String>,
}
#[derive(Resource)]
pub(super) struct GameplayActors {
    catalog: Option<Catalog>,
    images: HashMap<String, Handle<Image>>,
}
#[derive(Component)]
pub(super) struct ActorPart;
struct Placement {
    part: Part,
    matrix: Matrix,
    z: f32,
    color: Color,
}

fn compose(a: Matrix, b: Matrix) -> Matrix {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}
fn rotation(angle: f32, flip: f32, x: f32, y: f32, scale: f32) -> Matrix {
    let (sin, cos) = angle.sin_cos();
    [
        cos * scale * flip,
        sin * scale * flip,
        -sin * scale,
        cos * scale,
        x,
        y,
    ]
}
fn point(m: Matrix, p: [f32; 2]) -> [f32; 2] {
    [
        m[0] * p[0] + m[2] * p[1] + m[4],
        m[1] * p[0] + m[3] * p[1] + m[5],
    ]
}
fn tint(t: Option<&Tint>, alpha: f32) -> Color {
    t.map(|t| {
        Color::srgba(
            (t.mult[0] + t.add[0] / 255.).clamp(0., 1.),
            (t.mult[1] + t.add[1] / 255.).clamp(0., 1.),
            (t.mult[2] + t.add[2] / 255.).clamp(0., 1.),
            (t.mult[3] + t.add[3] / 255.).clamp(0., 1.) * alpha,
        )
    })
    .unwrap_or(Color::WHITE.with_alpha(alpha))
}
fn clip_index(length: usize, remaining: u32, duration: u32) -> usize {
    if length <= 1 {
        return 0;
    }
    duration
        .saturating_sub(remaining)
        .min(duration.saturating_sub(1)) as usize
        * length
        / duration.max(1) as usize
}
fn weapon_effect_age(frames: &[ArmFrame], frame_index: usize, front: bool, node: &Node) -> usize {
    // A nested MovieClip begins at frame 1 when placed at its source depth.
    // Stop at removal/replacement, even if the same symbol appears elsewhere.
    frames[..frame_index]
        .iter()
        .rev()
        .take_while(|frame| {
            let nodes = if front { &frame.front } else { &frame.back };
            nodes
                .iter()
                .any(|previous| previous.depth == node.depth && previous.symbol == node.symbol)
        })
        .count()
}
fn weapon_effect_frame(c: &Catalog, symbol: u32, age: usize, shot_seed: u32) -> Option<&Part> {
    let parts = c.weapon_effects.get(&symbol.to_string())?;
    let index = if c.weapon_effect_random.contains(&symbol) {
        // MuzzleFlash_*.frame1 chooses one original variant and stops. Ammo
        // changes on each shot and stays fixed for its visible arm clip; this
        // presentation selection does not consume simulation RNG.
        (shot_seed.wrapping_mul(2654435761) >> 16) as usize
    } else {
        age
    };
    parts.get(index % parts.len().max(1))
}
impl Placement {
    fn transform(&self, screen: bool) -> Transform {
        let m = self.matrix;
        let x = self.part.width * 0.5 - self.part.pivot[0];
        let y = self.part.height * 0.5 - self.part.pivot[1];
        let pos = point(m, [x, y]);
        let sx = m[0].hypot(m[1]);
        let sy = if sx > 0.0001 {
            (m[0] * m[3] - m[1] * m[2]) / sx
        } else {
            0.
        };
        let mut t = if screen {
            xy(pos[0], pos[1], self.z)
        } else {
            Transform::from_xyz(pos[0], -pos[1], self.z)
        };
        t.scale = Vec3::new(sx, sy, 1.);
        t.rotation = Quat::from_rotation_z(-m[1].atan2(m[0]));
        t
    }
    fn sprite(&self, image: Handle<Image>) -> Sprite {
        Sprite {
            image,
            custom_size: Some(Vec2::new(self.part.width, self.part.height)),
            color: self.color,
            ..default()
        }
    }
}
impl GameplayActors {
    /// Head-only layers for the HUD squad tiles (`Hud.as:221` setSkin): the
    /// same head + face + hair overrides the world actor applies, fitted into
    /// `rect`. `heads.json` bakes a default face/hair, so this is what makes a
    /// tile show the saved hero rather than a generic head.
    pub(super) fn head_tile(
        &self,
        hero: &HeroConfig,
        rect: [f32; 4],
        z: f32,
    ) -> Vec<(Sprite, Transform)> {
        let Some(catalog) = &self.catalog else {
            return Vec::new();
        };
        let head = hero.head_frame + hero.color.saturating_sub(1);
        let Some(nodes) = catalog.heads.get(&head.to_string()) else {
            return Vec::new();
        };
        let mut layers = Vec::new();
        for node in nodes {
            if node.visible == Some(false) {
                continue;
            }
            let part = match node.kind.as_str() {
                "face" => catalog
                    .faces
                    .get(&format!("{}:{}:{}", node.symbol, hero.face, hero.skin)),
                "hair" => catalog.hairs.get(&format!("{}:{}", node.symbol, hero.hair)),
                _ => node
                    .part_id
                    .as_ref()
                    .and_then(|id| catalog.textures.get(id)),
            };
            if let Some(part) = part {
                layers.push((part.clone(), node.matrix));
            }
        }
        if layers.is_empty() {
            return Vec::new();
        }
        let mut bounds = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for (part, m) in &layers {
            let cx = part.width * 0.5 - part.pivot[0];
            let cy = part.height * 0.5 - part.pivot[1];
            for (dx, dy) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let p = point(
                    *m,
                    [cx + dx * part.width * 0.5, cy + dy * part.height * 0.5],
                );
                bounds.0 = bounds.0.min(p[0]);
                bounds.1 = bounds.1.min(p[1]);
                bounds.2 = bounds.2.max(p[0]);
                bounds.3 = bounds.3.max(p[1]);
            }
        }
        let scale = (rect[2] / (bounds.2 - bounds.0).max(0.001))
            .min(rect[3] / (bounds.3 - bounds.1).max(0.001));
        let center = [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5];
        let middle = [(bounds.0 + bounds.2) * 0.5, (bounds.1 + bounds.3) * 0.5];
        layers
            .into_iter()
            .enumerate()
            .filter_map(|(index, (part, m))| {
                let image = self.images.get(&part.texture)?.clone();
                let x = part.width * 0.5 - part.pivot[0];
                let y = part.height * 0.5 - part.pivot[1];
                let p = point(m, [x, y]);
                let sx = m[0].hypot(m[1]);
                let sy = if sx > 0.0001 {
                    (m[0] * m[3] - m[1] * m[2]) / sx
                } else {
                    0.
                };
                let mut transform = xy(
                    center[0] + (p[0] - middle[0]) * scale,
                    center[1] + (p[1] - middle[1]) * scale,
                    z + index as f32 * 0.001,
                );
                transform.scale = Vec3::new(sx * scale, sy * scale, 1.);
                transform.rotation = Quat::from_rotation_z(-m[1].atan2(m[0]));
                Some((
                    Sprite {
                        image,
                        custom_size: Some(Vec2::new(part.width, part.height)),
                        ..default()
                    },
                    transform,
                ))
            })
            .collect()
    }

    /// Flash's embedded textures exist before spawn begins. Wait for just the
    /// active roster's entry sequence so async loading cannot consume the rope
    /// animation while its sprites are still absent.
    pub(super) fn ready_for_spawn(
        &self,
        world: &sfh_core::World,
        character: &CharacterDef,
        assets: &AssetServer,
    ) -> bool {
        if !self.enabled() {
            return true;
        }
        let mut required = std::collections::HashSet::new();
        for unit in &world.units {
            let mut pose = unit.clone();
            pose.animation = "spawn";
            pose.reload_ticks = 0;
            pose.fire_ticks = 0;
            let timing = world.weapon_timing(pose.loadout[pose.weapon_slot]);
            for tick in 0..34 {
                pose.anim_tick = tick;
                let Some(parts) = self.placements(&pose, character, timing, [0., 0.], 1., 0) else {
                    return false;
                };
                for part in parts {
                    required.insert(part.part.texture);
                }
            }
        }
        required.iter().all(|texture| {
            self.images
                .get(texture)
                .is_some_and(|image| assets.is_loaded_with_dependencies(image.id()))
        })
    }

    /// UnitMC.EnterFrame copies the local holder coordinates verbatim. Guns
    /// deliberately reads these before root scale/rotation; keep that source
    /// registration distinct from the transformed shoulder used by rendering.
    pub(super) fn weapon_source_registration(
        &self,
        u: &sfh_core::Unit,
        character: &CharacterDef,
    ) -> Option<Point> {
        let c = self.catalog.as_ref()?;
        let index = body_frame(character, u.animation, u.anim_tick, u.crouching);
        let holder = c
            .body_frames
            .get(index)?
            .iter()
            .find(|n| n.name == "arm1hold")?;
        Some(Point::new(holder.matrix[4] as f64, holder.matrix[5] as f64))
    }

    /// UnitMC.EnterFrame copies arm1hold's position into both weapon arms.
    /// Return source units relative to the feet, before camera translation.
    #[cfg(test)]
    pub(super) fn weapon_shoulder_offset(
        &self,
        u: &sfh_core::Unit,
        character: &CharacterDef,
    ) -> Option<Point> {
        let c = self.catalog.as_ref()?;
        let index = body_frame(character, u.animation, u.anim_tick, u.crouching);
        let holder = c
            .body_frames
            .get(index)?
            .iter()
            .find(|n| n.name == "arm1hold")?;
        let source_frame = *c.source_frames.get(index)?;
        let angle = if u.animation == "spawn" && source_frame < 52 {
            0.
        } else {
            (u.rotation as f32).to_radians()
        };
        let root = rotation(
            angle,
            if u.facing_left { -1. } else { 1. },
            0.,
            0.,
            u.size_scale() as f32,
        );
        let anchor = point(root, [holder.matrix[4], holder.matrix[5]]);
        Some(Point::new(anchor[0] as f64, anchor[1] as f64))
    }

    pub(super) fn enabled(&self) -> bool {
        self.catalog.is_some()
    }
    pub(super) fn load(root: &std::path::Path, assets: &AssetServer) -> Self {
        let path = root.join("derived/scripts/gameplay_actors.json");
        let catalog: Option<Catalog> =
            std::fs::read(&path)
                .ok()
                .and_then(|data| match serde_json::from_slice(&data) {
                    Ok(catalog) => Some(catalog),
                    Err(error) => {
                        warn!("Gameplay actor catalog {}: {error}", path.display());
                        None
                    }
                });
        let mut images = HashMap::new();
        if let Some(c) = &catalog {
            // Prewarm complete clips so the first reload/swap never makes a
            // sleeve, face or gun disappear while its next image is loading.
            for part in c
                .body_parts
                .values()
                .chain(c.faces.values())
                .chain(c.hairs.values())
                .chain(c.textures.values())
                .chain(c.weapon_parts.values())
                .chain(c.weapon_effects.values().flatten())
                .chain(c.holster_parts.values())
            {
                images
                    .entry(part.texture.clone())
                    .or_insert_with(|| assets.load(part.texture.clone()));
            }
        }
        Self { catalog, images }
    }
    fn placements(
        &self,
        u: &sfh_core::Unit,
        definition: &CharacterDef,
        timing: sfh_core::WeaponTiming,
        origin: [f32; 2],
        alpha: f32,
        unit: usize,
    ) -> Option<Vec<Placement>> {
        self.placements_with_flag(u, definition, timing, origin, alpha, unit, None)
    }
    fn placements_with_flag(
        &self,
        u: &sfh_core::Unit,
        definition: &CharacterDef,
        timing: sfh_core::WeaponTiming,
        origin: [f32; 2],
        alpha: f32,
        unit: usize,
        flag: Option<usize>,
    ) -> Option<Vec<Placement>> {
        let c = self.catalog.as_ref()?;
        let index = body_frame(definition, u.animation, u.anim_tick, u.crouching);
        let nodes = c.body_frames.get(index)?;
        let source_frame = *c.source_frames.get(index)?;
        // UnitMC.prepareSpawn / frame52 / frame58: keep the authored rope
        // gripping arms/head and the upright root until their source callbacks.
        let held_spawn = u.animation == "spawn" && source_frame < 58;
        let body = u.hero.body_frame + u.hero.color.saturating_sub(1);
        let head = u.hero.head_frame + u.hero.color.saturating_sub(1);
        // Every part uses one HeroConfig. No class/default-skin fallback.
        let skin = u.hero.skin;
        let scale = u.size_scale() as f32;
        let flip = if u.facing_left { -1. } else { 1. };
        let body_angle = if u.animation == "spawn" && source_frame < 52 {
            0.
        } else {
            (u.rotation as f32).to_radians()
        };
        let root = rotation(body_angle, flip, origin[0], origin[1], scale);
        let mut result = Vec::with_capacity(28);
        let offhand = 1 - u.weapon_slot;
        let holstered = match flag {
            Some(0) => "flag1",
            Some(_) => "flag2",
            None => weapon_key(u.loadout[offhand]),
        };
        let holster_rarity = if flag.is_some() {
            0
        } else if offhand == 0 {
            u.hero.primary_rarity
        } else {
            u.hero.secondary_rarity
        };
        // Gun Game: Unit.setGuns(gun, "Empty") leaves nothing to holster.
        let holster_slot = if flag.is_some() {
            "body"
        } else if u.gun_game {
            "none"
        } else {
            c.secondary_slots
                .get(holstered)
                .map(String::as_str)
                .unwrap_or("body")
        };
        for node in nodes {
            if node.name == "rope"
                && node.visible != Some(false)
                && let Some(part) = c.textures.get(&node.symbol.to_string())
            {
                result.push(Placement {
                    part: part.clone(),
                    matrix: compose(root, node.matrix),
                    z: actor_depth(unit, 1) + node.depth as f32 * 0.0005,
                    color: tint(node.color_transform.as_ref(), alpha),
                });
            }
            if node.visible == Some(false)
                || !matches!(
                    node.name.as_str(),
                    "body"
                        | "waist"
                        | "legup1"
                        | "legup2"
                        | "leglow1"
                        | "leglow2"
                        | "foot1"
                        | "foot2"
                )
            {
                continue;
            }
            let part = c
                .body_parts
                .get(&format!("{}:{body}:{skin}", node.symbol))?;
            result.push(Placement {
                part: part.clone(),
                matrix: compose(root, node.matrix),
                z: actor_depth(unit, 1) + node.depth as f32 * 0.0005,
                color: tint(node.color_transform.as_ref(), alpha),
            });
            let slot = match node.name.as_str() {
                "legup1" => "frontLeg",
                "legup2" => "backLeg",
                name => name,
            };
            if slot == holster_slot
                && let Some(children) = c.holsters.get(&format!("{body}:{slot}"))
            {
                for child in children {
                    let Some(part) = c
                        .holster_parts
                        .get(&format!("{holstered}:{holster_rarity}:{}", child.symbol))
                    else {
                        continue;
                    };
                    result.push(Placement {
                        part: part.clone(),
                        matrix: compose(compose(root, node.matrix), child.matrix),
                        z: actor_depth(unit, 1)
                            + node.depth as f32 * 0.0005
                            + if child.draw_before_parent {
                                -0.0001
                            } else {
                                0.0001
                            },
                        color: tint(node.color_transform.as_ref(), alpha),
                    });
                }
            }
        }
        let pose = &definition.frames[index];
        let anchor = point(root, pose.shoulder);
        // Unit.as:784 aims from the raw arm1 registration and its authored
        // slope correction. The transformed shoulder is only the rendering
        // anchor; using it as the aim pivot diverges from the shot direction
        // on slopes and for scaled classes.
        let aim = (u.aim.y as f32 - u.pos.y as f32 - pose.shoulder[1])
            .atan2(u.aim.x as f32 - u.pos.x as f32 - pose.shoulder[0] - u.rotation as f32 * 1.2);
        let weapon = u.loadout[u.weapon_slot];
        let clips = c.weapons.get(weapon_key(weapon))?;
        let (clip, remaining, duration) = if u.reload_ticks > 0 {
            ("reload", u.reload_ticks, timing.reload_ticks)
        } else if u.fire_ticks > 0 {
            // Guns.setFrame: isDual shots alternate "<frame>_fire2" (melee stab).
            let alt = u.fire_alt && clips.contains_key("fire2");
            (
                if alt { "fire2" } else { "fire" },
                u.fire_ticks,
                timing.fire_ticks,
            )
        } else {
            ("idle", 0, 1)
        };
        let frames = clips.get(clip).or_else(|| clips.get("idle"))?;
        let frame_index = clip_index(frames.len(), remaining, duration);
        let frame = frames.get(frame_index)?;
        let rarity = if u.weapon_slot == 0 {
            u.hero.primary_rarity
        } else {
            u.hero.secondary_rarity
        };
        // Mirroring the local Y axis preserves the source gun's forward axis.
        let mut arms = rotation(aim, 1., anchor[0], anchor[1], scale);
        arms[2] *= flip;
        arms[3] *= flip;
        for (nodes, z, front) in [
            (&frame.back, actor_depth(unit, 0), false),
            (&frame.front, actor_depth(unit, 3), true),
        ] {
            if held_spawn {
                continue;
            }
            for node in nodes {
                if node.visible == Some(false) {
                    continue;
                }
                let part = if matches!(node.name.as_str(), "gun" | "gun2" | "clip" | "part") {
                    let hidden = node.symbol == 844 && frame.hidden_clip;
                    c.weapon_parts.get(&format!(
                        "{}:{}:{rarity}:{}",
                        node.symbol,
                        weapon_key(weapon),
                        u8::from(hidden)
                    ))
                } else if node.name.is_empty() {
                    weapon_effect_frame(
                        c,
                        node.symbol,
                        weapon_effect_age(frames, frame_index, front, node),
                        u.ammo.wrapping_add(unit as u32 * 31),
                    )
                } else {
                    c.body_parts.get(&format!("{}:{body}:{skin}", node.symbol))
                };
                let Some(part) = part else {
                    continue;
                };
                result.push(Placement {
                    part: part.clone(),
                    matrix: compose(arms, node.matrix),
                    z: z + node.depth as f32 * 0.0005,
                    color: tint(node.color_transform.as_ref(), alpha),
                });
            }
        }
        if held_spawn {
            let holder = nodes.iter().find(|n| n.name == "arm1hold")?;
            for node in &c.rappel_arms {
                if node.visible == Some(false) {
                    continue;
                }
                let part = c
                    .body_parts
                    .get(&format!("{}:{body}:{skin}", node.symbol))?;
                result.push(Placement {
                    part: part.clone(),
                    matrix: compose(compose(root, holder.matrix), node.matrix),
                    z: actor_depth(unit, 1)
                        + holder.depth as f32 * 0.0005
                        + node.depth as f32 * 0.000001,
                    color: tint(holder.color_transform.as_ref(), alpha),
                });
            }
        }
        let head_holder = nodes.iter().find(|n| n.name == "headhold")?;
        let head_root = if held_spawn {
            compose(root, head_holder.matrix)
        } else {
            let anchor = point(root, pose.head);
            let angle = head_rotation(aim, body_angle, u.facing_left);
            rotation(angle, flip, anchor[0], anchor[1], scale)
        };
        for node in c.heads.get(&head.to_string())? {
            if node.visible == Some(false) {
                continue;
            }
            let part = match node.kind.as_str() {
                "face" => c
                    .faces
                    .get(&format!("{}:{}:{skin}", node.symbol, u.hero.face)),
                "hair" => c.hairs.get(&format!("{}:{}", node.symbol, u.hero.hair)),
                _ => node.part_id.as_ref().and_then(|id| c.textures.get(id)),
            }?;
            result.push(Placement {
                part: part.clone(),
                matrix: compose(head_root, node.matrix),
                z: if held_spawn {
                    actor_depth(unit, 1)
                        + head_holder.depth as f32 * 0.0005
                        + node.depth as f32 * 0.000001
                } else {
                    actor_depth(unit, 2) + node.depth as f32 * 0.0005
                },
                color: tint(
                    if held_spawn {
                        head_holder.color_transform.as_ref()
                    } else {
                        node.color_transform.as_ref()
                    },
                    alpha,
                ),
            });
        }
        Some(result)
    }
    pub(super) fn spawn_corpse_parts(
        &self,
        commands: &mut Commands,
        parent: Entity,
        u: &sfh_core::Unit,
        content: &Content,
    ) -> bool {
        let timing = sfh_core::WeaponTiming {
            weapon: u.loadout[u.weapon_slot],
            fire_ticks: 1,
            reload_ticks: 1,
        };
        let Some(parts) = self.placements(u, &content.character, timing, [0., 0.], 1., 0) else {
            return false;
        };
        if parts
            .iter()
            .any(|p| !self.images.contains_key(&p.part.texture))
        {
            return false;
        }
        commands.entity(parent).with_children(|parent| {
            for mut part in parts {
                // CorpseActor's origin is the center at feet minus30.
                part.matrix[5] += 30.;
                part.z -= actor_depth(0, 0);
                parent.spawn((
                    part.sprite(self.images[&part.part.texture].clone()),
                    part.transform(false),
                ));
            }
        });
        true
    }
}

pub(super) fn present(
    mut commands: Commands,
    game: Res<Match>,
    content: Res<Content>,
    assets: Res<AssetServer>,
    mut actors: ResMut<GameplayActors>,
    mut images: ResMut<Assets<Image>>,
    save: Option<Res<SaveGame>>,
    mut filter_cache: Local<HashMap<usize, status_filters::PoseFilterCache>>,
    mut pool: Query<(Entity, &mut Sprite, &mut Transform, &mut Visibility), With<ActorPart>>,
    mut legacy: Query<
        (&mut Visibility, Option<&Body>, Option<&Attachment>),
        (Without<ActorPart>, Or<(With<Body>, With<Attachment>)>),
    >,
) {
    let mut sprites: Vec<(Sprite, Transform)> = Vec::new();
    let mut covered = std::collections::HashSet::new();
    if game.arena_visible() {
        for (index, u) in game.world.units.iter().enumerate() {
            if u.dead {
                continue;
            }
            if actors.enabled() {
                covered.insert(index);
            }
            // Status.as:934-947 (focused/source team 1 ghost at 0.2).
            let alpha = original_ui::gameplay_ui::cloak_alpha(&game.world, index).0;
            let timing = game.world.weapon_timing(u.loadout[u.weapon_slot]);
            let flag = game
                .world
                .flags
                .iter()
                .find(|flag| flag.carrier == Some(index))
                .map(|flag| flag.team);
            let Some(unit_parts) = actors.placements_with_flag(
                u,
                &content.character,
                timing,
                [
                    (u.pos.x - game.camera.x) as f32,
                    (u.pos.y - game.camera.y) as f32,
                ],
                alpha,
                index,
                flag,
            ) else {
                continue;
            };
            let mut ready = true;
            for part in &unit_parts {
                let handle = actors
                    .images
                    .entry(part.part.texture.clone())
                    .or_insert_with(|| assets.load(part.part.texture.clone()));
                ready &= assets.is_loaded_with_dependencies(handle.id());
            }
            if !ready {
                continue;
            }
            // Flash filters apply to the complete UnitMC, after the parts
            // have been composited. Never outline individual joints/parts.
            let anchor = [
                (u.pos.x - game.camera.x) as f32,
                (u.pos.y - game.camera.y) as f32,
            ];
            // SD.graphPart: 2 lights every shooter, 1 only the focused unit.
            let particles = save
                .as_ref()
                .map_or(2, |save| save.0.profile.settings.graph_particles);
            let lit = particles >= 2 || particles == 1 && index == game.world.controlled_unit;
            let flash = game
                .world
                .events
                .iter()
                .rev()
                .find_map(|event| match event {
                    sfh_core::Event::FireFlash { unit, rot } if lit && *unit == index => {
                        // Math.random() < 0.5 between the two highlight colours.
                        let bright = (rot.to_bits() ^ game.world.tick)
                            .count_ones()
                            .is_multiple_of(2);
                        Some(status_filters::fire_flash(*rot as f32, bright))
                    }
                    _ => None,
                });
            let (filtered, replace_actor) = status_filters::render(
                filter_cache.entry(index).or_default(),
                game.world.tick,
                u.status_visual.as_ref().unwrap_or(&u.status),
                u.armor as f32,
                u.armor_max as f32,
                game.world.juggernaut == Some(index),
                save.as_ref()
                    .is_none_or(|save| save.0.profile.settings.graph_glow),
                flash,
                &unit_parts,
                &actors.images,
                &mut images,
                anchor,
                alpha,
            );
            sprites.extend(filtered);
            if replace_actor {
                continue;
            }
            for part in &unit_parts {
                sprites.push((
                    part.sprite(actors.images[&part.part.texture].clone()),
                    part.transform(true),
                ));
            }
        }
    }
    if !game.arena_visible() {
        filter_cache.clear();
    }
    for (mut vis, body, attachment) in &mut legacy {
        let index = body.map(|b| b.0).or_else(|| attachment.map(|a| a.unit));
        if index.is_some_and(|i| covered.contains(&i)) {
            *vis = Visibility::Hidden;
        }
    }
    let mut slots = pool.iter_mut();
    for (sprite, transform) in sprites {
        if let Some((_, mut s, mut t, mut v)) = slots.next() {
            *s = sprite;
            *t = transform;
            *v = Visibility::Visible;
        } else {
            commands.spawn((sprite, transform, Visibility::Visible, ActorPart));
        }
    }
    for (_, _, _, mut vis) in slots {
        *vis = Visibility::Hidden;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_clip_maps_fast_and_slow_reload_to_full_animation() {
        assert_eq!(clip_index(42, 60, 60), 0);
        assert_eq!(clip_index(42, 30, 60), 21);
        assert_eq!(clip_index(42, 1, 60), 41);
        assert_eq!(clip_index(42, 15, 15), 0);
        assert_eq!(clip_index(42, 1, 15), 39);
    }
    #[test]
    fn mirrored_body_keeps_original_head_registration() {
        let m = rotation(std::f32::consts::FRAC_PI_2, -1., 100., 200., 0.5);
        let p = point(m, [10., -40.]);
        assert!((p[0] - 120.).abs() < 0.001);
        assert!((p[1] - 195.).abs() < 0.001);
    }
    #[test]
    fn every_saved_cosmetic_and_runtime_weapon_produces_a_complete_combat_rig() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let actors = GameplayActors {
            catalog: Some(read_json(root.join("derived/scripts/gameplay_actors.json"))),
            images: HashMap::new(),
        };
        let character: CharacterDef = read_json(root.join("derived/scripts/character.json"));
        let mut unit = sfh_core::Unit::new(Point::new(100., 200.), 1);
        unit.animation = "idle";
        for class in sfh_core::ClassId::ALL {
            for costume in class.frames() {
                for color in 1..=6 {
                    for skin in 1..=8 {
                        unit.hero = sfh_core::HeroConfig::for_class(class);
                        unit.hero.body_frame = costume;
                        unit.hero.head_frame = costume;
                        unit.hero.color = color;
                        unit.hero.skin = skin;
                        unit.hero.face = 3;
                        unit.hero.hair = 13;
                        let timing = sfh_core::WeaponTiming {
                            weapon: unit.loadout[0],
                            fire_ticks: 3,
                            reload_ticks: 42,
                        };
                        assert!(
                            actors
                                .placements(&unit, &character, timing, [0., 0.], 1., 0)
                                .is_some(),
                            "missing source cosmetics {class:?}/{costume}/{color}/{skin}"
                        );
                    }
                }
            }
        }
        for weapon in WeaponId::catalog() {
            unit.loadout[0] = weapon;
            for rarity in 0..=5 {
                unit.hero.primary_rarity = rarity;
                for (reload, fire) in [(0, 0), (21, 0), (0, 2)] {
                    unit.reload_ticks = reload;
                    unit.fire_ticks = fire;
                    let timing = sfh_core::WeaponTiming {
                        weapon,
                        fire_ticks: 3,
                        reload_ticks: 42,
                    };
                    assert!(
                        actors
                            .placements(&unit, &character, timing, [0., 0.], 1., 0)
                            .is_some(),
                        "missing source weapon {} rarity{rarity}",
                        weapon.name()
                    );
                }
            }
        }
    }
    #[test]
    fn swapping_to_secondary_holsters_original_primary_with_its_own_rarity() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let actors = GameplayActors {
            catalog: Some(read_json(root.join("derived/scripts/gameplay_actors.json"))),
            images: HashMap::new(),
        };
        let character: CharacterDef = read_json(root.join("derived/scripts/character.json"));
        let mut unit = sfh_core::Unit::new(Point::new(100., 200.), 1);
        unit.animation = "idle";
        unit.hero.primary_rarity = 3;
        unit.hero.secondary_rarity = 2;
        let timing = sfh_core::WeaponTiming {
            weapon: unit.loadout[0],
            fire_ticks: 3,
            reload_ticks: 42,
        };
        let c = actors.catalog.as_ref().unwrap();
        let sidearm = &c.holster_parts["P99:2:844"].texture;
        let rifle = &c.holster_parts["XM8A1:3:1362"].texture;
        let primary = actors
            .placements(&unit, &character, timing, [0., 0.], 1., 0)
            .unwrap();
        assert!(primary.iter().any(|p| &p.part.texture == sidearm));
        assert!(!primary.iter().any(|p| &p.part.texture == rifle));
        unit.weapon_slot = 1;
        let secondary = actors
            .placements(&unit, &character, timing, [0., 0.], 1., 0)
            .unwrap();
        assert!(secondary.iter().any(|p| &p.part.texture == rifle));
        assert!(!secondary.iter().any(|p| &p.part.texture == sidearm));
    }

    #[test]
    fn rappel_keeps_source_rope_lifecycle_and_holder_pose_until_show_guns() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let actors = GameplayActors {
            catalog: Some(read_json(root.join("derived/scripts/gameplay_actors.json"))),
            images: HashMap::new(),
        };
        let c = actors.catalog.as_ref().unwrap();
        let character: CharacterDef = read_json(root.join("derived/scripts/character.json"));
        let mut u = sfh_core::Unit::new(Point::new(100., 200.), 1);
        let timing = sfh_core::WeaponTiming {
            weapon: u.loadout[0],
            fire_ticks: 3,
            reload_ticks: 42,
        };
        let rope_texture = &c.textures["1967"].texture;
        for tick in 0..34 {
            u.anim_tick = tick;
            let index = body_frame(&character, "spawn", tick, false);
            let source = c.source_frames[index];
            let nodes = &c.body_frames[index];
            let source_rope = nodes.iter().find(|n| n.name == "rope");
            u.aim = Point::new(600., 40.);
            let parts = actors
                .placements(&u, &character, timing, [100., 200.], 1., 0)
                .unwrap();
            let rope = parts.iter().find(|p| &p.part.texture == rope_texture);
            assert_eq!(
                rope.is_some(),
                source_rope.is_some(),
                "source frame {source}"
            );
            if source < 58 {
                // Changing aim cannot rotate the hands off the rope or change
                // the authored headhold pose before frame58's showGuns().
                u.aim = Point::new(-500., 900.);
                let moved = actors
                    .placements(&u, &character, timing, [100., 200.], 1., 0)
                    .unwrap();
                assert_eq!(parts.len(), moved.len());
                for (before, after) in parts.iter().zip(moved.iter()) {
                    assert_eq!(before.matrix, after.matrix, "source frame {source}");
                }
            }
        }
        u.animation = "idle";
        u.anim_tick = 0;
        let parts = actors
            .placements(&u, &character, timing, [0., 0.], 1., 0)
            .unwrap();
        assert!(!parts.iter().any(|p| &p.part.texture == rope_texture));
    }

    #[test]
    fn shot_shoulder_is_the_rendered_weapon_arm_origin_for_every_pose_and_facing() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let actors = GameplayActors {
            catalog: Some(read_json(root.join("derived/scripts/gameplay_actors.json"))),
            images: HashMap::new(),
        };
        let c = actors.catalog.as_ref().unwrap();
        let character: CharacterDef = read_json(root.join("derived/scripts/character.json"));
        let source: serde_json::Value = read_json(root.join("derived/scripts/character.json"));
        for (index, frame) in c.source_frames.iter().enumerate() {
            assert_eq!(
                Some(*frame as u64),
                source["frames"][index]["source_frame"].as_u64()
            );
        }
        let mut u = sfh_core::Unit::new(Point::new(100., 200.), 1);
        let weapon = weapon_key(u.loadout[0]);
        let gun_node = c.weapons[weapon]["idle"][0]
            .front
            .iter()
            .find(|n| n.name == "gun")
            .unwrap();
        let gun_part =
            &c.weapon_parts[&format!("{}:{weapon}:{}:0", gun_node.symbol, u.hero.primary_rarity)];
        let timing = sfh_core::WeaponTiming {
            weapon: u.loadout[0],
            fire_ticks: 3,
            reload_ticks: 42,
        };
        // Recover the parent's origin from its rendered gun child. This checks
        // the helper against the actual composition, including mirrored local Y
        // and slope rotation, instead of duplicating its holder calculation.
        let m = gun_node.matrix;
        let det = m[0] * m[3] - m[1] * m[2];
        let inverse = [
            m[3] / det,
            -m[1] / det,
            -m[2] / det,
            m[0] / det,
            (m[2] * m[5] - m[3] * m[4]) / det,
            (m[1] * m[4] - m[0] * m[5]) / det,
        ];
        for (pose, tick) in [("run1", 0), ("run1", 11), ("duck", 0), ("duck", 12)] {
            for left in [false, true] {
                for slope in [-25., 0., 35.] {
                    u.animation = pose;
                    u.anim_tick = tick;
                    u.crouching = pose == "duck";
                    u.facing_left = left;
                    u.rotation = slope;
                    u.aim = Point::new(if left { -300. } else { 700. }, 75.);
                    let shoulder = actors.weapon_shoulder_offset(&u, &character).unwrap();
                    let registration = actors.weapon_source_registration(&u, &character).unwrap();
                    let pose_index = body_frame(&character, pose, tick, u.crouching);
                    // Source registration deliberately ignores root scale,
                    // slope and facing, matching UnitMC.EnterFrame verbatim.
                    assert_eq!(
                        registration,
                        Point::new(
                            character.frames[pose_index].shoulder[0] as f64,
                            character.frames[pose_index].shoulder[1] as f64
                        )
                    );
                    let parts = actors
                        .placements(&u, &character, timing, [100., 200.], 1., 0)
                        .unwrap();
                    let gun = parts
                        .iter()
                        .find(|p| p.part.texture == gun_part.texture)
                        .unwrap();
                    let rendered_parent = compose(gun.matrix, inverse);
                    assert!(
                        (rendered_parent[4] as f64 - 100. - shoulder.x).abs() < 0.0001,
                        "{pose}/{tick}/{left}/{slope}: x"
                    );
                    assert!(
                        (rendered_parent[5] as f64 - 200. - shoulder.y).abs() < 0.0001,
                        "{pose}/{tick}/{left}/{slope}: y"
                    );
                    let shot_angle = (u.aim.y - u.pos.y - registration.y)
                        .atan2(u.aim.x - u.pos.x - registration.x - u.rotation * 1.2);
                    let rendered_angle = rendered_parent[1].atan2(rendered_parent[0]) as f64;
                    assert!(
                        (rendered_angle - shot_angle).abs() < 0.0001,
                        "{pose}/{tick}/{left}/{slope}: visual gun and shot must use the same source aim pivot"
                    );
                }
            }
        }
    }

    #[test]
    fn authored_muzzle_flashes_shells_and_melee_trails_are_actually_rendered() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let actors = GameplayActors {
            catalog: Some(read_json(root.join("derived/scripts/gameplay_actors.json"))),
            images: HashMap::new(),
        };
        let c = actors.catalog.as_ref().unwrap();
        let character: CharacterDef = read_json(root.join("derived/scripts/character.json"));
        let mut u = sfh_core::Unit::new(Point::new(100., 200.), 1);
        u.animation = "idle";
        let mut observed = std::collections::HashSet::new();
        for weapon in WeaponId::catalog() {
            u.loadout[0] = weapon;
            for clip in ["fire", "fire2", "reload"] {
                let Some(frames) = c.weapons[weapon_key(weapon)].get(clip) else {
                    continue;
                };
                u.fire_alt = clip == "fire2";
                let duration = frames.len() as u32;
                let timing = sfh_core::WeaponTiming {
                    weapon,
                    fire_ticks: duration,
                    reload_ticks: duration,
                };
                for (index, frame) in frames.iter().enumerate() {
                    u.fire_ticks = if clip.starts_with("fire") {
                        duration - index as u32
                    } else {
                        0
                    };
                    u.reload_ticks = if clip == "reload" {
                        duration - index as u32
                    } else {
                        0
                    };
                    let placements = actors
                        .placements(&u, &character, timing, [100., 200.], 1., 0)
                        .unwrap();
                    for (nodes, front) in [(&frame.front, true), (&frame.back, false)] {
                        for node in nodes
                            .iter()
                            .filter(|node| node.name.is_empty() && node.visible != Some(false))
                        {
                            let age = weapon_effect_age(frames, index, front, node);
                            let part = weapon_effect_frame(c, node.symbol, age, u.ammo).unwrap();
                            assert!(
                                placements.iter().any(|p| p.part.texture == part.texture),
                                "missing original weapon effect {weapon:?}/{clip}/{index}/{}",
                                node.symbol
                            );
                            observed.insert(node.symbol);
                        }
                    }
                }
            }
        }
        assert_eq!(observed.len(), c.weapon_effects.len());
        assert!(observed.contains(&916), "rifle muzzle flash");
        assert!(observed.contains(&848), "pistol muzzle flash");
        assert!(observed.contains(&1952), "source melee trail");
        // Source MuzzleFlash frame1 uses gotoAndStop, so it must not advance
        // through its variants as the arm's fire animation progresses.
        assert_eq!(
            weapon_effect_frame(c, 916, 0, 19).unwrap().texture,
            weapon_effect_frame(c, 916, 2, 19).unwrap().texture
        );
    }

    #[test]
    fn alternate_dual_shots_play_the_source_fire2_clip_such_as_the_knife_stab() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let actors = GameplayActors {
            catalog: Some(read_json(root.join("derived/scripts/gameplay_actors.json"))),
            images: HashMap::new(),
        };
        let c = actors.catalog.as_ref().unwrap();
        // Arm1965 labels knife_fire (835-847, overhead slash) / knife_fire2
        // (849-861, forward stab); every isDual weapon carries both.
        for weapon in [
            "Knife",
            "Club",
            "Axe",
            "Katana",
            "Stun Baton",
            "BM9",
            "Judge",
            "Sawed-Off",
            "Uzi",
            "FMG9",
        ] {
            assert!(
                c.weapons[weapon].contains_key("fire2"),
                "{weapon} has fire2"
            );
        }
        let character: CharacterDef = read_json(root.join("derived/scripts/character.json"));
        let mut u = sfh_core::Unit::new(Point::new(100., 200.), 1);
        u.animation = "idle";
        u.loadout[0] = WeaponId::Knife;
        let duration = c.weapons["Knife"]["fire"].len() as u32;
        let timing = sfh_core::WeaponTiming {
            weapon: WeaponId::Knife,
            fire_ticks: duration,
            reload_ticks: 1,
        };
        u.fire_ticks = duration / 2;
        let matrices = |u: &sfh_core::Unit| -> Vec<Matrix> {
            actors
                .placements(u, &character, timing, [100., 200.], 1., 0)
                .unwrap()
                .iter()
                .map(|p| p.matrix)
                .collect()
        };
        let slash = matrices(&u);
        u.fire_alt = true;
        let stab = matrices(&u);
        assert_ne!(slash, stab, "the alternate shot must use the stab pose");
    }
}
