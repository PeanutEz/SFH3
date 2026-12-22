//! Source Logo_Splash title and asset-loading overlay.
//!
//! The title follows Logo_Splash (symbol232): a static plate (backdrop, floor
//! shadows and logo) with the seven heroes drawn from frame sheets, each
//! looping its own source idle (`title_actor_*`, symbols 186/195/203/210/221,
//! 65-77 frames at 30 fps; frame 13 stops only the splash timeline). It opens
//! with the source white flash (morph shape 223 over frames 1-12) and keeps
//! the original SimpleButton PLAY art and its over/down states. Entities are rebuilt by `render`
//! (signature-driven) through [`draw`]; [`animate`] advances them every frame
//! from time and pointer state kept in [`TitleMotion`].
//!
//! The loading screen is shown at startup while the handles held by
//! `OriginalUi` (fonts, plates, portraits, weapon icons) are still loading.
//! It is skipped for `--smoke-test`, `--start`, `--demo`, `--menu-page` and
//! `--capture` runs. Debug: `SFH_FORCE_LOADING=N` forces it for at least N
//! frames even with those flags (the bar then also advances over the N frames
//! so a capture shows a partially filled state).
#![allow(dead_code)]
use super::ui_theme::{self as theme, Align, palette, size};
use super::*;

/// Stage rect of the original PLAY hit (kept for input parity).
pub const PLAY_HIT: [f32; 4] = [315.1, 510.45, 162., 39.85];
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Logo_Splash frames 1-12: white morph shape 223 fades out at 30 fps.
const FADE_IN: f32 = 12. / 30.;
const FADE_OUT: f32 = 0.4;
const LOAD_TIMEOUT: f64 = 10.;
const LOADING_Z: f32 = 890.;
/// Child frame index each hero shows when the splash stops at frame 13.
const ACTOR_START: u32 = 12;

/// Per-entity animation role on the title page.
#[derive(Component, Clone, Copy)]
pub enum TitleAnim {
    /// Looping hero frame sheet: cell count, grid columns, cell size in pixels.
    Actor {
        frames: u32,
        columns: u32,
        cell: Vec2,
    },
    Fade,
}

/// Title page timing shared across signature rebuilds.
#[derive(Resource, Default)]
pub struct TitleMotion {
    entered: Option<f64>,
}

/// Sheet cell shown `ticks` source frames after the splash stopped.
pub fn actor_cell(ticks: u32, frames: u32, columns: u32, cell: Vec2) -> Rect {
    let frame = (ACTOR_START + ticks) % frames.max(1);
    let (col, row) = (frame % columns.max(1), frame / columns.max(1));
    Rect::from_corners(
        Vec2::new(col as f32 * cell.x, row as f32 * cell.y),
        Vec2::new((col + 1) as f32 * cell.x, (row + 1) as f32 * cell.y),
    )
}

pub struct TitlePlugin;
impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TitleMotion>()
            .add_systems(Startup, setup_loading.after(crate::setup))
            .add_systems(Update, (loading, animate).chain().after(super::render));
    }
}

/// Title page UI. Called by `render` on every rebuild of the title page.
pub fn draw(ui: &mut OriginalUi, c: &mut Commands) {
    // Heroes over the static plate drawn by `render`, in source depth order.
    for index in 1.. {
        let id = format!("title_actor_{index}");
        let (Some(image), Some(sheet)) = (ui.images.get(&id).cloned(), ui.screens.get(&id)) else {
            break;
        };
        let cell = Vec2::new(sheet.cell_pixel_width, sheet.cell_pixel_height);
        c.spawn((
            Sprite {
                image,
                rect: Some(actor_cell(0, sheet.frames, sheet.columns, cell)),
                custom_size: Some(Vec2::new(sheet.width, sheet.height)),
                ..default()
            },
            xy(
                -sheet.pivot[0] + sheet.width * 0.5,
                -sheet.pivot[1] + sheet.height * 0.5,
                100.05 + index as f32 * 0.01,
            ),
            TitleAnim::Actor {
                frames: sheet.frames,
                columns: sheet.columns,
                cell,
            },
            OriginalUiArt,
        ));
    }
    // Logo_Splash stops at frame 13 with bt_play visible. Its original
    // shape and lettering are already in the plate; hover/down use the
    // exported SimpleButton states through original_ui::source_hover_feedback.
    ui.hits.push(Hit {
        rect: ui.rect("bt_play", PLAY_HIT),
        action: Action::TitlePlay,
    });
    c.spawn((
        Sprite::from_color(Color::WHITE, Vec2::new(800., 600.)),
        xy(400., 300., 125.),
        TitleAnim::Fade,
        OriginalUiArt,
    ));
}

