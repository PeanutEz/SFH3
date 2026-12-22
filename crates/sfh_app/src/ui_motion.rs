//! Menu transitions and small UI motion (fades, slides, easing).
//!
//! `render` rebuilds every `OriginalUiArt` entity whenever its signature
//! changes (page switch, hover, data), so motion here is driven by timestamps
//! in [`UiMotion`] instead of per-entity state: a rebuild mid-transition keeps
//! playing from the same point. Every frame [`apply`] (PostUpdate) writes a
//! temporary offset/scale/alpha on top of what the menu code produced and
//! remembers the originals; [`restore`] (First) puts them back before any
//! menu system runs, so absolute and relative animators keep working.
//! Heroes sidebar and roster hitboxes follow their rendered positions;
//! pointer mapping exposes settled sidebar coordinates for card hover logic.
//!
//! Screen Shake Off doubles as reduced motion: transitions become instant.
#![allow(dead_code)]
use super::*;
use std::collections::HashMap as Map;

/// Page change: slate overlay fade-out over the content area.
pub const PAGE_FADE: f32 = 0.22;
/// Page change: new content slides up into place.
pub const PAGE_SLIDE: f32 = 0.18;
pub const SLIDE_PX: f32 = 8.;
/// Menu.as Heroes starts box_left at -235 and box_right at 1050.
pub const HERO_PANEL_EASE: f32 = 0.3;
pub const HERO_ROSTER_HIDDEN_Y: f32 = 572.;
pub const HERO_ROSTER_SHOWN_Y: f32 = 515.;
pub const DEPLOY_ROSTER_HIDDEN_Y: f32 = 605.;
/// Depth of the heroCont "Heroes" title, moved with the roster strip.
pub const ROSTER_TITLE_Z: f32 = 113.5;
pub const OVERLAY_PEAK: f32 = 0.82;
/// Modal backdrop dim-in and card scale/fade-in.
pub const MODAL_IN: f32 = 0.15;
pub const MODAL_SCALE_FROM: f32 = 0.96;
/// Tooltip hover delay, then fade-in.
pub const TOOLTIP_DELAY: f32 = 0.15;
pub const TOOLTIP_FADE: f32 = 0.12;
/// Active-tab underline glide.
pub const TAB_SLIDE: f32 = 0.18;
/// Teal hover outline time constants (in / out).
const OUTLINE_IN_TAU: f32 = 0.05;
const OUTLINE_OUT_TAU: f32 = 0.08;

/// Above page content (< 119), below modals (>= 119).
const OVERLAY_Z: f32 = 118.99;
/// Content band between the tab row and the status bar.
const CONTENT_TOP: f32 = 54.;
const CONTENT_BOTTOM: f32 = 571.;
const SLATE: Color = Color::srgb(0.17, 0.17, 0.17);
/// `ui_theme::tooltip` background fill and its z span (box..text).
const TOOLTIP_FILL: [f32; 4] = [0.03, 0.04, 0.05, 0.96];
const TOOLTIP_Z_MIN: f32 = 150.;
const TOOLTIP_Z_SPAN: f32 = 0.035;
/// Menu modal cards (`flow_ui` modal_frame / delete confirm) use 119.5..121.x;
/// page panels such as the workshop upgrade box sit at 126 and must not scale.
const MODAL_Z_MAX: f32 = 122.;
/// `flow_ui::chrome` active-tab underline: z CHROME_Z + 0.04, stage y 51..53.
const UNDERLINE_Z: f32 = 110.64;
const UNDERLINE_Y: f32 = 52.;

/// Cubic ease-out on 0..1.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(3)
}

/// Linear 0..1 progress of `elapsed` through `duration` (instant if <= 0).
pub fn progress(elapsed: f32, duration: f32) -> f32 {
    if duration <= 0. {
        1.
    } else {
        (elapsed / duration).clamp(0., 1.)
    }
}

pub fn page_overlay_alpha(elapsed: f32) -> f32 {
    OVERLAY_PEAK * (1. - ease_out(progress(elapsed, PAGE_FADE)))
}

/// Downward stage offset of new content (slides up to 0).
pub fn page_slide(elapsed: f32) -> f32 {
    SLIDE_PX * (1. - ease_out(progress(elapsed, PAGE_SLIDE)))
}

/// 0..1 modal reveal; card scale is `lerp(MODAL_SCALE_FROM, 1, amount)`.
pub fn modal_amount(elapsed: f32) -> f32 {
    ease_out(progress(elapsed, MODAL_IN))
}

