//! Campaign route and source Custom Game panel.
use super::ui_theme::{self as theme, Align, palette};
use super::*;

#[derive(Clone, Default)]
pub(super) struct Motion {
    scroll: f32,
    clock: f64,
    drag: Option<(f32, f32)>,
}

pub(super) fn drag_input(ui: &mut OriginalUi, game: &Match, mouse: &ButtonInput<MouseButton>) {
    if game.screen != Screen::Menu || ui.page != "missions" || ui.reward_open {
        ui.campaign_motion.drag = None;
        return;
    }
    if !mouse.pressed(MouseButton::Left) {
        ui.campaign_motion.drag = None;
    } else if let Some((start, offset)) = ui.campaign_motion.drag {
        ui.campaign_scroll = offset + start - game.pointer.x;
    } else if mouse.just_pressed(MouseButton::Left)
        && game.pointer_inside
        && (0. ..515.).contains(&game.pointer.x)
        && (140. ..465.).contains(&game.pointer.y)
        && hovered_hit(&ui.hits, game.pointer, true).is_none()
    {
        ui.campaign_motion.drag = Some((game.pointer.x, ui.campaign_scroll));
    }
}
impl Motion {
    fn advance(&mut self, target: f32, clock: f64) {
        // Menu.EnterFrame: cont.x += (tempPo.x - cont.x) * .3 at 30 Hz.
        let frames = ((clock - self.clock).max(0.) * 30.) as f32;
        self.scroll += (target - self.scroll) * (1. - 0.7_f32.powf(frames));
        self.clock = clock;
    }
}