fn title_visible(game: &Match, ui: &OriginalUi) -> bool {
    game.screen == Screen::Menu && !game.paused && ui.page == "title"
}

fn animate(
    time: Res<Time>,
    game: Res<Match>,
    ui: Res<OriginalUi>,
    cinematic: Option<Res<crate::cinematics::CinematicPlayer>>,
    loading: Option<Res<LoadingScreen>>,
    mut motion: ResMut<TitleMotion>,
    mut parts: Query<(&TitleAnim, &mut Sprite)>,
) {
    let now = time.elapsed_secs_f64();
    let covered = cinematic.as_ref().is_some_and(|c| c.is_active())
        || loading
            .as_ref()
            .is_some_and(|l| l.state == LoadState::Active);
    if !title_visible(&game, &ui) || covered {
        motion.entered = None;
    } else if motion.entered.is_none() {
        // A fading loading screen hands over: start the title fade with it.
        motion.entered = Some(match loading.as_deref() {
            Some(LoadingScreen {
                state: LoadState::Fading(start),
                ..
            }) => *start,
            _ => now,
        });
    }
    let since = motion.entered.map_or(0., |e| (now - e) as f32);
    // Hero children loop from the splash stop at 30 source frames a second.
    let ticks = (since * 30.) as u32;
    for (anim, mut sprite) in &mut parts {
        match *anim {
            TitleAnim::Actor {
                frames,
                columns,
                cell,
            } => {
                sprite.rect = Some(actor_cell(ticks, frames, columns, cell));
            }
            TitleAnim::Fade => {
                let a = if motion.entered.is_some() {
                    (1. - since / FADE_IN).clamp(0., 1.)
                } else {
                    1.
                };
                sprite.color = Color::WHITE.with_alpha(a);
            }
        }
    }
}

// ---------------------------------------------------------------- loading

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LoadState {
    Active,
    Fading(f64),
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Group {
    Fonts,
    Interface,
    Heroes,
    Weapons,
}
impl Group {
    const ORDER: [Group; 4] = [
        Group::Fonts,
        Group::Interface,
        Group::Heroes,
        Group::Weapons,
    ];
    fn status(self) -> &'static str {
        match self {
            Group::Fonts => "Loading fonts\u{2026}",
            Group::Interface => "Loading interface\u{2026}",
            Group::Heroes => "Loading heroes\u{2026}",
            Group::Weapons => "Loading weapons\u{2026}",
        }
    }
}

#[derive(Resource)]
pub struct LoadingScreen {
    pub state: LoadState,
    pending: Vec<(Group, bevy::asset::UntypedAssetId)>,
    totals: [usize; 4],
    total: usize,
    started: Option<f64>,
    shown: f32,
    frames: u32,
    force_frames: Option<u32>,
}

#[derive(Component, Clone, Copy)]
struct LoadingArt {
    base: Color,
    role: LoadingRole,
}
#[derive(Clone, Copy, PartialEq)]
enum LoadingRole {
    Static,
    Fill,
    Percent,
    Status,
}

const TRACK: [f32; 4] = [270., 300., 260., 3.];