pub fn modal_scale(amount: f32) -> f32 {
    MODAL_SCALE_FROM + (1. - MODAL_SCALE_FROM) * amount
}

/// Hidden for the hover delay, then eased in.
pub fn tooltip_alpha(elapsed: f32) -> f32 {
    ease_out(progress(elapsed - TOOLTIP_DELAY, TOOLTIP_FADE))
}

/// Exponential approach of `value` to `goal` with time constant `tau`.
pub fn approach(value: f32, goal: f32, dt: f32, tau: f32) -> f32 {
    if tau <= 0. {
        return goal;
    }
    value + (goal - value) * (1. - (-dt.max(0.) / tau).exp())
}

/// Exact 30 Hz source easing, extended continuously between fixed render frames.
pub fn source_ease(value: f32, goal: f32, dt: f32) -> f32 {
    goal + (value - goal) * (1. - HERO_PANEL_EASE).powf(dt.max(0.) * 30.)
}

pub fn hero_side_offset(elapsed: f32, left: bool) -> f32 {
    let start = if left { -235. } else { 250. };
    source_ease(start, 0., elapsed)
}

/// Sidebar actions have stable identities across signature-driven rebuilds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum HeroHitKey {
    Rename,
    Perk(usize, usize),
    Color(u8),
    Picker(u8),
    Dismiss,
}
fn hero_hit_key(action: &Action) -> Option<HeroHitKey> {
    match *action {
        Action::RenameHero => Some(HeroHitKey::Rename),
        Action::Perk(tier, choice) => Some(HeroHitKey::Perk(tier, choice)),
        Action::Color(color) => Some(HeroHitKey::Color(color)),
        Action::OpenPicker(slot) => Some(HeroHitKey::Picker(slot)),
        Action::Dismiss => Some(HeroHitKey::Dismiss),
        _ => None,
    }
}
#[derive(Clone, Copy)]
struct AppliedHit {
    base: [f32; 4],
    moved: [f32; 4],
}