#[derive(Component)]
enum CampaignVisual {
    Image {
        rect: [f32; 4],
        source_size: [f32; 2],
        z: f32,
        bob: bool,
    },
    Line {
        a: Vec2,
        b: Vec2,
        width: f32,
        z: f32,
    },
}
impl CampaignVisual {
    fn apply(
        &self,
        motion: &Motion,
        sprite: &mut Sprite,
        transform: &mut Transform,
        visibility: &mut Visibility,
    ) {
        let offset = Vec2::new(motion.scroll, 0.);
        match *self {
            Self::Image {
                mut rect,
                source_size,
                z,
                bob,
            } => {
                rect[0] -= motion.scroll;
                if bob {
                    rect[1] += (motion.clock as f32).cos() * 3.;
                }
                let [left, top, width, height] = rect;
                let x = left.max(0.);
                let y = top.max(100.);
                let right = (left + width).min(515.);
                let bottom = (top + height).min(503.);
                *visibility = if right > x && bottom > y {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if right > x && bottom > y {
                    sprite.rect = Some(Rect::new(
                        (x - left) / width * source_size[0],
                        (y - top) / height * source_size[1],
                        (right - left) / width * source_size[0],
                        (bottom - top) / height * source_size[1],
                    ));
                    sprite.custom_size = Some(Vec2::new(right - x, bottom - y));
                    *transform = xy((x + right) * 0.5, (y + bottom) * 0.5, z);
                }
            }
            Self::Line { a, b, width, z } => {
                if let Some((a, b)) = clip_route_segment(a - offset, b - offset, width * 0.5) {
                    let delta = b - a;
                    sprite.custom_size = Some(Vec2::new(delta.length(), width));
                    *transform = xy((a.x + b.x) * 0.5, (a.y + b.y) * 0.5, z);
                    transform.rotation = Quat::from_rotation_z(-delta.y.atan2(delta.x));
                    *visibility = Visibility::Inherited;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
        }
    }
}

pub(super) fn animate(
    commands: &mut Commands,
    ui: &mut OriginalUi,
    menu: &Frontend,
    game: &Match,
    time: &Time,
) {
    if game.screen != Screen::Menu || !matches!(ui.page.as_str(), "missions" | "custom") {
        ui.campaign_motion.clock = time.elapsed_secs_f64();
        return;
    }
    let selected = ui.campaign_art["nodes"]
        .get(menu.mission)
        .and_then(|n| n["x"].as_f64())
        .unwrap_or(140.) as f32;
    let max = (ui.campaign_art["size_width"].as_f64().unwrap_or(2215.) as f32 - 800.).max(0.);
    let base = (selected - 275.).clamp(0., max);
    let target = (base + ui.campaign_scroll).clamp(0., max);
    ui.campaign_scroll = target - base;
    ui.campaign_motion.advance(target, time.elapsed_secs_f64());
    for hit in &mut ui.hits {
        if let Action::Mission(index) = hit.action
            && let Some(node) = ui.campaign_art["nodes"].get(index)
        {
            let x = 10.45 + node["x"].as_f64().unwrap_or(0.) as f32 - ui.campaign_motion.scroll;
            let y = 102. + node["y"].as_f64().unwrap_or(0.) as f32;
            hit.rect = mission_hit(x, y);
        }
    }
    let motion = ui.campaign_motion.clone();
    let frame = (time.elapsed_secs_f64() * 30.) as u32 % PULSE_FRAMES + 1;
    let pulse = ui.images.get(&format!("mission_ring_{frame}")).cloned();
    commands.queue(move |world: &mut bevy::prelude::World| {
        if let Some(image) = pulse {
            let mut rings = world.query_filtered::<&mut Sprite, With<MissionPulse>>();
            for mut sprite in rings.iter_mut(world) {
                sprite.image = image.clone();
            }
        }
        let mut visuals = world.query::<(
            &CampaignVisual,
            &mut Sprite,
            &mut Transform,
            &mut Visibility,
        )>();
        for (part, mut sprite, mut transform, mut visibility) in visuals.iter_mut(world) {
            part.apply(&motion, &mut sprite, &mut transform, &mut visibility);
        }
    });
}

fn mission_hit(x: f32, y: f32) -> [f32; 4] {
    if (24. ..494.).contains(&x) && (118. ..480.).contains(&y) {
        [x - 22., y - 22., 44., 44.]
    } else {
        [0.; 4]
    }
}
const TEXT_Z: f32 = 112.;

/// Vivid amber of the source mission title (Menu.as:664, 16763904 = #ffcc00).
const GOLD: Color = Color::srgb(1.0, 0.8, 0.0);
/// Challenge title colour (Menu.as:659, 16737792 = #ff6600).
const CHALLENGE: Color = Color::srgb(1.0, 0.4, 0.0);
/// Registration point (matrix translation) of a box_mission child.
fn origin(ui: &OriginalUi, name: &str, fallback: Vec2) -> Vec2 {
    ui.screens
        .get(&ui.page)
        .or_else(|| ui.screens.get("missions"))
        .and_then(|s| {
            s.nodes
                .iter()
                .find(|n| n.name == format!("box_mission.{name}"))
        })
        .and_then(|n| (n.matrix.len() == 6).then(|| Vec2::new(n.matrix[4], n.matrix[5])))
        .unwrap_or(fallback)
}
/// A converted source piece drawn at its registration point, `scale` times its
/// source size (pieces carry their own pivot in source units).
fn piece(ui: &OriginalUi, c: &mut Commands, id: &str, at: Vec2, scale: f32, z: f32) -> bool {
    let (Some(s), Some(im)) = (ui.screens.get(id), ui.images.get(id)) else {
        return false;
    };
    ui.image(
        c,
        im,
        [
            at.x - s.pivot[0] * scale,
            at.y - s.pivot[1] * scale,
            s.width * scale,
            s.height * scale,
        ],
        z,
    );
    true
}
/// Dynamic text with the source GlowFilter (black, blur 4, strength 3) on
/// txt_map: eight offset copies stand in for the blur. Not a backing box.
fn glow_label(
    ui: &OriginalUi,
    c: &mut Commands,
    text: &str,
    rect: [f32; 4],
    text_size: f32,
    align: Align,
) {
    for (dx, dy) in [
        (-1., -1.),
        (0., -1.),
        (1., -1.),
        (-1., 0.),
        (1., 0.),
        (-1., 1.),
        (0., 1.),
        (1., 1.),
    ] {
        theme::label(
            c,
            &ui.font_black,
            text,
            [rect[0] + dx, rect[1] + dy, rect[2], rect[3]],
            text_size,
            Color::BLACK.with_alpha(0.7),
            align,
            TEXT_Z - 0.05,
        );
    }
    theme::label(
        c,
        &ui.font_black,
        text,
        rect,
        text_size,
        palette::TEXT,
        align,
        TEXT_Z,
    );
}
/// box_mission.mc_mode and txt_map over the map preview. The source draws the
/// x2 mode icon with a drop shadow and the right-aligned map name with a black
/// glow straight onto the map art; neither has a backing box.
fn map_caption(ui: &OriginalUi, c: &mut Commands, m: &Frontend) {
    let name = m
        .maps
        .iter()
        .find(|map| map.id == m.map_id())
        .map_or_else(|| m.map_id().to_string(), |map| map.name.clone());
    // txt_map: font 23 (BlackMajuscles) 12px, right aligned, 2px Flash gutter.
    let field = ui.rect("box_mission.txt_map", [625.15, 202.5, 149.8, 18.75]);
    glow_label(
        ui,
        c,
        &name.to_uppercase(),
        [field[0] + 2., field[1], field[2] - 4., field[3]],
        13.,
        Align::Right,
    );
    let mode = m.mode_id();
    let at = origin(ui, "mc_mode", Vec2::new(538.2, 216.8));
    if !piece(ui, c, &format!("mission_mode_{mode}"), at, 1., TEXT_Z) {
        badge(ui, c, mode, [at.x - 14.4, at.y - 14.1, 28.8, 28.7], TEXT_Z);
    }
}
/// box_mission.mc_beatshield (symbol2152 x0.6): best campaign clear, or the
/// daily "!"/check marks (Menu.as:679, 777). Frame 1 is empty.
fn beat_shield(ui: &OriginalUi, c: &mut Commands, p: &profile::Profile, m: &Frontend) {
    let frame = match &m.daily {
        Some(daily) => {
            if p.daily_completed(&daily.date) {
                6
            } else {
                5
            }
        }
        None => {
            p.campaign
                .get(m.mission)
                .map_or(0, |r| r.best_difficulty as usize)
                + 1
        }
    };
    if frame > 1 {
        let at = origin(ui, "mc_beatshield", Vec2::new(740.75, 309.05));
        piece(
            ui,
            c,
            &format!("mission_shield_{frame}"),
            at,
            0.6028,
            TEXT_Z,
        );
    }
}

/// box_mission.item label chosen by Menu.as:691-760 for the shown difficulty.
#[derive(Clone, Debug, PartialEq)]
enum RewardArt {
    /// "none": FUN difficulty or an already claimed daily.
    None,
    /// "random": this difficulty was already beaten (low-rarity drop).
    Random,
    /// "random2": high-rarity weapon (and the open daily).
    Random2,
    /// "gold": numeric funds reward.
    Gold,
    /// "features": base expansion.
    Features,
    /// "class2": a class unlock, white class icon with black glow, "New Class".
    NewClass(&'static str),
    /// "class3": `$cls` unique hero, orange (#ff9900) glow, gold "Unique Hero".
    UniqueHero(&'static str),
    /// "blueprint": GunMC on the inverted blueprint card, "BLUEPRINT <i>".
    Blueprint(String),
    /// No source frame applies; keep the port's reward text.
    Text(String),
}
const CLASS_NAMES: [(&str, &str); 8] = [
    ("eng", "Engineer"),
    ("jug", "Juggernaut"),
    ("med", "Medic"),
    ("gun", "Gunslinger"),
    ("eli", "Elite"),
    ("mer", "Mercenary"),
    ("sni", "Sniper"),
    ("nin", "Ninja"),
];
impl RewardArt {
    /// Source `rewards[curDiff - 1]` is the last tier in the port preview,
    /// which joins every tier still to be awarded (PostGame.as:325-339).
    fn from_preview(preview: &str) -> Self {
        let preview = preview.trim();
        if preview == "Random weapon (standard loot pool)" {
            return Self::Random;
        }
        let tier = preview.rsplit(" + ").next().unwrap_or("").trim();
        if tier == "High-rarity weapon" {
            Self::Random2
        } else if tier == "Features unlocked" {
            Self::Features
        } else if tier
            .strip_prefix('$')
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        {
            Self::Gold
        } else if let Some(name) = tier.strip_suffix(" class blueprint") {
            CLASS_NAMES
                .iter()
                .find(|(_, class)| *class == name)
                .map_or_else(|| Self::Text(preview.into()), |(id, _)| Self::NewClass(id))
        } else if let Some(name) = tier.strip_suffix(" recruit unlocked") {
            // preview_mission_reward names the `$cls` hero; classicon shows cls.
            CLASS_NAMES
                .iter()
                .find(|(id, _)| {
                    profile::source_hero_template("eng", &format!("${id}"), "", 1, 0)
                        .is_ok_and(|t| t.hero.name == name)
                })
                .map_or_else(
                    || Self::Text(preview.into()),
                    |(id, _)| Self::UniqueHero(id),
                )
        } else if let Some(weapon) = tier.strip_suffix(" blueprint") {
            Self::Blueprint(weapon.into())
        } else {
            Self::Text(preview.into())
        }
    }
    fn piece_id(&self) -> Option<String> {
        Some(match self {
            Self::None => "mission_item_none".into(),
            Self::Random => "mission_item_random".into(),
            Self::Random2 => "mission_item_random2".into(),
            Self::Gold => "mission_item_gold".into(),
            Self::Features => "mission_item_features".into(),
            Self::NewClass(id) => format!("mission_item_class2_{id}"),
            Self::UniqueHero(id) => format!("mission_item_class3_{id}"),
            Self::Blueprint(weapon) => format!(
                "mission_item_blueprint_{}",
                weapon
                    .chars()
                    .filter(char::is_ascii_alphanumeric)
                    .flat_map(char::to_lowercase)
                    .collect::<String>()
            ),
            Self::Text(_) => return None,
        })
    }
}
/// A source badge (class, mode, ...) scaled to fit and centred in `r`.
fn badge(ui: &OriginalUi, c: &mut Commands, id: &str, r: [f32; 4], z: f32) {
    let Some(image) = ui.badges.get(id) else {
        return;
    };
    let size = ui
        .badge_geometry
        .get(id)
        .map(|g| g.0)
        .unwrap_or([r[2], r[3]]);
    let k = (r[2] / size[0].max(1.)).min(r[3] / size[1].max(1.));
    let (w, h) = (size[0] * k, size[1] * k);
    ui.image(
        c,
        image,
        [r[0] + (r[2] - w) * 0.5, r[1] + (r[3] - h) * 0.5, w, h],
        z,
    );
}
/// Menu.as:689 txt_diff.textColor for NORMAL / HARD / INSANE (FUN #66ff99 is
/// not offered by the port): white, #ffcc00, #cc3300.
fn difficulty_tint(index: usize) -> Color {
    [Color::WHITE, GOLD, Color::srgb(0.8, 0.2, 0.0)][index.min(2)]
}
/// Selected mission dot pulse: symbol 2160, 52 frames at 30 fps.
#[derive(Component)]
pub(super) struct MissionPulse;
const PULSE_FRAMES: u32 = 52;
fn art(
    ui: &OriginalUi,
    c: &mut Commands,
    id: &str,
    x: f32,
    y: f32,
    scale: f32,
    z: f32,
    alpha: f32,
) -> Option<Entity> {
    if let (Some(s), Some(im)) = (ui.screens.get(id), ui.images.get(id)) {
        let rect = [
            x - s.pivot[0] * scale,
            y - s.pivot[1] * scale,
            s.width * scale,
            s.height * scale,
        ];
        let visual = CampaignVisual::Image {
            rect,
            source_size: [s.width, s.height],
            z,
            bob: id.starts_with("mission_shield_") && scale > 0.5,
        };
        let mut sprite = Sprite {
            image: im.clone(),
            custom_size: Some(Vec2::new(rect[2], rect[3])),
            color: Color::WHITE.with_alpha(alpha),
            ..default()
        };
        let mut transform = Transform::default();
        let mut visibility = Visibility::Inherited;
        visual.apply(
            &ui.campaign_motion,
            &mut sprite,
            &mut transform,
            &mut visibility,
        );
        return Some(
            c.spawn((sprite, transform, visibility, visual, OriginalUiArt))
                .id(),
        );
    }
    None
}
fn route(ui: &mut OriginalUi, c: &mut Commands, p: &profile::Profile, m: &Frontend) {
    let data = ui.campaign_art.clone();
    let Some(nodes) = data["nodes"].as_array() else {
        return;
    };
    let ox = 10.45;
    let oy = 102.;
    if let (Some(s), Some(im)) = (
        ui.screens.get("campaign_background"),
        ui.images.get("campaign_background"),
    ) {
        let visual = CampaignVisual::Image {
            rect: [ox - s.pivot[0], oy - s.pivot[1], s.width, s.height],
            source_size: [s.width, s.height],
            z: 101.,
            bob: false,
        };
        let mut sprite = Sprite {
            image: im.clone(),
            ..default()
        };
        let mut transform = Transform::default();
        let mut visibility = Visibility::Inherited;
        visual.apply(
            &ui.campaign_motion,
            &mut sprite,
            &mut transform,
            &mut visibility,
        );
        c.spawn((sprite, transform, visibility, visual, OriginalUiArt));
    }
    let path = data["missions"].as_array().unwrap();
    // The external SplineMethod implementation is absent from the export.
    // Catmull-Rom approximates its path at the source resolution of ten steps.
    let unlocked_stages = (0..nodes.len())
        .filter(|i| p.mission_unlocked(*i))
        .max()
        .map_or(1, |i| i + 1);
    let ordinary_open = nodes
        .iter()
        .filter(|n| {
            !n["challenge"].as_bool().unwrap_or(false)
                && n["index"].as_u64().unwrap_or(0) < unlocked_stages as u64
        })
        .count();
    for i in 0..path.len().saturating_sub(1) {
        let point = |j: usize| {
            Vec2::new(
                path[j]["x"].as_f64().unwrap_or(0.) as f32 + ox,
                path[j]["y"].as_f64().unwrap_or(0.) as f32 + oy,
            )
        };
        let a = point(i.saturating_sub(1));
        let b = point(i);
        let d = point(i + 1);
        let e = point((i + 2).min(path.len() - 1));
        let mut last = b;
        for step in 1..=10 {
            let t = step as f32 / 10.;
            let next = 0.5
                * ((2. * b)
                    + (-a + d) * t
                    + (2. * a - 5. * b + 4. * d - e) * t * t
                    + (-a + 3. * b - 3. * d + e) * t * t * t);
            line(
                ui,
                c,
                last,
                next,
                Color::WHITE.with_alpha(if i + 1 < ordinary_open {
                    0.6
                } else {
                    (0.4 - (i as f32 - ordinary_open as f32) * 0.05).clamp(0., 0.6)
                }),
                if i + 1 < ordinary_open { 8. } else { 6. },
                102.,
            );
            last = next;
        }
    }
    for n in nodes {
        let index = n["index"].as_u64().unwrap_or(0) as usize;
        // Menu.as fades the second future lock to half opacity, then hides later nodes.
        // Do not reveal distant locks at full opacity along the whole route.
        let alpha = if index < unlocked_stages {
            1.
        } else {
            (1. - (index - unlocked_stages) as f32 * 0.5).max(0.)
        };
        if alpha == 0. {
            continue;
        }
        let x = ox + n["x"].as_f64().unwrap_or(0.) as f32;
        let y = oy + n["y"].as_f64().unwrap_or(0.) as f32;
        let unlocked = p.mission_unlocked(index);
        let current = index == m.mission && m.campaign && m.daily.is_none();
        let challenge = n["challenge"].as_bool().unwrap_or(false);
        let state = if current {
            2
        } else if unlocked {
            1
        } else {
            3
        };
        if challenge
            && unlocked
            && let Some(prev) = n["prerequisite"]
                .as_u64()
                .and_then(|j| nodes.get(j as usize))
        {
            line(
                ui,
                c,
                Vec2::new(x, y),
                Vec2::new(
                    ox + prev["x"].as_f64().unwrap_or(0.) as f32,
                    oy + prev["y"].as_f64().unwrap_or(0.) as f32,
                ),
                color(1., 0.6, 0.).with_alpha(0.4),
                6.,
                102.,
            );
        }
        art(
            ui,
            c,
            &format!(
                "{}_dot_{state}",
                if challenge { "challenge" } else { "mission" }
            ),
            x,
            y,
            1.,
            103.,
            alpha,
        );
        if state == 2
            && !challenge
            && let Some(ring) = art(ui, c, "mission_ring_1", x, y, 1., 102.9, alpha)
        {
            c.entity(ring).insert(MissionPulse);
        }
        let complete = p.campaign.get(index).map_or(0, |r| r.best_difficulty);
        if complete > 0 {
            art(
                ui,
                c,
                &format!("mission_shield_{}", complete + 1),
                x,
                y - 7.,
                if current { 0.6 } else { 0.3 },
                104.,
                if current { 1. } else { 0.7 },
            );
        }
        if unlocked {
            ui.hits.push(Hit {
                rect: mission_hit(x - ui.campaign_motion.scroll, y),
                action: Action::Mission(index),
            });
        }
    }
    if let (Some(last), Some(s), Some(image)) = (
        nodes.get(unlocked_stages.saturating_sub(1)),
        ui.screens.get("campaign_fog"),
        ui.images.get("campaign_fog"),
    ) {
        // Menu.Init: fog.x = last unlocked dot.x + 40; depth427 in cont.
        let start = last["x"].as_f64().unwrap_or(0.) as f32 + 40.;
        let width = data["size_width"].as_f64().unwrap_or(2215.) as f32 - start + 150.;
        let visual = CampaignVisual::Image {
            rect: [ox + start, oy - 27., width.max(1.), s.height],
            source_size: [s.width, s.height],
            z: 105.,
            bob: false,
        };
        let mut sprite = Sprite {
            image: image.clone(),
            ..default()
        };
        let mut transform = Transform::default();
        let mut visibility = Visibility::Inherited;
        visual.apply(
            &ui.campaign_motion,
            &mut sprite,
            &mut transform,
            &mut visibility,
        );
        c.spawn((sprite, transform, visibility, visual, OriginalUiArt));
    }
}
fn line(ui: &OriginalUi, c: &mut Commands, a: Vec2, b: Vec2, tint: Color, width: f32, z: f32) {
    let visual = CampaignVisual::Line { a, b, width, z };
    let mut sprite = Sprite::from_color(tint, Vec2::ONE);
    let mut transform = Transform::default();
    let mut visibility = Visibility::Inherited;
    visual.apply(
        &ui.campaign_motion,
        &mut sprite,
        &mut transform,
        &mut visibility,
    );
    c.spawn((sprite, transform, visibility, visual, OriginalUiArt));
}

/// Clip crossing segments instead of dropping them as the campaign scrolls.
/// Inset by half the stroke so the route cannot bleed into the detail panel.
fn clip_route_segment(a: Vec2, b: Vec2, inset: f32) -> Option<(Vec2, Vec2)> {
    let delta = b - a;
    let mut enter: f32 = 0.;
    let mut leave: f32 = 1.;
    for (start, direction, low, high) in [
        (a.x, delta.x, inset, 515. - inset),
        (a.y, delta.y, 100. + inset, 503. - inset),
    ] {
        if direction.abs() < f32::EPSILON {
            if start < low || start > high {
                return None;
            }
            continue;
        }
        let t1 = (low - start) / direction;
        let t2 = (high - start) / direction;
        enter = enter.max(t1.min(t2));
        leave = leave.min(t1.max(t2));
        if enter >= leave {
            return None;
        }
    }
    Some((a + delta * enter, a + delta * leave))
}
/// Dynamic fields sit on the original Menu/box_mission plate. Source
/// SimpleButton art remains visible; only its hit regions are registered here.
pub(super) fn draw(ui: &mut OriginalUi, c: &mut Commands, p: &profile::Profile, m: &Frontend) {
    route(ui, c, p, m);
    let screen = if ui.page == "custom" && m.custom.use_squad_code {
        "custom_code"
    } else {
        &ui.page
    }
    .to_string();
    let field = |c: &mut Commands, name: &str, value: String, tint: Option<Color>| {
        if let Some(entity) = ui.source_field(
            c,
            &screen,
            &format!("box_mission.{name}"),
            value,
            [0., 0.],
            TEXT_Z,
        ) && let Some(tint) = tint
        {
            c.entity(entity).insert(TextColor(tint));
        }
    };
    if let Some(im) = ui.map_previews.get(m.map_id()) {
        ui.image(c, im, [517.5, 199., 264.95, 135.95], 109.);
    }
    map_caption(ui, c, m);
    field(c, "txt_mode", m.mode_name().into(), None);
    if ui.page == "custom" {
        field(c, "txt_mission", "CUSTOM GAME".into(), None);
        field(c, "txt_modedesc", m.description().into(), None);
        field(
            c,
            "txt_scorename",
            match m.mode_id() {
                "ctf" => "FLAGS",
                "dom" => "POINTS",
                _ => "KILLS",
            }
            .into(),
            None,
        );
        field(c, "txt_score", m.custom_score().to_string(), None);
        let modifier = custom_runtime::active_modifier(m, p);
        field(c, "txt_mod", modifier.name.into(), None);
        field(c, "txt_moddesc", modifier.description.into(), None);
        field(
            c,
            "txt_modexp",
            if modifier.exp_multiplier == 1. {
                String::new()
            } else {
                format!("-{:.0}% EXP", (1. - modifier.exp_multiplier) * 100.)
            },
            None,
        );
        if m.custom.use_squad_code {
            let invalid = !m.custom.squad_code.is_empty() && m.custom_opponents().is_none();
            field(
                c,
                "txt_codedesc",
                if invalid {
                    "ERROR: This squad code is invalid.\nMake sure it was copied correctly and not modified.".into()
                } else {
                    "Copy and paste a friend's squad code below to play against their team. Find your code on the Select Squad screen.".into()
                },
                Some(if invalid {
                    color(1., 0.2, 0.2)
                } else {
                    color(0.6, 0.6, 0.6)
                }),
            );
            let shown = if m.custom.squad_code.is_empty() {
                "Click to paste / Ctrl+V".into()
            } else {
                m.custom.squad_code.chars().take(39).collect()
            };
            field(c, "txt_squadcode", shown, None);
        } else {
            field(c, "txt_enemy", m.custom.enemies.to_string(), None);
            field(c, "txt_diff", m.custom_difficulty_name().into(), None);
            field(
                c,
                "txt_level",
                format!(
                    "{} - {}",
                    m.custom_level().saturating_sub(1).max(1),
                    (m.custom_level() + 1).min(31)
                ),
                None,
            );
        }
        for (prev, next, control) in [
            ("bt_modeprev", "bt_modenext", "mode"),
            ("bt_scoreprev", "bt_scorenext", "score"),
            ("bt_modprev", "bt_modnext", "mod"),
            ("bt_prev", "bt_next", "map"),
        ] {
            for (name, direction) in [(prev, -1), (next, 1)] {
                ui.source_hit(
                    &format!("box_mission.{name}"),
                    [0.; 4],
                    Action::CustomAdjust(control, direction),
                );
            }
        }
        if m.custom.use_squad_code {
            let rect = ui
                .screens
                .get("custom_code")
                .and_then(|s| s.nodes.iter().find(|n| n.name == "box_mission.bt_bots"))
                .map(|n| [n.x, n.y, n.width, n.height])
                .unwrap_or([518.35, 378.3, 131.85, 22.]);
            ui.hits.push(Hit {
                rect,
                action: Action::SquadCodeMode(false),
            });
            ui.hits.push(Hit {
                rect: [524.1, 457.3, 249.85, 20.],
                action: Action::PasteSquadCode,
            });
        } else {
            ui.source_hit(
                "box_mission.bt_squad",
                [650.35, 378.3, 131.85, 22.],
                Action::SquadCodeMode(true),
            );
            for (prev, next, control) in [
                ("bt_enemyprev", "bt_enemynext", "enemy"),
                ("bt_diffprev", "bt_diffnext", "diff"),
            ] {
                for (name, direction) in [(prev, -1), (next, 1)] {
                    ui.source_hit(
                        &format!("box_mission.{name}"),
                        [0.; 4],
                        Action::CustomAdjust(control, direction),
                    );
                }
            }
        }
    } else {
        let mission = m.selected_mission();
        field(
            c,
            "txt_mission",
            mission.map_or_else(|| "Daily Mission".into(), |v| v.name.clone()),
            Some(if mission.is_some_and(|v| v.kind == "challenge") {
                CHALLENGE
            } else {
                GOLD
            }),
        );
        let teams = mission
            .map(|v| {
                if GameMode::from_id(&v.mode).is_some_and(GameMode::is_team) {
                    format!("{} v {}", v.team1, v.team2)
                } else {
                    "Free for all".into()
                }
            })
            .or_else(|| {
                m.daily.as_ref().map(|v| {
                    if v.team1 == 1 {
                        "1 Hero".into()
                    } else {
                        format!("{} v {}", v.team1, v.team2)
                    }
                })
            })
            .unwrap_or_default();
        field(c, "txt_teams", teams, None);
        field(
            c,
            "txt_special",
            mission.map(|v| v.description.clone()).unwrap_or_default(),
            None,
        );
        let level = profile::mission_level(m.mission, (m.difficulty + 1) as u8);
        field(
            c,
            "txt_level",
            if m.daily.is_some() {
                p.highest_level().to_string()
            } else if level == 0 {
                "(Levels disabled)".into()
            } else {
                (i64::from(level)
                    + mission
                        .and_then(|v| v.extra["raiseLvl"].as_i64())
                        .unwrap_or(0))
                .to_string()
            },
            None,
        );
        let art = match &m.daily {
            Some(daily) if p.daily_completed(&daily.date) => RewardArt::None,
            Some(_) => RewardArt::Random2,
            None => RewardArt::from_preview(&profile::preview_mission_reward(
                p,
                m.mission,
                (m.difficulty + 1) as u8,
            )),
        };
        let at = origin(ui, "item", Vec2::new(650.5, 391.55));
        if let Some(id) = art.piece_id() {
            piece(ui, c, &id, at, 1., TEXT_Z);
        }
        if let Some(daily) = &m.daily {
            let completed = p.daily_completed(&daily.date);
            field(
                c,
                "txt_difftext",
                if completed {
                    "Already completed."
                } else {
                    "+10x Better reward chance!"
                }
                .into(),
                Some(if completed {
                    color(0.8, 0.8, 0.8)
                } else {
                    GOLD
                }),
            );
        } else {
            field(c, "txt_difftext", "DIFFICULTY".into(), Some(Color::WHITE));
            field(
                c,
                "txt_diff",
                DIFFICULTIES[m.difficulty].into(),
                Some(difficulty_tint(m.difficulty)),
            );
            for (name, direction) in [("bt_prev", -1), ("bt_next", 1)] {
                ui.source_hit(
                    &format!("box_mission.{name}"),
                    [0.; 4],
                    Action::CustomAdjust("diff", direction),
                );
            }
            piece(
                ui,
                c,
                &format!("mission_shield_{}", m.difficulty.min(2) + 2),
                origin(ui, "mc_diffshield", Vec2::new(731.05, 461.3)),
                0.3106,
                TEXT_Z,
            );
        }
        beat_shield(ui, c, p, m);
    }
    if p.completed_missions() >= 3 {
        for (name, fallback, action) in [
            (
                "bt_custom",
                [12.6, 103.9, 134.75, 26.],
                Action::Page(if ui.page == "custom" {
                    "missions"
                } else {
                    "custom"
                }),
            ),
            ("bt_daily", [154.55, 103.9, 134.75, 26.], Action::Daily),
        ] {
            let rect = ui.rect(name, fallback);
            // Route sprites are live at z101; restore the original button above them.
            if let Some(image) = ui.images.get(&screen) {
                c.spawn((
                    Sprite {
                        image: image.clone(),
                        rect: Some(Rect::new(
                            rect[0] * 2.,
                            rect[1] * 2.,
                            (rect[0] + rect[2]) * 2.,
                            (rect[1] + rect[3]) * 2.,
                        )),
                        custom_size: Some(Vec2::new(rect[2], rect[3])),
                        ..default()
                    },
                    xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, 110.),
                    OriginalUiArt,
                ));
            }
            ui.hits.push(Hit { rect, action });
        }
    }
    hint_band(ui, c, p, m);
    if !matches!(p.menu_tutorial("missions", m.mission), Some(2 | 4)) {
        ui.source_hit("bt_play", [518.56, 482.76, 262.33, 31.42], Action::Deploy);
    }
    if m.campaign
        && let Some(needed) = p.mission_needed_for(m.mission)
    {
        locked_button(ui, c, m, needed);
    }
}

/// Grey cover for the baked SELECT SQUAD button, with the reason below it.
/// The click still reaches `Action::Deploy`, which explains the lock.
fn locked_button(ui: &mut OriginalUi, c: &mut Commands, m: &Frontend, needed: usize) {
    let rect = ui.rect("bt_play", [518.56, 482.76, 262.33, 31.42]);
    let [x, y, w, h] = rect;
    theme::rect_sprite(c, rect, palette::BUTTON, 109.1);
    theme::label(
        c,
        &ui.font_black,
        "LOCKED",
        rect,
        20.,
        palette::MUTED,
        Align::Center,
        TEXT_Z,
    );
    let reason = [x, y + h, w, 22.];
    theme::rect_sprite(c, reason, palette::SURFACE, 109.1);
    let name = m
        .missions
        .get(needed)
        .map_or_else(|| "the previous mission".into(), |v| v.name.clone());
    theme::label(
        c,
        &ui.font_medium,
        format!("Complete {name} first"),
        reason,
        theme::size::BODY,
        palette::TEXT,
        Align::Center,
        TEXT_Z,
    );
    // Inset, so the green hover art of the source button does not show.
    for hit in &mut ui.hits {
        if matches!(hit.action, Action::Deploy) {
            hit.rect = [x + 2., y + 2., w - 4., h - 4.];
        }
    }
}

/// Strip under the map. It covers the advert for another game that is baked
/// into the source plates, and gives the hint text a plain background.
const HINT_BAND: [f32; 4] = [0., 505., 517., 66.];

fn hint_band(ui: &OriginalUi, c: &mut Commands, p: &profile::Profile, m: &Frontend) {
    theme::rect_sprite(c, HINT_BAND, palette::SURFACE, 109.);
    let [x, y, w, _] = HINT_BAND;
    theme::rect_sprite(c, [x, y, w, 1.], palette::BORDER, 109.01);
    // The first missions show their own hint here.
    if ui.page == "missions" && flow_ui::tutorial(ui, p, m).is_some() {
        return;
    }
    let text = if ui.page == "custom" {
        "Set up the match on the right, then select your squad."
    } else {
        "Pick a mission on the map, then select your squad."
    };
    theme::label(
        c,
        &ui.font_medium,
        text,
        [x, y + 4., w, 22.],
        theme::size::BODY,
        palette::MUTED,
        Align::Center,
        TEXT_Z,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu_texts(page: &str, mission: usize) -> (Vec<String>, Vec<[f32; 4]>) {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        app.world_mut().resource_mut::<OriginalUi>().page = page.into();
        let mut menu = app.world_mut().resource_mut::<Frontend>();
        menu.campaign = page == "missions";
        menu.mission = mission;
        app.world_mut()
            .run_system_once(super::super::render)
            .unwrap();
        let mut text = app.world_mut().query::<&Text2d>();
        let texts = text.iter(app.world()).map(|t| t.0.clone()).collect();
        let deploy = app.world().resource::<OriginalUi>().hits.iter();
        let deploy = deploy.filter(|h| matches!(h.action, Action::Deploy));
        (texts, deploy.map(|h| h.rect).collect())
    }

    #[test]
    fn locked_mission_names_what_to_complete_and_stays_clickable() {
        let (texts, deploy) = menu_texts("missions", 1);
        assert!(texts.iter().any(|t| t == "LOCKED"));
        assert!(texts.iter().any(|t| t == "Complete Mission 1 first"));
        assert_eq!(deploy.len(), 1);
        let (texts, _) = menu_texts("missions", 0);
        assert!(!texts.iter().any(|t| t == "LOCKED"));
        // A custom game is never locked by campaign progress.
        let (texts, _) = menu_texts("custom", 5);
        assert!(!texts.iter().any(|t| t == "LOCKED"));
    }

    #[test]
    fn hint_band_covers_the_baked_advert() {
        let (texts, _) = menu_texts("custom", 0);
        assert!(texts.iter().any(|t| t.starts_with("Set up the match")));
        // Advert pixels in the plates: x 9..250, y 511..563.
        let [x, y, w, h] = HINT_BAND;
        assert!(x <= 9. && y <= 511. && x + w >= 250. && y + h >= 563.);
    }

    #[test]
    fn mission_panel_keeps_source_buttons_and_dynamic_field_typography() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        app.world_mut().resource_mut::<OriginalUi>().page = "missions".into();
        app.world_mut().resource_mut::<Frontend>().campaign = true;
        app.world_mut()
            .run_system_once(super::super::render)
            .unwrap();
        let mut native = app.world_mut().query::<&NativeButtonVisual>();
        assert_eq!(native.iter(app.world()).count(), 0);
        let mut text = app.world_mut().query::<(&Text2d, &TextFont)>();
        assert!(
            text.iter(app.world())
                .any(|(text, font)| text.0 == "Mission 1" && font.font_size == FontSize::Px(14.))
        );
        let ui = app.world().resource::<OriginalUi>();
        assert!(
            ui.hits
                .iter()
                .any(|h| matches!(h.action, Action::Deploy) && (h.rect[0] - 518.56).abs() < 0.01)
        );
    }

    #[test]
    fn campaign_easing_matches_source_ticks_at_different_render_rates() {
        let mut batched = Motion::default();
        batched.advance(350., 0.1);
        let mut stepped = Motion::default();
        for tick in 1..=3 {
            stepped.advance(350., tick as f64 / 30.);
        }
        assert!((batched.scroll - 350. * (1. - 0.7_f32.powi(3))).abs() < 0.001);
        assert!((batched.scroll - stepped.scroll).abs() < 0.001);
        batched.advance(0., 0.2);
        assert!(batched.scroll > 0. && batched.scroll < stepped.scroll);
    }

    #[test]
    fn campaign_drag_stops_on_release_and_does_not_start_in_mission_details() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        app.world_mut().resource_mut::<OriginalUi>().page = "missions".into();
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.pointer_inside = true;
            game.pointer = Vec2::new(400., 400.);
        }
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        let drag = |app: &mut App, mouse: &ButtonInput<MouseButton>| {
            app.world_mut()
                .resource_scope(|world, mut ui: Mut<OriginalUi>| {
                    drag_input(&mut ui, world.resource::<Match>(), mouse);
                });
        };
        drag(&mut app, &mouse);
        mouse.clear();
        app.world_mut().resource_mut::<Match>().pointer.x = 250.;
        drag(&mut app, &mouse);
        assert_eq!(app.world().resource::<OriginalUi>().campaign_scroll, 150.);
        mouse.release(MouseButton::Left);
        drag(&mut app, &mouse);
        assert!(
            app.world()
                .resource::<OriginalUi>()
                .campaign_motion
                .drag
                .is_none()
        );
        app.world_mut().resource_mut::<Match>().pointer = Vec2::new(650., 300.);
        mouse.press(MouseButton::Left);
        drag(&mut app, &mouse);
        assert!(
            app.world()
                .resource::<OriginalUi>()
                .campaign_motion
                .drag
                .is_none()
        );
        assert_eq!(app.world().resource::<OriginalUi>().campaign_scroll, 150.);
    }

    #[test]
    fn campaign_scroll_animates_existing_geometry_and_updates_mission_targets() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        app.world_mut().resource_mut::<OriginalUi>().page = "missions".into();
        let render = app.world_mut().register_system(super::super::render);
        app.world_mut().run_system(render).unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<(Entity, &Transform), With<CampaignVisual>>();
        let before: HashMap<_, _> = query.iter(app.world()).map(|(e, t)| (e, *t)).collect();
        assert!(!before.is_empty());
        let hit_before = app
            .world()
            .resource::<OriginalUi>()
            .hits
            .iter()
            .find(|h| matches!(h.action, Action::Mission(0)))
            .unwrap()
            .rect;
        app.world_mut().resource_mut::<OriginalUi>().campaign_scroll = 350.;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(34));
        app.world_mut().run_system(render).unwrap();
        let after: HashMap<_, _> = query.iter(app.world()).map(|(e, t)| (e, *t)).collect();
        assert_eq!(before.len(), after.len());
        assert!(before.keys().all(|e| after.contains_key(e)));
        assert!(before.iter().any(|(e, t)| after[e] != *t));
        let ui = app.world().resource::<OriginalUi>();
        assert!(ui.campaign_motion.scroll > 0. && ui.campaign_motion.scroll < 350.);
        let hit_after = ui
            .hits
            .iter()
            .find(|h| matches!(h.action, Action::Mission(0)))
            .unwrap()
            .rect;
        assert_ne!(hit_before, hit_after);
    }