fn setup_loading(mut commands: Commands, options: Res<crate::Options>, ui: Res<OriginalUi>) {
    let force_frames = std::env::var("SFH_FORCE_LOADING")
        .ok()
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|n| *n > 0);
    let headless = options.smoke
        || options.start
        || options.demo
        || options.menu_page.is_some()
        || options.capture.is_some();
    if headless && force_frames.is_none() {
        commands.insert_resource(LoadingScreen {
            state: LoadState::Done,
            pending: Vec::new(),
            totals: [0; 4],
            total: 0,
            started: None,
            shown: 1.,
            frames: 0,
            force_frames: None,
        });
        return;
    }
    let mut pending = Vec::new();
    for font in [
        &ui.font,
        &ui.font_book,
        &ui.font_light,
        &ui.font_black,
        &ui.font_medium,
    ] {
        pending.push((Group::Fonts, font.id().untyped()));
    }
    let interface = ui
        .images
        .values()
        .chain(ui.bars.values().map(|(_, h)| h))
        .chain(ui.score_fills.values().map(|(_, h)| h))
        .chain(ui.badges.values())
        .chain(ui.map_previews.values());
    pending.extend(interface.map(|h| (Group::Interface, h.id().untyped())));
    pending.extend(
        ui.portraits
            .values()
            .chain(ui.perk_icons.values())
            .map(|h| (Group::Heroes, h.id().untyped())),
    );
    pending.extend(
        ui.icons
            .values()
            .map(|h| (Group::Weapons, h.id().untyped())),
    );
    let mut totals = [0; 4];
    for (group, _) in &pending {
        totals[*group as usize] += 1;
    }
    let total = pending.len();
    commands.insert_resource(LoadingScreen {
        state: LoadState::Active,
        pending,
        totals,
        total,
        started: None,
        shown: 0.,
        frames: 0,
        force_frames,
    });

    let z = LOADING_Z;
    let put = |c: &mut Commands, entity: Entity, base: Color, role: LoadingRole| {
        c.entity(entity)
            .remove::<OriginalUiArt>()
            .insert(LoadingArt { base, role });
    };
    let bg = Color::srgb(0.14, 0.14, 0.14);
    let e = theme::rect_sprite(&mut commands, [-40., -40., 880., 680.], bg, z);
    put(&mut commands, e, bg, LoadingRole::Static);
    // Soft full-width teal haze behind the block (non-overlapping strips).
    let strips = 48;
    for i in 0..strips {
        let f = (i as f32 + 0.5) / strips as f32 * 2. - 1.;
        let tint = Color::srgba(1.0, 0.8, 0.0, 0.055 * (1. - f * f).powi(2));
        let h = 240. / strips as f32;
        let e = theme::rect_sprite(
            &mut commands,
            [-40., 160. + i as f32 * h, 880., h],
            tint,
            z + 0.01,
        );
        put(&mut commands, e, tint, LoadingRole::Static);
    }
    let e = theme::rect_sprite(
        &mut commands,
        [386., 232., 28., 3.],
        palette::ACCENT,
        z + 0.05,
    );
    put(&mut commands, e, palette::ACCENT, LoadingRole::Static);
    let e = theme::label(
        &mut commands,
        &ui.font_black,
        "STRIKE FORCE HEROES 3",
        [0., 246., 800., 34.],
        26.,
        palette::TEXT,
        Align::Center,
        z + 0.05,
    );
    put(&mut commands, e, palette::TEXT, LoadingRole::Static);
    let e = theme::rect_sprite(&mut commands, TRACK, palette::TRACK, z + 0.05);
    put(&mut commands, e, palette::TRACK, LoadingRole::Static);
    let e = theme::rect_sprite(
        &mut commands,
        [TRACK[0], TRACK[1], 0., TRACK[3]],
        palette::ACCENT,
        z + 0.06,
    );
    put(&mut commands, e, palette::ACCENT, LoadingRole::Fill);
    let e = theme::label(
        &mut commands,
        &ui.font_medium,
        Group::Fonts.status(),
        [TRACK[0], 309., 190., 16.],
        size::BODY,
        palette::MUTED,
        Align::Left,
        z + 0.05,
    );
    put(&mut commands, e, palette::MUTED, LoadingRole::Status);
    let e = theme::label(
        &mut commands,
        &ui.font_medium,
        "0%",
        [TRACK[0] + TRACK[2] - 70., 309., 70., 16.],
        size::LABEL,
        palette::TEXT,
        Align::Right,
        z + 0.05,
    );
    put(&mut commands, e, palette::TEXT, LoadingRole::Percent);
    let tint = palette::MUTED.with_alpha(0.75);
    let e = theme::label(
        &mut commands,
        &ui.font_book,
        format!("v{VERSION}"),
        [600., 581., 190., 14.],
        size::SMALL,
        tint,
        Align::Right,
        z + 0.05,
    );
    put(&mut commands, e, tint, LoadingRole::Static);
}

/// Group whose share of the bar contains `fraction` (forced debug mode).
fn group_at(fraction: f32, totals: [usize; 4]) -> Group {
    let total = totals.iter().sum::<usize>().max(1) as f32;
    let mut acc = 0.;
    for group in Group::ORDER {
        acc += totals[group as usize] as f32 / total;
        if fraction < acc {
            return group;
        }
    }
    Group::Weapons
}