/// Screen Shake Off is the closest existing reduced-motion preference.
pub fn enabled(profile: &profile::Profile) -> bool {
    profile.settings.screen_shake
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TabSlide {
    /// (centre x, width) in stage pixels.
    from: (f32, f32),
    to: (f32, f32),
    at: f64,
}

impl TabSlide {
    fn current(&self, now: f64) -> (f32, f32) {
        let k = ease_out(progress((now - self.at) as f32, TAB_SLIDE));
        (
            self.from.0 + (self.to.0 - self.from.0) * k,
            self.from.1 + (self.to.1 - self.from.1) * k,
        )
    }
    fn settled(&self, now: f64) -> bool {
        self.from == self.to || (now - self.at) as f32 >= TAB_SLIDE
    }
}

/// Originals of an entity changed by [`apply`] this frame.
#[derive(Clone, Copy)]
struct Applied {
    transform: Transform,
    sprite_color: Option<Color>,
    sprite_size: Option<Vec2>,
    text_color: Option<Color>,
}

#[derive(Resource, Default)]
pub struct UiMotion {
    page: String,
    page_at: Option<f64>,
    hero_at: Option<f64>,
    hero_roster_y: f32,
    hero_pointer_active: bool,
    /// Stage-space offsets currently shown by the left and right sidebars.
    hero_offsets: [Vec2; 2],
    hero_hits: Map<HeroHitKey, AppliedHit>,
    /// Deploy heroCont.y: 605 off-screen, 515 while a slot is being changed.
    deploy_roster_y: f32,
    /// Deploy info plates' eased y offset: 0 (y 415) or -20 (y 395).
    deploy_info: f32,
    modal: Option<&'static str>,
    modal_at: Option<f64>,
    tooltip_since: Option<f64>,
    tab: Option<TabSlide>,
    overlay: Option<Entity>,
    applied: Map<Entity, Applied>,
    /// NativeButtonVisual hover progress by resting position, so a rebuild
    /// keeps easing instead of snapping back to 0.
    hover: Map<(i32, i32), f32>,
}

impl UiMotion {
    /// Map a visible Heroes sidebar point back to the resting geometry used
    /// by hero_ui's shared card bounds. Vacated sidebar areas cannot hover.
    /// Other menu areas (tabs, central status, footer) retain stage positions.
    pub fn hero_pointer(&self, pointer: Vec2) -> Vec2 {
        if !self.hero_pointer_active {
            return pointer;
        }
        for (index, (left, right)) in [(0., 230.), (570., 800.)].into_iter().enumerate() {
            let local = pointer - self.hero_offsets[index];
            if (left..=right).contains(&local.x) && (110. ..=505.).contains(&local.y) {
                return local;
            }
        }
        if (pointer.x <= 230. || pointer.x >= 570.) && (102. ..=513.).contains(&pointer.y) {
            Vec2::splat(-10_000.)
        } else {
            pointer
        }
    }
}

#[derive(Component)]
pub struct MotionOverlay;

/// Teal fallback hover outline (`hover_feedback`): eases in and out instead of
/// popping, keeping the last rect while it fades.
#[derive(Default)]
pub struct OutlineFade {
    rect: Option<[f32; 4]>,
    level: f32,
}

impl OutlineFade {
    pub fn step(
        &mut self,
        target: Option<[f32; 4]>,
        alpha: f32,
        dt: f32,
        on: bool,
    ) -> (Option<[f32; 4]>, f32) {
        let goal = if target.is_some() { 1. } else { 0. };
        if target.is_some() {
            self.rect = target;
        }
        let tau = if goal > self.level {
            OUTLINE_IN_TAU
        } else {
            OUTLINE_OUT_TAU
        };
        self.level = if on {
            approach(self.level, goal, dt, tau)
        } else {
            goal
        };
        if target.is_none() && self.level < 0.02 {
            self.level = 0.;
            self.rect = None;
        }
        (self.rect, alpha * self.level)
    }
}

/// First: undo last frame's motion before menu systems read or write.
pub fn restore(
    mut motion: ResMut<UiMotion>,
    mut art: Query<
        (&mut Transform, Option<&mut Sprite>, Option<&mut TextColor>),
        With<OriginalUiArt>,
    >,
) {
    for (entity, applied) in motion.applied.drain() {
        let Ok((mut transform, sprite, text)) = art.get_mut(entity) else {
            continue;
        };
        *transform = applied.transform;
        if let Some(mut sprite) = sprite {
            if let Some(color) = applied.sprite_color {
                sprite.color = color;
            }
            if applied.sprite_size.is_some() {
                sprite.custom_size = applied.sprite_size;
            }
        }
        if let (Some(mut text), Some(color)) = (text, applied.text_color) {
            text.0 = color;
        }
    }
}

fn hover_key(base: &Transform) -> (i32, i32) {
    (
        (base.translation.x * 2.).round() as i32,
        (base.translation.y * 2.).round() as i32,
    )
}

/// Update, after `render`: rebuilt buttons resume the previous hover progress
/// at the same position, so the fill eases out as well as in.
pub fn remember_hover(
    mut motion: ResMut<UiMotion>,
    mut buttons: Query<(&mut NativeButtonVisual, Option<&mut Sprite>)>,
) {
    let mut next = Map::with_capacity(motion.hover.len());
    for (mut visual, sprite) in &mut buttons {
        let key = hover_key(&visual.base);
        if visual.is_added() {
            if let Some(&progress) = motion.hover.get(&key) {
                if progress > 0.001 {
                    visual.progress = progress;
                    // Same themed fill as `render` (not pressed).
                    let (_, amount) = button_feedback(progress, false);
                    let base = visual.tint.to_srgba();
                    let lift = 0.14 * amount;
                    let shade = |v: f32| (v + (1. - v) * lift).clamp(0., 1.);
                    if let Some(mut sprite) = sprite {
                        sprite.color = Color::srgba(
                            shade(base.red),
                            shade(base.green),
                            shade(base.blue),
                            base.alpha,
                        );
                    }
                }
            }
        }
        next.insert(key, visual.progress);
    }
    motion.hover = next;
}

fn close(a: f32, b: f32, eps: f32) -> bool {
    (a - b).abs() <= eps
}

/// PostUpdate (before transform propagation): advance timers and write this
/// frame's motion over the menu entities.
pub fn apply(
    mut commands: Commands,
    mut motion: ResMut<UiMotion>,
    mut ui: ResMut<OriginalUi>,
    game: Res<Match>,
    save: Res<SaveGame>,
    time: Res<Time>,
    mut art: Query<
        (
            Entity,
            &mut Transform,
            Option<&mut Sprite>,
            Option<&mut TextColor>,
        ),
        (With<OriginalUiArt>, Without<MotionOverlay>),
    >,
    mut overlay: Query<
        (&mut Sprite, &mut Visibility),
        (With<MotionOverlay>, Without<OriginalUiArt>),
    >,
) {
    let now = time.elapsed_secs_f64();
    let on = enabled(&save.0.profile);
    let menu = game.screen == Screen::Menu && !game.paused;
    let paused = game.paused && game.screen == Screen::Game;

    // Keep last frame's moved hits available to Update/input. Here, after
    // render, recover bases only when the hit still has our applied rect;
    // a redraw already supplied fresh resting hitboxes.
    let previous_hits = std::mem::take(&mut motion.hero_hits);
    for hit in &mut ui.hits {
        if let Some(previous) = hero_hit_key(&hit.action).and_then(|key| previous_hits.get(&key)) {
            if hit.rect == previous.moved {
                hit.rect = previous.base;
            }
        }
    }

    // Page transitions (never into or out of the title page).
    if menu {
        if ui.page != motion.page {
            let from_title = motion.page == "title";
            motion.page = ui.page.clone();
            motion.page_at = (on && ui.page != "title" && !from_title).then_some(now);
            motion.hero_at = (on && ui.page == "heroes").then_some(now);
            motion.hero_roster_y = HERO_ROSTER_HIDDEN_Y;
        }
    } else {
        motion.page.clear();
        motion.page_at = None;
        motion.hero_at = None;
    }
    if menu && ui.page == "heroes" {
        let target = if game.pointer_inside && game.pointer.y > 500. {
            HERO_ROSTER_SHOWN_Y
        } else {
            HERO_ROSTER_HIDDEN_Y
        };
        motion.hero_roster_y = if on {
            source_ease(motion.hero_roster_y, target, time.delta_secs())
        } else {
            target
        };
        // Keep click targets on the portrait tiles as heroCont moves. These
        // rects are recreated at their source position by every UI redraw.
        for hit in &mut ui.hits {
            if matches!(hit.action, Action::Hero(_))
                || matches!(hit.action, Action::RecruitPanel)
                    && hit.rect[2] >= 39.
                    && hit.rect[2] <= 41.
            {
                // Tiles sit 3.45 px below heroCont.y (local y 23.35 - 19.9).
                hit.rect[1] = motion.hero_roster_y + 3.45;
                hit.rect[3] = (572. - hit.rect[1]).clamp(0., 39.85);
            }
        }
    }

    // Menu.as:1650/1667: the Deploy picker roster slides up from y 605.
    if menu && ui.page == "deploy" && ui.squad_picker.is_some() {
        motion.deploy_roster_y = if on && motion.deploy_roster_y > 0. {
            source_ease(
                motion.deploy_roster_y,
                HERO_ROSTER_SHOWN_Y,
                time.delta_secs(),
            )
        } else if on {
            DEPLOY_ROSTER_HIDDEN_Y
        } else {
            HERO_ROSTER_SHOWN_Y
        };
        for hit in &mut ui.hits {
            if matches!(hit.action, Action::Hero(_)) {
                hit.rect[1] = motion.deploy_roster_y + 3.45;
            }
        }
    } else {
        motion.deploy_roster_y = 0.;
    }
    // Menu.as:1641-1660: info plates ease to y 415, or 395 while picking.
    let deploy_target = if ui.page == "deploy" && ui.squad_picker.is_some() {
        -20.
    } else {
        0.
    };
    motion.deploy_info = if on && menu && ui.page == "deploy" {
        source_ease(motion.deploy_info, deploy_target, time.delta_secs())
    } else {
        deploy_target
    };

    // Modal openings.
    let modal = if paused {
        Some("pause")
    } else if menu {
        if ui.page == "options" && ui.reset_pending {
            Some("reset")
        } else if ui.reward_notice(&save.0.profile).is_some() {
            Some("reward")
        } else if ui.confirm.is_some() {
            Some("confirm")
        } else if ui.recruiting {
            Some("recruit")
        } else {
            None
        }
    } else {
        None
    };
    if modal != motion.modal {
        motion.modal = modal;
        motion.modal_at = (on && modal.is_some()).then_some(now);
    }

    let page_t = motion
        .page_at
        .map(|at| (now - at) as f32)
        .filter(|t| *t < PAGE_FADE);
    if page_t.is_none() {
        motion.page_at = None;
    }
    let modal_t = motion
        .modal_at
        .map(|at| (now - at) as f32)
        .filter(|t| *t < MODAL_IN);
    if modal_t.is_none() {
        motion.modal_at = None;
    }

    // Overlay sprite: persistent, outside OriginalUiArt so rebuilds keep it.
    let overlay_alpha = page_t.map_or(0., page_overlay_alpha);
    match motion.overlay.and_then(|e| overlay.get_mut(e).ok()) {
        Some((mut sprite, mut visibility)) => {
            sprite.color = SLATE.with_alpha(overlay_alpha);
            let wanted = if overlay_alpha > 0.001 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *visibility != wanted {
                *visibility = wanted;
            }
        }
        None if motion.overlay.is_none() => {
            let h = CONTENT_BOTTOM - CONTENT_TOP;
            motion.overlay = Some(
                commands
                    .spawn((
                        Sprite::from_color(SLATE.with_alpha(0.), Vec2::new(800., h)),
                        xy(400., CONTENT_TOP + h * 0.5, OVERLAY_Z),
                        Visibility::Hidden,
                        MotionOverlay,
                    ))
                    .id(),
            );
        }
        None => {}
    }

    // Tooltips and the tab underline are found by their themed geometry.
    let mut tooltips: Vec<(f32, [f32; 4])> = Vec::new();
    let mut underline: Option<(Entity, (f32, f32))> = None;
    if menu {
        for (entity, transform, sprite, _) in &art {
            let Some(sprite) = sprite else { continue };
            let Some(size) = sprite.custom_size else {
                continue;
            };
            let p = transform.translation;
            let c = sprite.color.to_srgba();
            if p.z >= TOOLTIP_Z_MIN
                && close(c.red, TOOLTIP_FILL[0], 0.002)
                && close(c.green, TOOLTIP_FILL[1], 0.002)
                && close(c.blue, TOOLTIP_FILL[2], 0.002)
                && close(c.alpha, TOOLTIP_FILL[3], 0.002)
            {
                let (x, y) = (p.x + 400., 300. - p.y);
                tooltips.push((p.z, [x - size.x * 0.5, y - size.y * 0.5, size.x, size.y]));
            }
            let accent = ui_theme::palette::ACCENT.to_srgba();
            if close(p.z, UNDERLINE_Z, 0.004)
                && close(size.y, 2., 0.01)
                && close(300. - p.y, UNDERLINE_Y, 0.01)
                && close(c.red, accent.red, 0.002)
                && close(c.green, accent.green, 0.002)
                && close(c.blue, accent.blue, 0.002)
            {
                underline = Some((entity, (p.x + 400., size.x)));
            }
        }
    }
    if tooltips.is_empty() {
        motion.tooltip_since = None;
    } else if motion.tooltip_since.is_none() {
        motion.tooltip_since = Some(now);
    }
    let tooltip_a = motion
        .tooltip_since
        .map(|since| {
            if on {
                tooltip_alpha((now - since) as f32)
            } else {
                1.
            }
        })
        .filter(|a| *a < 1.);

    match (motion.tab, underline.map(|u| u.1)) {
        (Some(slide), Some(target)) => {
            if !close(slide.to.0, target.0, 0.5) || !close(slide.to.1, target.1, 0.5) {
                let from = if on { slide.current(now) } else { target };
                motion.tab = Some(TabSlide {
                    from,
                    to: target,
                    at: now,
                });
            }
        }
        (None, Some(target)) => {
            motion.tab = Some(TabSlide {
                from: target,
                to: target,
                at: now,
            })
        }
        (_, None) => motion.tab = None,
    }
    let tab = motion.tab.filter(|s| !s.settled(now));

    let hero_elapsed = motion.hero_at.map(|at| (now - at) as f32);
    let hero_moving = hero_elapsed.is_some_and(|t| t < 0.8);
    let roster_moving = menu && ui.page == "heroes";
    if !menu || ui.page != "heroes" {
        motion.hero_pointer_active = false;
        motion.hero_offsets = [Vec2::ZERO; 2];
    }
    if page_t.is_none()
        && modal_t.is_none()
        && tooltip_a.is_none()
        && tab.is_none()
        && !hero_moving
        && !roster_moving
    {
        return;
    }
    let slide = page_t.map(page_slide);
    let modal_k = modal_t.map(modal_amount);
    motion.hero_pointer_active = menu && ui.page == "heroes";
    motion.hero_offsets = [Vec2::ZERO; 2];
    if motion.hero_pointer_active {
        for index in 0..2 {
            motion.hero_offsets[index] = Vec2::new(
                hero_elapsed.map_or(0., |t| hero_side_offset(t, index == 0)),
                slide.unwrap_or(0.),
            );
        }
        for hit in &mut ui.hits {
            let Some(key) = hero_hit_key(&hit.action) else {
                continue;
            };
            let base = hit.rect;
            let side = usize::from(base[0] + base[2] * 0.5 > 570.);
            let offset = motion.hero_offsets[side];
            hit.rect[0] += offset.x;
            hit.rect[1] += offset.y;
            motion.hero_hits.insert(
                key,
                AppliedHit {
                    base,
                    moved: hit.rect,
                },
            );
        }
    }

    let underline_entity = underline.map(|u| u.0);
    let mut applied = std::mem::take(&mut motion.applied);
    for (entity, mut transform, sprite, text) in &mut art {
        let p = transform.translation;
        let stage_y = 300. - p.y;
        let mut offset = Vec2::ZERO;
        let mut scale = 1.;
        let mut alpha = 1.;
        let mut width = None;
        if let Some(dy) = slide {
            if p.z > 100.05 && p.z < 119. && stage_y > CONTENT_TOP && stage_y < CONTENT_BOTTOM - 3.
            {
                offset.y -= dy;
            }
        }
        if menu && ui.page == "heroes" && p.z >= 104. && p.z < 114. {
            let stage_x = p.x + 400.;
            let roster_title = (ROSTER_TITLE_Z - 0.05..ROSTER_TITLE_Z + 0.05).contains(&p.z);
            if roster_title || (510. ..=570.).contains(&stage_y) {
                offset.y -= motion.hero_roster_y + 3.45 - 518.35;
            } else if stage_y >= 110. && stage_y <= 505. {
                if let Some(t) = hero_elapsed {
                    if stage_x < 230. {
                        offset.x += hero_side_offset(t, true);
                    } else if stage_x > 570. {
                        offset.x += hero_side_offset(t, false);
                    }
                }
            }
        }
        // Plates are drawn at their settled offset; shift them to the eased one.
        if menu
            && ui.page == "deploy"
            && (108.85..112.06).contains(&p.z)
            && (380. ..=530.).contains(&stage_y)
        {
            offset.y -= motion.deploy_info - deploy_target;
        }
        if menu
            && ui.page == "deploy"
            && motion.deploy_roster_y > 0.
            && p.z >= 104.
            && p.z < 114.
            && (510. ..=570.).contains(&stage_y)
        {
            offset.y -= motion.deploy_roster_y + 3.45 - 518.35;
        }
        if let Some(k) = modal_k {
            // Menu modals: backdrop 119, card 119.5+. Pause: backdrop 100.
            let (backdrop, card) = if paused {
                (p.z < 100.05, p.z >= 100.05 && p.z < TOOLTIP_Z_MIN)
            } else {
                (
                    p.z >= 119. && p.z < 119.2,
                    p.z >= 119.2 && p.z < MODAL_Z_MAX,
                )
            };
            if backdrop {
                alpha *= k;
            } else if card {
                alpha *= k;
                scale = modal_scale(k);
                offset += p.truncate() * (scale - 1.);
            }
        }
        if let Some(a) = tooltip_a {
            if p.z >= TOOLTIP_Z_MIN {
                let (x, y) = (p.x + 400., stage_y);
                let inside = tooltips.iter().any(|(z, r)| {
                    p.z >= z - 0.001
                        && p.z <= z + TOOLTIP_Z_SPAN
                        && x >= r[0] - 1.
                        && x <= r[0] + r[2] + 1.
                        && y >= r[1] - 1.
                        && y <= r[1] + r[3] + 1.
                });
                if inside {
                    alpha *= a;
                }
            }
        }
        if let (Some(slide), Some(e)) = (tab, underline_entity) {
            if e == entity {
                let (x, w) = slide.current(now);
                offset.x += x - (p.x + 400.);
                width = Some(w);
            }
        }
        if offset == Vec2::ZERO && scale == 1. && alpha >= 1. && width.is_none() {
            continue;
        }
        let mut record = Applied {
            transform: *transform,
            sprite_color: None,
            sprite_size: None,
            text_color: None,
        };
        transform.translation.x += offset.x;
        transform.translation.y += offset.y;
        transform.scale.x *= scale;
        transform.scale.y *= scale;
        if let Some(mut sprite) = sprite {
            if alpha < 1. {
                record.sprite_color = Some(sprite.color);
                let a = sprite.color.alpha() * alpha;
                sprite.color.set_alpha(a);
            }
            if let Some(w) = width {
                record.sprite_size = sprite.custom_size;
                if let Some(size) = sprite.custom_size.as_mut() {
                    size.x = w;
                }
            }
        }
        if let Some(mut text) = text {
            if alpha < 1. {
                record.text_color = Some(text.0);
                let a = text.0.alpha() * alpha;
                text.0.set_alpha(a);
            }
        }
        applied.insert(entity, record);
    }
    motion.applied = applied;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_is_bounded_monotonic_and_ease_out() {
        assert_eq!(ease_out(-1.), 0.);
        assert_eq!(ease_out(0.), 0.);
        assert_eq!(ease_out(1.), 1.);
        assert_eq!(ease_out(2.), 1.);
        let mut last = 0.;
        for i in 1..=20 {
            let v = ease_out(i as f32 / 20.);
            assert!(v >= last);
            last = v;
        }
        // Ease-out: most of the movement happens early.
        assert!(ease_out(0.5) > 0.8);
        assert_eq!(progress(1., 0.), 1.);
    }

    #[test]
    fn heroes_panels_and_roster_use_menu_source_positions_at_30_hz() {
        assert_eq!(hero_side_offset(0., true), -235.);
        assert_eq!(hero_side_offset(0., false), 250.);
        assert!((hero_side_offset(1. / 30., true) + 164.5).abs() < 0.01);
        assert!((hero_side_offset(1. / 30., false) - 175.).abs() < 0.01);
        assert!((source_ease(572., 515., 1. / 30.) - 554.9).abs() < 0.01);
        assert!(hero_side_offset(1., true).abs() < 0.01);
        assert!(hero_side_offset(1., false).abs() < 0.01);
    }

    #[test]
    fn heroes_moving_panels_keep_hits_and_hover_on_the_visible_controls() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, path) = crate::input_tests::fixture(Screen::Menu);
        app.init_resource::<UiMotion>();
        app.world_mut().resource_mut::<OriginalUi>().page = "heroes".into();
        app.world_mut()
            .run_system_once(super::super::render)
            .unwrap();
        let base = app
            .world()
            .resource::<OriginalUi>()
            .hits
            .iter()
            .find(|h| matches!(h.action, Action::OpenPicker(0)))
            .unwrap()
            .rect;
        let apply = app.world_mut().register_system(super::apply);
        app.world_mut().run_system(apply).unwrap();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(0.1));
        app.world_mut().run_system_once(super::restore).unwrap();
        app.world_mut().run_system(apply).unwrap();
        let moved = app
            .world()
            .resource::<OriginalUi>()
            .hits
            .iter()
            .find(|h| matches!(h.action, Action::OpenPicker(0)))
            .unwrap()
            .rect;
        assert!((moved[0] - base[0] - hero_side_offset(0.1, false)).abs() < 0.01);
        let pointer = Vec2::new(moved[0] + 5., moved[1] + 10.);
        let settled = app.world().resource::<UiMotion>().hero_pointer(pointer);
        assert!((settled.x - base[0] - 5.).abs() < 0.01);
        assert!((settled.y - base[1] - 10.).abs() < 0.01);
        // Reapplying the same state cannot accumulate an additional offset.
        app.world_mut().run_system_once(super::restore).unwrap();
        app.world_mut().run_system(apply).unwrap();
        let again = app
            .world()
            .resource::<OriginalUi>()
            .hits
            .iter()
            .find(|h| matches!(h.action, Action::OpenPicker(0)))
            .unwrap()
            .rect;
        assert_eq!(again, moved);
        // A signature-driven redraw supplies fresh settled hitboxes.
        app.world_mut().resource_mut::<OriginalUi>().dirty = true;
        app.world_mut().run_system_once(super::restore).unwrap();
        app.world_mut()
            .run_system_once(super::super::render)
            .unwrap();
        app.world_mut().run_system(apply).unwrap();
        let rebuilt = app
            .world()
            .resource::<OriginalUi>()
            .hits
            .iter()
            .find(|h| matches!(h.action, Action::OpenPicker(0)))
            .unwrap()
            .rect;
        assert_eq!(rebuilt, moved);
        drop(app);
        crate::input_tests::cleanup(&path);
    }

    #[test]
    fn hidden_hero_roster_moves_its_click_targets_below_the_content() {
        let (mut app, path) = crate::input_tests::fixture(Screen::Menu);
        app.init_resource::<UiMotion>();
        app.world_mut().resource_mut::<OriginalUi>().page = "heroes".into();
        let render = app.world_mut().register_system(super::super::render);
        app.world_mut().run_system(render).unwrap();
        let apply = app.world_mut().register_system(super::apply);
        app.world_mut().run_system(apply).unwrap();
        let ui = app.world().resource::<OriginalUi>();
        let hero_hit = ui
            .hits
            .iter()
            .find(|hit| matches!(hit.action, Action::Hero(_)))
            .unwrap();
        // Tile 2076 tops are heroCont.y + 3.45 (575.45 while tucked away).
        assert!((hero_hit.rect[1] - (HERO_ROSTER_HIDDEN_Y + 3.45)).abs() < 0.01);
        assert!(
            hovered_hit(&ui.hits, Vec2::new(hero_hit.rect[0] + 10., 538.), true)
                .is_none_or(|i| !matches!(ui.hits[i].action, Action::Hero(_)))
        );
        drop(app);
        crate::input_tests::cleanup(&path);
    }

    #[test]
    fn deploy_picker_roster_starts_below_the_screen_and_slides_up() {
        let (mut app, path) = crate::input_tests::fixture(Screen::Menu);
        app.init_resource::<UiMotion>();
        // A reserve hero: squad members have no picker tile.
        app.world_mut()
            .resource_mut::<SaveGame>()
            .0
            .recruit_hero("eng", "Reserve")
            .unwrap();
        {
            let mut ui = app.world_mut().resource_mut::<OriginalUi>();
            ui.page = "deploy".into();
            ui.squad_picker = Some(1);
        }
        let render = app.world_mut().register_system(super::super::render);
        app.world_mut().run_system(render).unwrap();
        let apply = app.world_mut().register_system(super::apply);
        app.world_mut().run_system(apply).unwrap();
        let ui = app.world().resource::<OriginalUi>();
        let hero_hit = ui
            .hits
            .iter()
            .find(|hit| matches!(hit.action, Action::Hero(_)))
            .unwrap();
        // Menu.as:1667 eases heroCont from 605 toward 515 while picking.
        assert!((hero_hit.rect[1] - (DEPLOY_ROSTER_HIDDEN_Y + 3.45)).abs() < 0.01);
        assert!(
            (source_ease(DEPLOY_ROSTER_HIDDEN_Y, HERO_ROSTER_SHOWN_Y, 1. / 30.) - 578.).abs()
                < 0.01
        );
        drop(app);
        crate::input_tests::cleanup(&path);
    }

    #[test]
    fn transitions_finish_within_budget_and_rest_clean() {
        assert!(PAGE_FADE <= 0.22 && PAGE_SLIDE <= PAGE_FADE);
        assert!((page_overlay_alpha(0.) - OVERLAY_PEAK).abs() < 1e-6);
        assert!((page_slide(0.) - SLIDE_PX).abs() < 1e-6);
        assert_eq!(page_overlay_alpha(PAGE_FADE), 0.);
        assert_eq!(page_slide(PAGE_SLIDE), 0.);
        assert_eq!(page_slide(10.), 0.);
        assert!((modal_scale(modal_amount(0.)) - MODAL_SCALE_FROM).abs() < 1e-6);
        assert_eq!(modal_scale(modal_amount(MODAL_IN)), 1.);
    }

    #[test]
    fn tooltip_waits_for_hover_delay_then_fades_in() {
        assert_eq!(tooltip_alpha(0.), 0.);
        assert_eq!(tooltip_alpha(TOOLTIP_DELAY), 0.);
        let mid = tooltip_alpha(TOOLTIP_DELAY + TOOLTIP_FADE * 0.5);
        assert!(mid > 0. && mid < 1.);
        assert_eq!(tooltip_alpha(TOOLTIP_DELAY + TOOLTIP_FADE), 1.);
    }

    #[test]
    fn tab_underline_glides_from_previous_tab() {
        let slide = TabSlide {
            from: (100., 80.),
            to: (300., 60.),
            at: 1.,
        };
        assert_eq!(slide.current(1.), (100., 80.));
        let (x, w) = slide.current(1. + TAB_SLIDE as f64 * 0.5);
        assert!(x > 200. && x < 300. && w < 80. && w > 60.);
        assert_eq!(slide.current(1. + TAB_SLIDE as f64), (300., 60.));
        assert!(slide.settled(1. + TAB_SLIDE as f64));
    }

    #[test]
    fn hover_outline_eases_in_and_out_or_snaps_when_reduced() {
        let rect = Some([10., 10., 50., 20.]);
        let mut fade = OutlineFade::default();
        let (r, a) = fade.step(rect, 1., 1. / 60., true);
        assert_eq!(r, rect);
        assert!(a > 0. && a < 0.5);
        for _ in 0..30 {
            fade.step(rect, 1., 1. / 60., true);
        }
        // Fading out keeps the last rect until it is nearly transparent.
        let (r, a) = fade.step(None, 1., 1. / 60., true);
        assert_eq!(r, rect);
        assert!(a > 0.5 && a < 1.);
        for _ in 0..60 {
            fade.step(None, 1., 1. / 60., true);
        }
        assert_eq!(fade.step(None, 1., 1. / 60., true), (None, 0.));
        let mut reduced = OutlineFade::default();
        assert_eq!(reduced.step(rect, 0.55, 1. / 60., false), (rect, 0.55));
        assert_eq!(reduced.step(None, 0.55, 1. / 60., false), (None, 0.));
    }
}