    #[test]
    fn reward_preview_selects_the_source_item_frame_for_the_shown_tier() {
        use RewardArt as R;
        assert_eq!(
            R::from_preview("Random weapon (standard loot pool)"),
            R::Random
        );
        assert_eq!(R::from_preview("Medic class blueprint"), R::NewClass("med"));
        assert_eq!(R::from_preview("$350"), R::Gold);
        assert_eq!(R::from_preview("Features unlocked"), R::Features);
        // Only the top tier (rewards[curDiff - 1]) is drawn, like Menu.as:701.
        assert_eq!(
            R::from_preview("Crossbow blueprint + High-rarity weapon"),
            R::Random2
        );
        assert_eq!(
            R::from_preview("High-rarity weapon + Crossbow blueprint"),
            R::Blueprint("Crossbow".into())
        );
        assert_eq!(
            R::Blueprint("Desert Eagle".into()).piece_id().unwrap(),
            "mission_item_blueprint_deserteagle"
        );
        assert!(matches!(R::from_preview("Unknown mission"), R::Text(_)));
    }

    #[test]
    fn doctors_of_doom_rewards_new_class_then_unique_hero_on_insane() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let profile = profile::Profile::default();
        let menu = Frontend::load(&root, &profile, &crate::Options::default());
        let mission = menu
            .missions
            .iter()
            .position(|m| m.name == "Doctors of Doom")
            .unwrap();
        // Stats_Missions.as:293 rewards ["med","random2","$med"].
        let at = |difficulty| {
            RewardArt::from_preview(&profile::preview_mission_reward(
                &profile, mission, difficulty,
            ))
        };
        assert_eq!(at(1), RewardArt::NewClass("med"));
        assert_eq!(at(2), RewardArt::Random2);
        assert_eq!(at(3), RewardArt::UniqueHero("med"));
    }

    #[test]
    fn every_campaign_reward_resolves_to_converted_source_item_art() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let ui: serde_json::Value = crate::read_json(root.join("derived/scripts/ui.json"));
        let ids: std::collections::HashSet<_> = ui["screens"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|s| s["id"].as_str())
            .collect();
        let profile = profile::Profile::default();
        let mut seen = std::collections::HashSet::new();
        for mission in 0..60 {
            for difficulty in 1..=3 {
                let preview = profile::preview_mission_reward(&profile, mission, difficulty);
                let art = RewardArt::from_preview(&preview);
                let id = art
                    .piece_id()
                    .unwrap_or_else(|| panic!("no source frame for {preview:?}"));
                assert!(
                    ids.contains(id.as_str()),
                    "{id} missing for mission {mission} tier {difficulty}"
                );
                seen.insert(std::mem::discriminant(&art));
            }
        }
        for id in ["mission_item_none", "mission_item_random"] {
            assert!(ids.contains(id));
        }
        for mode in [
            "dm", "tdm", "elim", "telim", "ctf", "dom", "one", "zom", "gg", "tgg",
        ] {
            assert!(ids.contains(format!("mission_mode_{mode}").as_str()));
        }
        // Funds, classes, unique heroes, blueprints, random2, features.
        assert!(seen.len() >= 6, "{}", seen.len());
    }

    #[test]
    fn campaign_scroll_keeps_the_visible_part_of_crossing_route_segments() {
        let (a, b) = clip_route_segment(Vec2::new(490., 200.), Vec2::new(550., 230.), 3.)
            .expect("a segment crossing the panel edge stays visible");
        assert_eq!(a, Vec2::new(490., 200.));
        assert!((b.x - 512.).abs() < 0.001);
        assert!((b.y - 211.).abs() < 0.001);
        assert!(clip_route_segment(Vec2::new(520., 200.), Vec2::new(550., 230.), 3.).is_none());
        assert!(
            clip_route_segment(Vec2::new(-20., 200.), Vec2::new(530., 200.), 3.)
                .is_some_and(|(a, b)| (a.x - 3.).abs() < 0.001 && (b.x - 512.).abs() < 0.001)
        );
    }
}