fn loading(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<AssetServer>,
    screen: Option<ResMut<LoadingScreen>>,
    mut arts: Query<(
        Entity,
        &LoadingArt,
        &mut Transform,
        Option<&mut Sprite>,
        Option<&mut TextColor>,
        Option<&mut bevy::sprite::Text2dShadow>,
        Option<&mut Text2d>,
    )>,
) {
    let Some(mut screen) = screen else { return };
    if screen.state == LoadState::Done {
        return;
    }
    let now = time.elapsed_secs_f64();
    let started = *screen.started.get_or_insert(now);
    screen.frames += 1;
    screen.pending.retain(|(_, id)| {
        !assets.is_loaded_with_dependencies(*id)
            && !matches!(assets.load_state(*id), bevy::asset::LoadState::Failed(_))
    });
    let mut actual = if screen.total == 0 {
        1.
    } else {
        1. - screen.pending.len() as f32 / screen.total as f32
    };
    let mut group = screen.pending.first().map(|(g, _)| *g);
    if let Some(n) = screen.force_frames {
        actual = actual.min(screen.frames as f32 / n as f32);
        group = Some(group_at(actual, screen.totals));
    }
    let ease = 1. - (-time.delta_secs() * 10.).exp();
    screen.shown += (actual - screen.shown) * ease;
    if actual >= 1. && screen.shown > 0.995 {
        screen.shown = 1.;
    }
    let finished = screen.shown >= 1. && screen.force_frames.is_none_or(|n| screen.frames >= n);
    if screen.state == LoadState::Active
        && (finished || (screen.force_frames.is_none() && now - started > LOAD_TIMEOUT))
    {
        screen.state = LoadState::Fading(now);
    }
    let alpha = match screen.state {
        LoadState::Fading(at) => {
            let f = (1. - (now - at) as f32 / FADE_OUT).clamp(0., 1.);
            f * f * (3. - 2. * f)
        }
        _ => 1.,
    };
    if alpha <= 0. {
        screen.state = LoadState::Done;
        screen.pending = Vec::new();
        for (entity, ..) in &arts {
            commands.entity(entity).despawn();
        }
        return;
    }
    let percent = format!("{}%", (screen.shown * 100.).floor() as u32);
    let status = match group {
        _ if screen.shown >= 1. => "Ready",
        Some(group) => group.status(),
        None => "Finishing\u{2026}",
    };
    for (_, art, mut transform, sprite, color, shadow, text) in &mut arts {
        if let Some(mut sprite) = sprite {
            sprite.color = art.base.with_alpha(art.base.alpha() * alpha);
            if art.role == LoadingRole::Fill {
                let w = TRACK[2] * screen.shown;
                sprite.custom_size = Some(Vec2::new(w, TRACK[3]));
                transform.translation.x = TRACK[0] + w * 0.5 - 400.;
            }
        }
        if let Some(mut color) = color {
            color.0 = art.base.with_alpha(art.base.alpha() * alpha);
        }
        if let Some(mut shadow) = shadow {
            shadow.color = Color::BLACK.with_alpha(0.85 * alpha);
        }
        if let Some(mut text) = text {
            let wanted = match art.role {
                LoadingRole::Percent => Some(percent.as_str()),
                LoadingRole::Status => Some(status),
                _ => None,
            };
            if let Some(wanted) = wanted
                && text.0 != wanted
            {
                text.0 = wanted.to_string();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_heroes_loop_their_own_logo_splash_timelines_over_a_hero_free_plate() {
        let catalog: UiCatalog =
            serde_json::from_str(include_str!("../../../assets/derived/scripts/ui.json")).unwrap();
        let actors: Vec<_> = (1..)
            .map_while(|i| {
                catalog
                    .screens
                    .iter()
                    .find(|s| s.id == format!("title_actor_{i}"))
            })
            .collect();
        // symbol232 depth order: 186, 195, 203, 210, 186, 195, 221 (frame counts).
        let frames: Vec<u32> = actors.iter().map(|a| a.frames).collect();
        assert_eq!(frames, [67, 77, 75, 65, 67, 77, 71]);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for actor in &actors {
            assert!(
                actor.pivot[0] <= 0. && actor.pivot[1] <= 0.,
                "{} starts inside the stage",
                actor.id
            );
            assert!(
                -actor.pivot[0] + actor.width <= 800. && -actor.pivot[1] + actor.height <= 600.
            );
            let (w, h) = image::image_dimensions(root.join(&actor.image)).unwrap();
            let cell = Vec2::new(actor.cell_pixel_width, actor.cell_pixel_height);
            let last = actor_cell(
                actor.frames - 1 - ACTOR_START,
                actor.frames,
                actor.columns,
                cell,
            );
            assert!(
                last.max.x <= w as f32 && last.max.y <= h as f32,
                "{} sheet holds every frame",
                actor.id
            );
            assert!(w <= 8192 && h <= 8192);
        }
        // The loop wraps to its first cell and starts on source frame 13.
        let cell = Vec2::new(10., 20.);
        assert_eq!(actor_cell(0, 67, 8, cell).min, Vec2::new(40., 20.));
        assert_eq!(actor_cell(67 - ACTOR_START, 67, 8, cell).min, Vec2::ZERO);
        // The plate keeps logo/backdrop/PLAY but not the hero children.
        let title = catalog.screens.iter().find(|s| s.id == "title").unwrap();
        assert!(title.nodes.iter().any(|n| n.name == "bt_play"));
    }

    #[test]
    fn forced_loading_status_walks_groups_in_order() {
        let totals = [5, 50, 20, 25];
        assert_eq!(group_at(0.0, totals), Group::Fonts);
        assert_eq!(group_at(0.3, totals), Group::Interface);
        assert_eq!(group_at(0.6, totals), Group::Heroes);
        assert_eq!(group_at(0.9, totals), Group::Weapons);
    }
}
