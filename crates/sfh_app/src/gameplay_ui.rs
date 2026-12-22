//! Unit symbol2040 labels and Game.as first-mission tutorial score stages.
use super::*;
#[path = "killfeed.rs"]
pub mod killfeed;

#[derive(Component)]
pub struct GameplayUiArt;
#[derive(Component)]
pub(crate) struct GameplayTutorialArt;
/// Black copy drawn just behind a unit's name/level text.
#[derive(Component)]
pub(crate) struct UnitLabelShadow;
/// Hud.mc_streakarrow: the source down-arrow over a ready killstreak.
#[derive(Component)]
pub(crate) struct StreakArrowArt;

#[derive(Default)]
pub(crate) struct UnitLabelCache {
    identity: String,
    parts: Vec<(Entity, f32, f32, f32)>,
    /// Unfaded colour of each sprite/text part (shadows included).
    paints: Vec<(Entity, Color, bool)>,
    /// Cloak fade last written to `paints`.
    alpha: f32,
}

/// Status.as:934-947 cloak alpha as `(body, overhead)`.
///
/// The focused unit and source team 1 fade only `Unit.MC` (`1 - sInvis*0.8`),
/// so their symbol2040 name, level, class icon and `mc_hp` bar stay opaque.
/// Every other unit fades the whole Unit clip (`alpha = 1 - sInvis`), which
/// takes those overhead children with it. Source team 1 is port team 0 in
/// team modes and One Man Army (MatchSettings.as squad / Unit.as:499); the
/// free-for-all modes keep every unit on source team 0.
pub fn cloak_alpha(world: &sfh_core::World, index: usize) -> (f32, f32) {
    let Some(unit) = world.units.get(index) else {
        return (1., 1.);
    };
    let invisibility = unit.status.invisibility.clamp(0., 1.) as f32;
    let teams = world.config.mode.is_team() || world.config.mode == GameMode::OneManArmy;
    if index == world.controlled_unit || (teams && unit.team == 0) {
        (1. - invisibility * 0.8, 1.)
    } else {
        (1. - invisibility, 1. - invisibility)
    }
}

/// In-match HUD drawn from the Hud clip (symbol3715): the frame-1 plate,
/// the `hud_bg.bar_*` fills, `scorebar` rails and the text fields at their
/// display-list bounds, fonts, colours and GlowFilters (ui.json `hud` nodes).
///
/// Sprites carry `OriginalHudArt` (the HUD despawns those every frame), while
/// text lives in [`HudTexts`], a retained cache keyed by name so values update
/// in place instead of rebuilding text layouts each frame.
pub mod hud_kit {
    use super::super::ui_theme::{Align, palette};
    use super::*;

    /// Hud frame-1 plate depth; the bloody screen sits just below at 84.
    const PLATE_Z: f32 = 85.;
    /// Flash GlowFilter (blur 4-5, strength 3) approximated by eight crisp
    /// copies one stage pixel out, like the unit name tags.
    const GLOW: [(f32, f32); 8] = [
        (1.2, 0.),
        (-1.2, 0.),
        (0., 1.2),
        (0., -1.2),
        (0.85, 0.85),
        (-0.85, 0.85),
        (0.85, -0.85),
        (-0.85, -0.85),
    ];
    /// DownArrow (symbol3570) frames 1-16: y of shape 3569 in the clip.
    const DOWN_ARROW_Y: [f32; 16] = [
        -17.9, -18.85, -19.65, -20.35, -20.9, -21.35, -21.65, -21.85, -21.9, -21.8, -21.55, -21.15,
        -20.6, -19.85, -18.95, -17.9,
    ];

    pub fn rect(commands: &mut Commands, rect: [f32; 4], tint: Color, z: f32) {
        if rect[2] <= 0. || rect[3] <= 0. {
            return;
        }
        commands.spawn((
            Sprite::from_color(tint, Vec2::new(rect[2], rect[3])),
            xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
            OriginalHudArt,
        ));
    }

    fn outline_width(commands: &mut Commands, r: [f32; 4], tint: Color, width: f32, z: f32) {
        let [x, y, w, h] = r;
        rect(commands, [x, y, w, width], tint, z);
        rect(commands, [x, y + h - width, w, width], tint, z);
        rect(commands, [x, y + width, width, h - width * 2.], tint, z);
        rect(
            commands,
            [x + w - width, y + width, width, h - width * 2.],
            tint,
            z,
        );
    }

    /// A class/streak/mode badge scaled to fit and centred in `r`.
    pub fn badge(
        commands: &mut Commands,
        ui: &OriginalUi,
        id: &str,
        r: [f32; 4],
        alpha: f32,
        z: f32,
    ) {
        let Some(image) = ui.badges.get(id) else {
            return;
        };
        let size = ui
            .badge_geometry
            .get(id)
            .map(|geometry| geometry.0)
            .unwrap_or([12.; 2]);
        let scale = (r[2] / size[0].max(1.)).min(r[3] / size[1].max(1.));
        commands.spawn((
            Sprite {
                image: image.clone(),
                color: Color::WHITE.with_alpha(alpha),
                custom_size: Some(Vec2::new(size[0] * scale, size[1] * scale)),
                ..default()
            },
            xy(r[0] + r[2] * 0.5, r[1] + r[3] * 0.5, z),
            OriginalHudArt,
        ));
    }

    /// An `mc_icon` clip (symbol2034 frame `id`) placed by its registration
    /// point at `at` with the display-list `scale`, optionally under a
    /// GlowFilter of `glow` (black for mc_class/mc_streak/mc_mode).
    #[allow(clippy::too_many_arguments)]
    pub fn icon_at(
        commands: &mut Commands,
        ui: &OriginalUi,
        id: &str,
        at: [f32; 2],
        scale: f32,
        tint: Color,
        glow: Option<Color>,
        z: f32,
    ) {
        let (Some(image), Some((size, pivot))) = (ui.badges.get(id), ui.badge_geometry.get(id))
        else {
            return;
        };
        let x = at[0] + (size[0] * 0.5 - pivot[0]) * scale;
        let y = at[1] + (size[1] * 0.5 - pivot[1]) * scale;
        let dims = Vec2::new(size[0] * scale, size[1] * scale);
        let mut spawn = |tint: Color, dx: f32, dy: f32, z: f32| {
            commands.spawn((
                Sprite {
                    image: image.clone(),
                    color: tint,
                    custom_size: Some(dims),
                    ..default()
                },
                xy(x + dx, y + dy, z),
                OriginalHudArt,
            ));
        };
        if let Some(glow) = glow {
            for (dx, dy) in GLOW {
                spawn(glow, dx * 1.4, dy * 1.4, z - 0.01);
            }
        }
        spawn(tint, 0., 0., z);
    }

    /// A ui.json piece (`hud_*` screen record) drawn by its registration
    /// point, with the display-list scale.
    fn piece(
        commands: &mut Commands,
        ui: &OriginalUi,
        id: &str,
        at: [f32; 2],
        scale: [f32; 2],
        tint: Color,
        z: f32,
    ) -> Option<Entity> {
        let (Some(image), Some(source)) = (ui.images.get(id), ui.screens.get(id)) else {
            return None;
        };
        let entity = commands.spawn((
            Sprite {
                image: image.clone(),
                color: tint,
                custom_size: Some(Vec2::new(source.width * scale[0], source.height * scale[1])),
                ..default()
            },
            xy(
                at[0] + (source.width * 0.5 - source.pivot[0]) * scale[0],
                at[1] + (source.height * 0.5 - source.pivot[1]) * scale[1],
                z,
            ),
            OriginalHudArt,
        ));
        Some(entity.id())
    }

    /// Unit.as:1116 shows `Hud.mc_streakarrow` while the killstreak is ready.
    /// Fallback when the exported clip art is missing: the shape is rebuilt
    /// from the shared rect primitive (a shaft plus a downward triangle head).
    pub fn streak_arrow(commands: &mut Commands, r: [f32; 4], tint: Color, z: f32) {
        // Shape 3569 (31 x 36.85, origin 15.5, 18.45): a bar, a gap, then
        // the stem and a symmetric head pointing down at the icon.
        let [x, y, w, h] = r;
        let (sx, sy) = (w / 31., h / 36.85);
        let mut piece = |rect: [f32; 4]| {
            if rect[2] <= 0. || rect[3] <= 0. {
                return;
            }
            commands.spawn((
                Sprite::from_color(tint, Vec2::new(rect[2], rect[3])),
                xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
                OriginalHudArt,
                StreakArrowArt,
            ));
        };
        let stem = 14. * sx;
        piece([x + (w - stem) * 0.5, y, stem, 7.15 * sy]);
        piece([x + (w - stem) * 0.5, y + 12.5 * sy, stem, 6.65 * sy]);
        let (top, depth) = (y + 19.15 * sy, 17.2 * sy);
        let rows = (depth * 2.).round().max(2.) as i32;
        let step = depth / rows as f32;
        for i in 0..rows {
            let p = (i as f32 + 0.5) / rows as f32;
            let span = (w * (1. - p)).max(0.8);
            piece([
                x + (w - span) * 0.5,
                top + i as f32 * step,
                span,
                step + 0.2,
            ]);
        }
    }

    #[derive(Default)]
    pub struct HudTexts(HashMap<String, (Entity, String)>);

    impl HudTexts {
        pub fn hide_all(&self, commands: &mut Commands) {
            for (entity, _) in self.0.values() {
                commands.entity(*entity).insert(Visibility::Hidden);
            }
        }

        pub fn clear(&mut self, commands: &mut Commands) {
            for (_, (entity, _)) in self.0.drain() {
                commands.entity(entity).despawn();
            }
        }

        /// Shows `value` vertically centred in `r`, reusing the entity for `key`.
        #[allow(clippy::too_many_arguments)]
        pub fn put(
            &mut self,
            commands: &mut Commands,
            key: &str,
            value: impl Into<String>,
            font: &Handle<Font>,
            size: f32,
            tint: Color,
            r: [f32; 4],
            align: Align,
            z: f32,
        ) {
            let value = value.into();
            let (anchor, justify, x) = match align {
                Align::Left => (bevy::sprite::Anchor::CENTER_LEFT, Justify::Left, r[0]),
                Align::Center => (
                    bevy::sprite::Anchor::CENTER,
                    Justify::Center,
                    r[0] + r[2] * 0.5,
                ),
                Align::Right => (
                    bevy::sprite::Anchor::CENTER_RIGHT,
                    Justify::Right,
                    r[0] + r[2],
                ),
            };
            let transform = xy(x, r[1] + r[3] * 0.5, z);
            if let Some((entity, previous)) = self.0.get_mut(key) {
                let mut entity = commands.entity(*entity);
                entity.insert((Visibility::Inherited, transform, TextColor(tint), anchor));
                if *previous != value {
                    *previous = value.clone();
                    entity.insert((Text2d::new(value), TextLayout::justify(justify)));
                }
                return;
            }
            let entity = commands
                .spawn((
                    Text2d::new(value.clone()),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(size),
                        ..default()
                    },
                    TextColor(tint),
                    TextLayout::justify(justify),
                    anchor,
                    transform,
                ))
                .id();
            self.0.insert(key.to_string(), (entity, value));
        }

        /// [`Self::put`] under a Flash GlowFilter of colour `glow`.
        #[allow(clippy::too_many_arguments)]
        pub fn put_glow(
            &mut self,
            commands: &mut Commands,
            key: &str,
            value: impl Into<String>,
            font: &Handle<Font>,
            size: f32,
            tint: Color,
            glow: Color,
            r: [f32; 4],
            align: Align,
            z: f32,
        ) {
            let value = value.into();
            for (index, (dx, dy)) in GLOW.into_iter().enumerate() {
                self.put(
                    commands,
                    &format!("{key}#glow{index}"),
                    value.clone(),
                    font,
                    size,
                    glow,
                    [r[0] + dx, r[1] + dy, r[2], r[3]],
                    align,
                    z - 0.02,
                );
            }
            self.put(commands, key, value, font, size, tint, r, align, z);
        }
    }

    /// Display-list bounds of Hud text field `name` (ui.json), else `fallback`.
    fn field(ui: &OriginalUi, name: &str, fallback: [f32; 4]) -> [f32; 4] {
        ui.screens
            .get("hud")
            .and_then(|screen| screen.nodes.iter().find(|node| node.name == name))
            .map_or(fallback, |node| [node.x, node.y, node.width, node.height])
    }

    /// The first text line of a Flash TextField: 2px gutter, ~1.2em line.
    fn line(field: [f32; 4], size: f32) -> [f32; 4] {
        [field[0] + 2., field[1] + 2., field[2] - 4., size * 1.2]
    }

    /// `hud_bg.bar_*` fill (symbol2057 inside 3576) at `ratio` of its full
    /// 100-unit width (Status.as:557-558, Hud.as:247/252, Unit.as:1140). The
    /// derived bar PNG is one pixel per stage unit, so it is cropped from
    /// the end the parent matrix flips toward.
    fn bar_fill(commands: &mut Commands, ui: &OriginalUi, id: &str, ratio: f32, z: f32) {
        let Some((bar, image)) = ui.bars.get(id) else {
            return;
        };
        let ratio = if ratio.is_finite() {
            ratio.clamp(0., 1.)
        } else {
            0.
        };
        if ratio <= 0. {
            return;
        }
        let (width, height) = (bar.width.ceil(), bar.height.ceil());
        let shown = width * ratio;
        let min = if bar.fill_direction == "right_to_left" {
            width - shown
        } else {
            0.
        };
        commands.spawn((
            Sprite {
                image: image.clone(),
                rect: Some(Rect::new(min, 0., min + shown, height)),
                custom_size: Some(Vec2::new(shown, height)),
                ..default()
            },
            xy(bar.x + min + shown * 0.5, bar.y + height * 0.5, z),
            OriginalHudArt,
        ));
    }

    /// Hud.setScoreBar: the masked rail atlas (hud_feedback.json) for
    /// `scorebar{n}_{team}` at `ratio` of useScore.
    fn score_fill(commands: &mut Commands, ui: &OriginalUi, id: &str, ratio: f32, z: f32) {
        let Some((fill, image)) = ui.score_fills.get(id) else {
            return;
        };
        let frame = (ratio.clamp(0., 1.) * (fill.frames - 1) as f32).round() as u32;
        let left = (frame % fill.columns * fill.cell_width) as f32;
        let top = (frame / fill.columns * fill.cell_height) as f32;
        let [x, y, width, height] = fill.rect;
        commands.spawn((
            Sprite {
                image: image.clone(),
                rect: Some(Rect::new(
                    left,
                    top,
                    left + fill.cell_width as f32,
                    top + fill.cell_height as f32,
                )),
                custom_size: Some(Vec2::new(width, height)),
                ..default()
            },
            xy(x + width * 0.5, y + height * 0.5, z),
            OriginalHudArt,
        ));
    }

    fn streak_ready(p: &sfh_core::Unit) -> bool {
        p.hero.streak.as_deref().is_some_and(|id| !id.is_empty())
            && p.streak_ready()
            && p.streak_ticks == 0
    }

    /// Hud symbol3715 frame 1 (`hud` plate: hud_bg, scorebar rails, the E key).
    fn plate(commands: &mut Commands, ui: &OriginalUi, ready: bool) {
        for (layer, id) in [
            if ready {
                "match_hud_ready"
            } else {
                "match_hud_shadow"
            },
            "match_hud_static",
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(image) = ui.images.get(id) {
                commands.spawn((
                    Sprite {
                        image: image.clone(),
                        custom_size: Some(Vec2::new(800., 600.)),
                        ..default()
                    },
                    xy(400., 300., PLATE_Z + layer as f32 * 0.001),
                    OriginalHudArt,
                ));
            }
        }
    }

    /// Hud frames 9-74 ("start" until the sweep): the full-stage black
    /// morphs 3700/3703/3704/3705 and, fading in over frames 9-11 and out
    /// over 65-68, the brush 227, mc_startmode, txt_starttitle/startdesc.
    /// Tick 0 is frame 9: START_DELAY_TICKS (61) ends on frame 70.
    fn start_sequence(
        commands: &mut Commands,
        ui: &OriginalUi,
        texts: &mut HudTexts,
        game: &Match,
    ) {
        if game.screen != Screen::Game {
            return;
        }
        let start = game.world.config.start_delay_ticks;
        let Some(frame) = (game.world.tick + 70).checked_sub(start) else {
            return;
        };
        let frame = frame as f32;
        let dim = match frame {
            f if f < 9. => return,
            f if f < 13. => 1. + (0.858_823_5 - 1.) * (f - 9.) / 4.,
            f if f < 17. => 0.858_823_5 + (0.749_019_6 - 0.858_823_5) * (f - 13.) / 4.,
            f if f < 69. => 0.749_019_6,
            f if f < 75. => 0.749_019_6 * (1. - (f - 69.) / 6.),
            _ => return,
        };
        // Bevy blends in linear light; keep the source sRGB darkening.
        let linear = 1. - (1. - dim).powf(2.2);
        rect(
            commands,
            [0., 0., 800., 600.],
            Color::BLACK.with_alpha(linear),
            96.5,
        );
        let alpha = match frame {
            f if f < 9.5 => 0.,
            f if f < 10.5 => 0.5,
            f if f < 64.5 => 1.,
            f if f < 68. => 1. - (f - 64.) * 0.25,
            _ => return,
        };
        if alpha <= 0. {
            return;
        }
        let mode = game.world.config.mode;
        piece(
            commands,
            ui,
            "hud_start_brush",
            [275.95, 225.45],
            [1.635_681, 1.],
            Color::WHITE.with_alpha(alpha),
            96.6,
        );
        icon_at(
            commands,
            ui,
            mode.id(),
            [399.6, 191.6],
            4.614_807,
            Color::WHITE.with_alpha(alpha),
            None,
            96.7,
        );
        let glow = Color::BLACK.with_alpha(alpha);
        // txt_starttitle (3702): font 2053 20px #ffcc00 centre; txt_startdesc
        // (3701): font 20 12px white centre; both under a black GlowFilter.
        texts.put_glow(
            commands,
            "hud.start_title",
            mode.name(),
            &ui.font_title,
            20.,
            menu_actor::rgb(0xffcc00).with_alpha(alpha),
            glow,
            line([131., 234.35, 536.95, 25.55], 20.),
            Align::Center,
            96.9,
        );
        texts.put_glow(
            commands,
            "hud.start_desc",
            mode.description(),
            &ui.font_book,
            12.,
            Color::WHITE.with_alpha(alpha),
            glow,
            line([133.5, 261.35, 532.95, 18.4], 12.),
            Align::Center,
            96.9,
        );
    }

    /// Hud.as frames 9-69 are drawn by [`score_panel`], which has the match
    /// tick the fades need; kept for the caller's start hook.
    pub fn match_start(
        _commands: &mut Commands,
        _ui: &OriginalUi,
        _texts: &mut HudTexts,
        _mode: GameMode,
    ) {
    }

    /// The plate, `mc_mode`, `scorebar` (Hud.setScoreBar via MatchSettings
    /// updateScores) and `txt_flags` (Hud.EnterFrame).
    pub fn score_panel(
        commands: &mut Commands,
        ui: &OriginalUi,
        texts: &mut HudTexts,
        game: &Match,
    ) {
        let world = &game.world;
        let p = &world.units[world.controlled_unit];
        let mode = world.config.mode;
        plate(commands, ui, streak_ready(p));
        start_sequence(commands, ui, texts, game);
        icon_at(
            commands,
            ui,
            mode.id(),
            [31.05, 40.4],
            2.689_636,
            Color::WHITE,
            Some(Color::BLACK),
            94.,
        );
        texts.put_glow(
            commands,
            "hud.mode",
            mode.name().to_uppercase(),
            &ui.font_black,
            12.,
            Color::WHITE,
            Color::BLACK,
            line(
                field(ui, "scorebar.modetxt", [47.85, -1.05, 148.15, 22.45]),
                12.,
            ),
            Align::Left,
            96.,
        );
        // MatchSettings.as:441-450: team modes always rail team 1 (the
        // player's, port team 0) against team 2. The free-for-all branch
        // (:400-418) rails the player against the best other unit, with
        // their own Unit.team (source 0 in FFA, port team + 1 in One Man Army).
        let ((own, own_team), (other, other_team)) = if mode.is_team() {
            (
                (world.team_score(p.team), 1),
                (world.team_score(1 - p.team), 2),
            )
        } else {
            let source_team = |unit: &sfh_core::Unit| {
                if mode == GameMode::OneManArmy {
                    unit.team as u32 + 1
                } else {
                    0
                }
            };
            let best = world
                .units
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != world.controlled_unit)
                .map(|(_, unit)| unit)
                .max_by_key(|unit| unit.score);
            (
                (p.score, source_team(p)),
                best.map_or((0, 0), |unit| (unit.score, source_team(unit))),
            )
        };
        let limit = world.config.score_limit.max(1) as f32;
        score_fill(
            commands,
            ui,
            &format!("scorebar1_{}", own_team.min(2)),
            own as f32 / limit,
            90.,
        );
        score_fill(
            commands,
            ui,
            &format!("scorebar2_{}", other_team.min(2)),
            other as f32 / limit,
            90.,
        );
        for (key, name, value, fallback) in [
            (
                "hud.score0",
                "scorebar.scoretxt1",
                format!("> {own}"),
                [52.25, 19.1, 37.3, 18.75],
            ),
            (
                "hud.score1",
                "scorebar.scoretxt2",
                other.to_string(),
                [51.85, 40.95, 38.3, 18.75],
            ),
        ] {
            texts.put_glow(
                commands,
                key,
                value,
                &ui.font_black,
                12.,
                Color::WHITE,
                Color::BLACK,
                line(field(ui, name, fallback), 12.),
                Align::Right,
                96.,
            );
        }
        // Hud.as:349-393: txt_flags (font 3602, 10px, white, centred).
        let flags = match mode {
            GameMode::Domination => {
                let count = world
                    .holdpoints
                    .iter()
                    .filter(|point| point.owner == Some(p.team))
                    .count();
                format!(
                    "{count} point{} per 3 sec",
                    if count == 1 { "" } else { "s" }
                )
            }
            GameMode::CaptureTheFlag
                if world
                    .flags
                    .iter()
                    .any(|flag| flag.team == p.team && flag.carrier.is_some()) =>
            {
                "Your flag is taken!".into()
            }
            _ => String::new(),
        };
        if !flags.is_empty() {
            texts.put(
                commands,
                "hud.objective",
                flags,
                &ui.font,
                10.,
                Color::WHITE,
                line(field(ui, "txt_flags", [10., 110., 133., 16.]), 10.),
                Align::Center,
                96.,
            );
        }
    }

    /// Bottom-left: mc_class, txt_classname, txt_level (Game.as:160-161),
    /// bar_ar/bar_hp with txt_ar/txt_hp (Status.as:555-558).
    pub fn hero_card(
        commands: &mut Commands,
        ui: &OriginalUi,
        texts: &mut HudTexts,
        p: &sfh_core::Unit,
    ) {
        icon_at(
            commands,
            ui,
            p.hero.class.id(),
            [44.5, 560.9],
            4.076_904,
            Color::WHITE,
            Some(Color::BLACK),
            94.,
        );
        texts.put_glow(
            commands,
            "hud.class",
            p.hero.class.name().to_uppercase(),
            &ui.font_black,
            10.,
            Color::WHITE,
            Color::BLACK,
            line(field(ui, "txt_classname", [75.3, 521.05, 110.6, 16.3]), 10.),
            Align::Left,
            96.,
        );
        texts.put_glow(
            commands,
            "hud.level",
            format!("LVL: {}", p.hero.level),
            &ui.font_black,
            12.,
            Color::BLACK,
            Color::WHITE.with_alpha(0.5),
            line(field(ui, "txt_level", [75., 580., 110.75, 18.75]), 12.),
            Align::Left,
            96.,
        );
        bar_fill(commands, ui, "hp", (p.hp / p.hp_max.max(1.)) as f32, 90.);
        let armor = if p.armor_max > 0. {
            (p.armor / p.armor_max) as f32
        } else {
            0.
        };
        bar_fill(commands, ui, "ar", armor, 90.);
        texts.put_glow(
            commands,
            "hud.ar",
            p.armor.max(0.).ceil().to_string(),
            &ui.font_book,
            13.,
            Color::BLACK,
            Color::WHITE,
            line(field(ui, "txt_ar", [90.65, 539.3, 51.4, 19.6]), 13.),
            Align::Left,
            96.,
        );
        texts.put_glow(
            commands,
            "hud.hp",
            p.hp.max(0.).ceil().to_string(),
            &ui.font_black,
            15.,
            Color::BLACK,
            Color::WHITE,
            line(field(ui, "txt_hp", [91.7, 560.2, 87.3, 22.45]), 15.),
            Align::Left,
            96.,
        );
    }

    /// Bottom-right: mc_streak, bar_streak (Unit.as:1140), bar_ammo with
    /// txt_ammo/txt_spare (Hud.setAmmoCount), txt_curgun (Hud.setGuns) and
    /// the ready state (Unit.startKillstreak/useKillstreak).
    pub fn weapon_card(
        commands: &mut Commands,
        ui: &OriginalUi,
        texts: &mut HudTexts,
        p: &sfh_core::Unit,
        tick: u64,
    ) {
        let streak_id = p.hero.streak.as_deref().unwrap_or("");
        let ready = streak_ready(p);
        piece(
            commands,
            ui,
            &format!("match_streak_{streak_id}"),
            [0., 0.],
            [1., 1.],
            Color::WHITE,
            94.,
        );
        if ready {
            // Hud mc_streakarrow at (756.9, 501.8), DownArrow timeline at 30 Hz.
            let dy = DOWN_ARROW_Y[(tick % 16) as usize] - DOWN_ARROW_Y[0];
            if let Some(arrow) = piece(
                commands,
                ui,
                "hud_streakarrow",
                [756.9, 501.8 + dy],
                [1., 1.],
                Color::WHITE,
                95.,
            ) {
                commands.entity(arrow).insert(StreakArrowArt);
            } else {
                streak_arrow(
                    commands,
                    [741.4, 465.45 + dy, 31., 36.85],
                    menu_actor::rgb(0xffcc00).with_alpha(0.5),
                    95.,
                );
            }
        }
        let charge = if ready {
            1.
        } else if p.streak_ticks > 0 {
            1.
        } else if streak_id.is_empty() {
            0.
        } else {
            (p.streak_charge / sfh_core::streak_cost(streak_id).unwrap_or(1.)) as f32
        };
        bar_fill(commands, ui, "streak", charge, 90.);
        let melee = p.loadout[p.weapon_slot].is_melee();
        let stats = p.gun_stats();
        let ammo_ratio = if melee || stats.no_clip {
            1.
        } else {
            p.ammo as f32 / stats.capacity.max(1) as f32
        };
        bar_fill(commands, ui, "ammo", ammo_ratio, 90.);
        let gun = weapon_presentation::name(
            p.loadout[p.weapon_slot].name(),
            if p.weapon_slot == 0 {
                p.hero.primary_rarity
            } else {
                p.hero.secondary_rarity
            },
        );
        texts.put(
            commands,
            "hud.gun",
            gun,
            &ui.font_book,
            12.,
            Color::WHITE,
            line(field(ui, "txt_curgun", [574.3, 562.8, 140.1, 18.4]), 12.),
            Align::Right,
            96.,
        );
        let (ammo, spare) = super::super::hud_ammo_text(p);
        texts.put(
            commands,
            "hud.ammo",
            ammo,
            &ui.font_book,
            13.,
            Color::BLACK,
            line(field(ui, "txt_ammo", [590.6, 539.1, 82.4, 22.45]), 13.),
            Align::Right,
            96.,
        );
        texts.put(
            commands,
            "hud.spare",
            spare,
            &ui.font_black,
            15.,
            Color::BLACK,
            line(field(ui, "txt_spare", [673.8, 536.65, 67.1, 24.9]), 15.),
            Align::Left,
            96.,
        );
        let streak_text = if p.streak_ticks > 0 {
            "In Progress!".to_string()
        } else if ready {
            format!("{} ready!", ui.perk_name(streak_id))
        } else {
            String::new()
        };
        if !streak_text.is_empty() {
            let ident = if p.streak_ticks > 0 {
                "match_streak_text_active".into()
            } else {
                format!("match_streak_text_{streak_id}")
            };
            if piece(commands, ui, &ident, [0., 0.], [1., 1.], Color::WHITE, 96.).is_none() {
                texts.put_glow(
                    commands,
                    "hud.streak",
                    streak_text,
                    &ui.font_black,
                    10.,
                    menu_actor::rgb(0xffcc00),
                    menu_actor::rgb(0xff9900).with_alpha(0.45),
                    line(
                        field(ui, "txt_streakready", [612.25, 504.45, 167., 16.3]),
                        10.,
                    ),
                    Align::Right,
                    96.,
                );
            }
        }
    }

    /// Hud.createHeads/EnterFrame: head0..4 (symbol2076 at x 275.6 + i*60.45,
    /// y 558.15) while the player is dead or spectating, plus bt_select.
    /// Hit rects in `main.rs` keep x 276 + i*60.45, y 535..583.
    pub fn squad(
        commands: &mut Commands,
        ui: &OriginalUi,
        content: &Content,
        actors: Option<&gameplay_actor::GameplayActors>,
        _texts: &mut HudTexts,
        game: &Match,
        postprocess: bool,
    ) {
        if game.spectate.is_some() {
            // Hud.as:403: bt_select (3616) while a squad mate is previewed.
            if piece(
                commands,
                ui,
                "hud_select",
                [312.75, 492.9],
                [1., 1.],
                Color::WHITE,
                95.,
            )
            .is_none()
            {
                rect(
                    commands,
                    [312.75, 492.9, 162., 29.],
                    palette::ACCENT_DIM,
                    95.,
                );
            }
        }
        for (index, unit) in game
            .world
            .units
            .iter()
            .take(game.hero_ids.len())
            .enumerate()
        {
            // Hud3715 keeps the fifth anchor 0.15px beyond the repeated gap.
            let [cx, cy] = [[275.6, 336.05, 396.5, 456.95, 517.55][index.min(4)], 558.15];
            let active = Some(index) == game.spectate
                || game.spectate.is_none() && index == game.world.controlled_unit;
            if postprocess {
                // The source card is composited over the actual arena in
                // encoded sRGB; ordinary sprite blending uses linear light.
                continue;
            }
            // Tile frame ceil(status/100): shapes 2059/2072/2073/2074, a
            // 39.9 x 39.85 square at 30% of red/#ff8c00/#ffee00/green.
            let frame = unit.hero.status.div_ceil(100).clamp(1, 4);
            let fill = [0xff0000, 0xff8c00, 0xffee00, 0x00ff00][frame as usize - 1];
            let tile = [cx - 19.95, cy - 19.9, 39.9, 39.85];
            let source_portrait = ui
                .menu_actors
                .as_ref()
                .is_some_and(|art| art.hud_roster(commands, &unit.hero, [cx, cy]));
            if !source_portrait {
                rect(
                    commands,
                    tile,
                    menu_actor::rgb(fill).with_alpha(76. / 255.),
                    89.,
                );
                // Hud.as:221 draws the hero's own head (Stats_Classes.setSkin), masked
                // by the 38.9 px square 2060. The world actor composes it from
                // head + face + hair layers (gameplay_actor), so reuse those.
                let head = [cx - 18.5, cy - 19.4, 37., 37.];
                let head_index = unit.hero.head_frame + unit.hero.color.saturating_sub(1);
                let layers = actors
                    .map(|actors| actors.head_tile(&unit.hero, head, 90.))
                    .unwrap_or_default();
                if !layers.is_empty() {
                    for (sprite, transform) in layers {
                        commands.spawn((sprite, transform, OriginalHudArt));
                    }
                } else if let Some(image) = content.heads.get(&head_index) {
                    const ZOOM: f32 = 1.1;
                    commands.spawn((
                        Sprite {
                            image: image.clone(),
                            custom_size: Some(Vec2::splat(128. * ZOOM)),
                            ..default()
                        },
                        xy(
                            head[0] + head[2] * 0.5,
                            head[1] + head[3] * 0.5 + 10. * ZOOM,
                            90.,
                        ),
                        OriginalHudArt,
                    ));
                } else {
                    badge(
                        commands,
                        ui,
                        unit.hero.class.id(),
                        [cx - 16., cy - 18., 32., 30.],
                        1.,
                        94.,
                    );
                }
            }
            // head.mc_class: 1.257 scale at (-11.2, 11.35), black GlowFilter.
            icon_at(
                commands,
                ui,
                unit.hero.class.id(),
                [cx - 11.2, cy + 11.35],
                1.256_775,
                Color::WHITE,
                Some(Color::BLACK),
                92.,
            );
            if active {
                // Source2069 contains a masked radial yellow burst, rather
                // than the two flat-colour outlines previously used here.
                if let Some(image) = ui.images.get("hero_selected_tile") {
                    commands.spawn((
                        Sprite {
                            image: image.clone(),
                            custom_size: Some(Vec2::splat(40.)),
                            ..default()
                        },
                        xy(cx, cy, 93.),
                        OriginalHudArt,
                    ));
                }
            }
        }
    }

    /// Hud.setMsg: mc_speak (250, 14.75) settled on its "open" end frame 16:
    /// bubble 3618 at y +20, txt_name (font 23, 13px, white, centre, black
    /// glow) and txt_desc (font 3620, 12px, black). The speaker's head is a
    /// class glyph here: the actor layers are not passed to this hook.
    pub fn speech(
        commands: &mut Commands,
        ui: &OriginalUi,
        texts: &mut HudTexts,
        unit: &sfh_core::Unit,
        text: &str,
    ) {
        let [x, y] = [250., 14.75];
        if piece(
            commands,
            ui,
            "hud_speak_bubble",
            [x, y + 20.],
            [1., 1.],
            Color::WHITE,
            97.,
        )
        .is_none()
        {
            rect(
                commands,
                [x, y + 14., 317., 76.],
                Color::WHITE.with_alpha(0.5),
                97.,
            );
        }
        badge(
            commands,
            ui,
            unit.hero.class.id(),
            [x + 16., y + 30., 52., 46.],
            1.,
            98.,
        );
        texts.put_glow(
            commands,
            "hud.speech_name",
            unit.hero.name.to_uppercase(),
            &ui.font_black,
            13.,
            Color::WHITE,
            Color::BLACK,
            line([x + 86.8, y + 12.25, 214.65, 19.95], 13.),
            Align::Center,
            99.,
        );
        texts.put(
            commands,
            "hud.speech_text",
            super::super::ui_theme::wrap(text, 26),
            &ui.font,
            12.,
            Color::BLACK,
            [x + 88.8, y + 39.65, 210.65, 44.],
            Align::Left,
            99.,
        );
    }
}

pub fn draw(
    mut commands: Commands,
    ui: Res<OriginalUi>,
    game: Res<Match>,
    mut tutorial: Local<Option<(Entity, &'static str)>>,
    mut labels: Local<HashMap<usize, UnitLabelCache>>,
    mut sprites: Query<&mut Sprite, With<GameplayUiArt>>,
    mut text_colors: Query<&mut TextColor>,
) {
    if !game.arena_visible() || game.paused {
        if let Some((entity, _)) = tutorial.take() {
            commands.entity(entity).despawn();
        }
        for (_, label) in labels.drain() {
            for (entity, ..) in label.parts {
                commands.entity(entity).despawn();
            }
        }
        return;
    }
    for label in labels.values() {
        for (entity, ..) in &label.parts {
            commands.entity(*entity).insert(Visibility::Hidden);
        }
    }
    let Some(player) = game.world.units.get(game.world.controlled_unit) else {
        return;
    };
    for (index, unit) in game.world.units.iter().enumerate() {
        // symbol2040 keeps the name tag beside Unit.MC inside the Unit clip:
        // an enemy cloak fades it with the clip, an ally/own cloak does not.
        let fade = cloak_alpha(&game.world, index).1;
        if unit.dead || fade <= 0. {
            continue;
        }
        let x = (unit.pos.x - game.camera.x) as f32;
        let y = (unit.pos.y - game.camera.y) as f32;
        if !(-100.0..900.0).contains(&x) || !(-20.0..720.0).contains(&y) {
            continue;
        }
        let tint =
            if game.world.config.mode.is_team() || game.world.config.mode == GameMode::OneManArmy {
                if unit.team == 0 {
                    color(0., 1., 1.)
                } else {
                    color(1., 0.6, 0.)
                }
            } else if index == game.world.controlled_unit {
                color(1., 0.8, 0.)
            } else {
                Color::WHITE
            }
            .with_alpha(0.7);
        let identity = format!(
            "{}:{}:{}:{tint:?}",
            unit.hero.class.id(),
            unit.hero.name,
            unit.hero.level
        );
        if labels
            .get(&index)
            .is_some_and(|label| label.identity != identity)
        {
            for (entity, ..) in labels.remove(&index).unwrap().parts {
                commands.entity(entity).despawn();
            }
        }
        if let Some(label) = labels.get_mut(&index) {
            for (entity, dx, dy, z) in &label.parts {
                commands
                    .entity(*entity)
                    .insert((xy(x + dx, y + dy, *z), Visibility::Inherited));
            }
            if label.alpha != fade {
                for (entity, base, text) in &label.paints {
                    let faded = base.with_alpha(base.alpha() * fade);
                    if *text {
                        if let Ok(mut paint) = text_colors.get_mut(*entity) {
                            paint.0 = faded;
                        }
                    } else if let Ok(mut sprite) = sprites.get_mut(*entity) {
                        sprite.color = faded;
                    }
                }
                label.alpha = fade;
            }
            continue;
        }
        let mut label = UnitLabelCache {
            identity,
            parts: Vec::new(),
            paints: Vec::new(),
            alpha: fade,
        };
        let faded = |base: Color| base.with_alpha(base.alpha() * fade);
        if let Some(icon) = ui.badges.get(unit.hero.class.id()) {
            // Unit.icon2 is the original untinted backing of Unit.icon.
            for (dx, dy, tint, z) in [
                (-34.6, -88.45, color(0.2, 0.2, 0.2), 32.),
                (-34.7, -88.55, tint, 33.),
            ] {
                let entity = commands
                    .spawn((
                        Sprite {
                            image: icon.clone(),
                            color: faded(tint),
                            custom_size: Some(Vec2::from_array(
                                ui.badge_geometry
                                    .get(unit.hero.class.id())
                                    .map(|geometry| geometry.0)
                                    .unwrap_or([12.; 2]),
                            )),
                            ..default()
                        },
                        xy(x + dx, y + dy, z),
                        GameplayUiArt,
                    ))
                    .id();
                label.parts.push((entity, dx, dy, z));
                label.paints.push((entity, tint, false));
            }
        }
        // Textfield bounds are y[-2,11.6]; retain the source 2px text inset.
        // symbol2040: the level digits end 8px before the name, so one-digit
        // levels sit next to the name rather than next to the icon.
        for (value, dx, anchor) in [
            (
                unit.hero.name.clone(),
                -9.,
                bevy::sprite::Anchor::CENTER_LEFT,
            ),
            (
                unit.hero.level.to_string(),
                -17.,
                bevy::sprite::Anchor::CENTER_RIGHT,
            ),
        ] {
            let font = TextFont {
                font: ui.font.clone().into(),
                font_size: FontSize::Px(8.),
                ..default()
            };
            let entity = commands
                .spawn((
                    Text2d::new(value.clone()),
                    font.clone(),
                    TextColor(faded(tint)),
                    anchor,
                    TextLayout::justify(Justify::Left),
                    xy(x + dx, y - 91.2, 34.),
                    GameplayUiArt,
                ))
                .id();
            // Unit symbol2040 gives both identity fields a black glow. A
            // Text2dShadow is extracted at the glyphs' own depth, so its draw
            // order flips between frames; use a child one step behind instead.
            let shadow = commands
                .spawn((
                    Text2d::new(value),
                    font,
                    TextColor(faded(Color::BLACK)),
                    anchor,
                    TextLayout::justify(Justify::Left),
                    Transform::from_xyz(0.8, -0.8, -0.01),
                    UnitLabelShadow,
                ))
                .id();
            commands.entity(entity).add_child(shadow);
            label.parts.push((entity, dx, -91.2, 34.));
            label.paints.push((entity, tint, true));
            label.paints.push((shadow, Color::BLACK, true));
        }
        labels.insert(index, label);
    }
    // Game.as tut1/tut2 frames; the source shows them on every replay.
    let tutorial_id = game
        .tutorial
        .and_then(|(_, _, frame)| frame)
        .filter(|_| !player.dead && !game.world.finished);
    if tutorial.as_ref().map(|(_, id)| *id) != tutorial_id {
        if let Some((entity, _)) = tutorial.take() {
            commands.entity(entity).despawn();
        }
        if let Some((id, image)) =
            tutorial_id.and_then(|id| ui.images.get(id).map(|image| (id, image)))
        {
            let entity = commands
                .spawn((
                    Sprite {
                        image: image.clone(),
                        custom_size: Some(Vec2::new(800., 600.)),
                        ..default()
                    },
                    xy(400., 300., 88.),
                    GameplayUiArt,
                    GameplayTutorialArt,
                ))
                .id();
            *tutorial = Some((entity, id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Visible (non-shadow) name tags as `name -> text alpha`.
    fn shown_tags(app: &mut App) -> HashMap<String, f32> {
        // The glow shadow is a child with its own inherited Visibility; only
        // the label entity carries the show/hide state.
        let mut query = app
            .world_mut()
            .query_filtered::<(&Text2d, &Visibility, &TextColor), Without<super::UnitLabelShadow>>(
            );
        query
            .iter(app.world())
            .filter(|(_, visibility, _)| **visibility != Visibility::Hidden)
            .map(|(text, _, paint)| (text.0.clone(), paint.0.alpha()))
            .collect()
    }

    /// Overhead HP bar pieces drawn for a unit standing at screen `x`.
    fn bar_pieces(app: &mut App, x: f32) -> usize {
        let mut query = app
            .world_mut()
            .query_filtered::<&Transform, With<super::HealthBarArt>>();
        // draw_health_bars: left = x - 9, bars are at most ~40px wide.
        query
            .iter(app.world())
            .filter(|t| (x - 410.0..x - 360.).contains(&t.translation.x))
            .count()
    }

    #[test]
    fn ninja_stealth_fades_enemy_overhead_but_keeps_own_and_ally_tags() {
        use sfh_core::{ClassId, GameMode, HeroConfig, Input};
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let xs = [150., 350., 550.];
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.camera = Point::default();
            let world = &mut game.world;
            assert_eq!(world.config.mode, GameMode::TeamDeathmatch);
            assert_eq!(world.controlled_unit, 0);
            assert_eq!(world.units[1].team, world.units[0].team);
            assert_ne!(world.units[2].team, world.units[0].team);
            for (index, name) in ["SelfNinja", "AllyNinja", "EnemyNinja"]
                .into_iter()
                .enumerate()
            {
                // Real class path: nin's first trait is "stealth", and
                // Status.reset (Status.as:164-166) spawns it at sInvis = 1.
                let mut hero = HeroConfig::for_class(ClassId::Ninja);
                hero.name = name.into();
                world.units[index].configure_hero(hero);
                assert!(world.units[index].hero.has("stealth"));
                assert_eq!(world.units[index].status.invisibility, 1.);
                world.units[index].pos = Point::new(xs[index] as f64, 300.);
            }
            world.units[3].pos = Point::new(760., 300.);
        }
        let draw = app.world_mut().register_system(super::draw);
        let bars = app.world_mut().register_system(super::draw_health_bars);
        app.world_mut().run_system(draw).unwrap();
        app.world_mut().run_system(bars).unwrap();
        let tags = shown_tags(&mut app);
        // Status.as:936-939: focused / source team 1 fade only Unit.MC.
        assert_eq!(
            tags.get("SelfNinja"),
            Some(&0.7),
            "own tag stays at its 0.7 alpha"
        );
        assert_eq!(
            tags.get("AllyNinja"),
            Some(&0.7),
            "ally tag stays at its 0.7 alpha"
        );
        // Status.as:942: other units fade the whole Unit clip, tag and mc_hp included.
        assert!(
            !tags.contains_key("EnemyNinja"),
            "cloaked enemy tag is hidden"
        );
        assert!(bar_pieces(&mut app, xs[0]) > 0, "own HP bar stays");
        assert!(bar_pieces(&mut app, xs[1]) > 0, "ally HP bar stays");
        assert_eq!(
            bar_pieces(&mut app, xs[2]),
            0,
            "cloaked enemy HP bar is hidden"
        );
        {
            let game = app.world().resource::<Match>();
            assert_eq!(super::cloak_alpha(&game.world, 0), (1. - 0.8, 1.));
            assert_eq!(super::cloak_alpha(&game.world, 1), (1. - 0.8, 1.));
            assert_eq!(super::cloak_alpha(&game.world, 2), (0., 0.));
        }

        // One real tick: stealthDelay (60 after reset) fades sInvis by 0.05,
        // and the enemy tag/bar come back at the matching clip alpha.
        app.world_mut()
            .resource_mut::<Match>()
            .world
            .step(Input::default());
        let invisibility = app.world().resource::<Match>().world.units[2]
            .status
            .invisibility;
        assert!(
            (0.9..1.).contains(&invisibility),
            "invisibility {invisibility}"
        );
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            for (index, x) in xs.into_iter().enumerate() {
                game.world.units[index].pos = Point::new(x as f64, 300.);
            }
        }
        app.world_mut().run_system(draw).unwrap();
        app.world_mut().run_system(bars).unwrap();
        let tags = shown_tags(&mut app);
        let expected = 0.7 * (1. - invisibility as f32);
        let enemy = *tags.get("EnemyNinja").expect("fading enemy tag is drawn");
        assert!((enemy - expected).abs() < 1e-4, "{enemy} vs {expected}");
        assert!(bar_pieces(&mut app, xs[2]) > 0);

        // Free-for-all: everyone is source team 0, so only the focused unit
        // keeps its overhead while cloaked (port team parity is irrelevant).
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.world.config.mode = GameMode::Deathmatch;
            game.world.units[1].reset_status();
            assert_eq!(game.world.units[1].status.invisibility, 1.);
            assert_eq!(super::cloak_alpha(&game.world, 1), (0., 0.));
        }
        app.world_mut().run_system(draw).unwrap();
        app.world_mut().run_system(bars).unwrap();
        let tags = shown_tags(&mut app);
        assert!(tags.contains_key("SelfNinja"));
        assert!(
            !tags.contains_key("AllyNinja"),
            "FFA opponent tag is hidden"
        );
        assert_eq!(
            bar_pieces(&mut app, xs[1]),
            0,
            "FFA opponent HP bar is hidden"
        );
    }

    #[test]
    fn ready_killstreaks_raise_the_source_down_arrow() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let set_charge = |app: &mut App, charge: f64| {
            let mut game = app.world_mut().resource_mut::<Match>();
            let unit = &mut game.world.units[0];
            unit.hero.streak = Some("smoke".into());
            unit.streak_ticks = 0;
            unit.streak_charge = charge;
        };
        let hud = app.world_mut().register_system(super::super::hud);
        let arrows = |app: &mut App| {
            let mut query = app
                .world_mut()
                .query_filtered::<(), With<super::StreakArrowArt>>();
            query.iter(app.world()).count()
        };
        set_charge(&mut app, 0.);
        app.world_mut().run_system(hud).unwrap();
        assert_eq!(arrows(&mut app), 0, "no arrow while the streak charges");
        set_charge(&mut app, 10.);
        app.world_mut().run_system(hud).unwrap();
        assert!(
            arrows(&mut app) >= 1,
            "the ready arrow is drawn above the badge"
        );
    }

    /// Visible HUD texts (glow copies included) with their colours.
    fn hud_texts(app: &mut App) -> Vec<(String, Color)> {
        let mut query = app
            .world_mut()
            .query::<(&Text2d, &Visibility, &TextColor)>();
        query
            .iter(app.world())
            .filter(|(_, visibility, _)| **visibility != Visibility::Hidden)
            .map(|(text, _, paint)| (text.0.clone(), paint.0))
            .collect()
    }

    #[test]
    fn hud_draws_the_source_plate_bars_and_text_fields() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let (class, hp_max) = {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.world.tick = game.world.config.start_delay_ticks + 200;
            let controlled = game.world.controlled_unit;
            let unit = &mut game.world.units[controlled];
            unit.hero.level = 7;
            unit.hp = unit.hp_max * 0.5;
            (unit.hero.class.name().to_uppercase(), unit.hp_max)
        };
        let hud = app.world_mut().register_system(super::super::hud);
        app.world_mut().run_system(hud).unwrap();
        let (plate, hp_bar, hp_width) = {
            let ui = app.world().resource::<OriginalUi>();
            let (bar, image) = ui.bars.get("hp").expect("hud_bg.bar_hp art");
            (
                ui.images
                    .get("match_hud_static")
                    .cloned()
                    .expect("Hud static layer"),
                image.clone(),
                bar.width.ceil(),
            )
        };
        let mut sprites = app.world_mut().query::<&Sprite>();
        let drawn: Vec<_> = sprites.iter(app.world()).cloned().collect();
        // Hud symbol3715 frame 1 covers the 800 x 600 stage at full colour.
        assert!(drawn.iter().any(|sprite| sprite.image == plate
            && sprite.color == Color::WHITE
            && sprite.custom_size == Some(Vec2::new(800., 600.))));
        // Status.as:558: bar_hp.bar.width = hpCur / hpMax * 100 (half here).
        let hp = drawn
            .iter()
            .find(|sprite| sprite.image == hp_bar)
            .expect("hp fill");
        let width = hp.custom_size.unwrap().x;
        assert!(
            (width - hp_width * 0.5).abs() < 0.01,
            "hp fill {width} of {hp_width}"
        );
        let texts = hud_texts(&mut app);
        // Game.as:160-161 and Status.as:556: source strings, not themed labels.
        let shown = |text: &str, paint: Color| {
            texts
                .iter()
                .any(|entry| entry.0 == text && entry.1 == paint)
        };
        assert!(
            shown("LVL: 7", Color::BLACK),
            "txt_level is black under a white glow"
        );
        assert!(
            shown(&class, Color::WHITE),
            "txt_classname is white under a black glow"
        );
        assert!(shown(&(hp_max * 0.5).ceil().to_string(), Color::BLACK));
        assert!(
            !texts
                .iter()
                .any(|(text, _)| text == "HP" || text == "SCORE")
        );
    }

    #[test]
    fn start_sequence_follows_hud_frames_9_to_74() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let hud = app.world_mut().register_system(super::super::hud);
        let title = app
            .world()
            .resource::<Match>()
            .world
            .config
            .mode
            .name()
            .to_string();
        let title_alpha = |app: &mut App, tick: u64| {
            app.world_mut().resource_mut::<Match>().world.tick = tick;
            app.world_mut().run_system(hud).unwrap();
            hud_texts(app)
                .into_iter()
                .filter(|(text, paint)| *text == title && paint.to_srgba().red > 0.5)
                .map(|(_, paint)| paint.alpha())
                .fold(0., f32::max)
        };
        // main.rs START_DELAY_TICKS: tick 0 is Hud frame 9, frame 70 starts.
        app.world_mut()
            .resource_mut::<Match>()
            .world
            .config
            .start_delay_ticks = 61;
        // Frame 9 is transparent, frame 10 half, frames 11-64 opaque, 68 gone.
        assert_eq!(title_alpha(&mut app, 0), 0.);
        assert_eq!(title_alpha(&mut app, 1), 0.5);
        assert_eq!(title_alpha(&mut app, 30), 1.);
        assert_eq!(title_alpha(&mut app, 59), 0.);
        assert_eq!(title_alpha(&mut app, 200), 0.);
    }

    #[test]
    fn living_units_show_actual_names_and_levels_with_source_contrast() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.world.units[0].hero.name = "Wesley".into();
            game.world.units[0].hero.level = 12;
            game.world.units[0].pos = Point::new(400., 300.);
            game.camera = Point::default();
        }
        let draw = app.world_mut().register_system(super::draw);
        app.world_mut().run_system(draw).unwrap();
        let mut names = app
            .world_mut()
            .query_filtered::<(Entity, &Text2d, &Visibility, &Children), Without<super::UnitLabelShadow>>();
        let (entity, children) = names
            .iter(app.world())
            .find(|(_, text, visibility, _)| {
                text.0 == "Wesley" && **visibility != Visibility::Hidden
            })
            .map(|(entity, _, _, children)| (entity, children.to_vec()))
            .unwrap();
        // The black glow is a child drawn strictly behind the name.
        let shadow = children
            .iter()
            .find(|child| app.world().get::<super::UnitLabelShadow>(**child).is_some())
            .copied()
            .unwrap();
        assert_eq!(app.world().get::<Text2d>(shadow).unwrap().0, "Wesley");
        assert!(app.world().get::<Transform>(shadow).unwrap().translation.z < 0.);
        assert!(
            names
                .iter(app.world())
                .any(|(_, text, _, _)| text.0 == "12")
        );
        app.world_mut().resource_mut::<Match>().world.units[0].dead = true;
        app.world_mut().run_system(draw).unwrap();
        assert_eq!(
            *app.world().get::<Visibility>(entity).unwrap(),
            Visibility::Hidden
        );
        app.world_mut().resource_mut::<Match>().world.units[0].dead = false;
        app.world_mut().run_system(draw).unwrap();
        assert_ne!(
            *app.world().get::<Visibility>(entity).unwrap(),
            Visibility::Hidden
        );
    }

    #[test]
    fn moving_unit_labels_keep_entities_and_update_positions() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let draw = app.world_mut().register_system(super::draw);
        app.world_mut().run_system(draw).unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<(Entity, &Transform), With<GameplayUiArt>>();
        let before: HashMap<_, _> = query.iter(app.world()).map(|(e, t)| (e, *t)).collect();
        assert!(!before.is_empty());
        app.world_mut().resource_mut::<Match>().camera.x += 3.;
        app.world_mut().run_system(draw).unwrap();
        let after: HashMap<_, _> = query.iter(app.world()).map(|(e, t)| (e, *t)).collect();
        assert_eq!(before.len(), after.len());
        for (entity, transform) in before {
            let after = after.get(&entity).expect("moving label keeps its entity");
            assert!((after.translation.x - transform.translation.x + 3.).abs() < 0.001);
        }
    }

    #[test]
    fn hud_squad_keeps_source_global_respawn_without_added_slot_numbers() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let hud = app.world_mut().register_system(super::super::hud);
        let shown = |app: &mut App, needle: &str| {
            let mut query = app.world_mut().query::<(&Text2d, &Visibility)>();
            query
                .iter(app.world())
                .any(|(text, visibility)| text.0 == needle && *visibility != Visibility::Hidden)
        };
        app.world_mut().run_system(hud).unwrap();
        assert!(!shown(&mut app, "1"));
        let squad = {
            let mut game = app.world_mut().resource_mut::<Match>();
            let controlled = game.world.controlled_unit;
            game.world.units[controlled].dead = true;
            game.world.units[controlled].respawn_ticks = 75;
            game.hero_ids.len().min(game.world.units.len())
        };
        app.world_mut().run_system(hud).unwrap();
        if squad > 0 {
            assert!(!shown(&mut app, "1"));
            assert!(!shown(&mut app, "2"));
            assert!(!shown(&mut app, "3s"));
        }
        assert!(shown(&mut app, "RESPAWN IN 3"));
    }

    #[test]
    fn hud_squad_heads_use_the_hero_head_art_while_dead() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let hud = app.world_mut().register_system(super::super::hud);
        // The fixture ships no head textures, so stand one in: the slot must
        // draw that texture instead of the class badge.
        let (hero, units) = {
            let mut game = app.world_mut().resource_mut::<Match>();
            let controlled = game.world.controlled_unit;
            game.world.units[controlled].dead = true;
            (
                game.world.units[controlled].hero.clone(),
                game.hero_ids.len(),
            )
        };
        let (layers, stub) = {
            let layers: Vec<Handle<Image>> = {
                match app.world().get_resource::<gameplay_actor::GameplayActors>() {
                    Some(actors) => actors
                        .head_tile(&hero, [0., 0., 34., 34.], 90.)
                        .into_iter()
                        .map(|(sprite, _)| sprite.image)
                        .collect(),
                    None => Vec::new(),
                }
            };
            let mut content = app.world_mut().resource_mut::<Content>();
            let stub = content.body.clone();
            content
                .heads
                .insert(hero.head_frame + hero.color.saturating_sub(1), stub.clone());
            (layers, stub)
        };
        assert!(units > 0);
        app.world_mut().run_system(hud).unwrap();
        if app.world().resource::<OriginalUi>().menu_actors.is_some() {
            let mut portraits = app
                .world_mut()
                .query_filtered::<(&Sprite, &Transform), With<OriginalHudArt>>();
            let centers: Vec<_> = portraits
                .iter(app.world())
                .filter(|(sprite, transform)| {
                    sprite.custom_size == Some(Vec2::splat(40.))
                        && (transform.translation.z - 90.).abs() < 0.001
                        && (transform.translation.y - (300. - 558.15)).abs() < 0.001
                })
                .map(|(_, transform)| transform.translation.x + 400.)
                .collect();
            assert_eq!(centers.len(), units.min(5));
            for (actual, expected) in centers.iter().zip([275.6, 336.05, 396.5, 456.95, 517.55]) {
                assert!((actual - expected).abs() < 0.001);
            }
            // Cached images are reused, but every sprite belongs to HUD's
            // cleanup group. Menu art must not accumulate during respawn.
            let menu_count = |app: &mut App| {
                let mut query = app.world_mut().query_filtered::<(), With<OriginalUiArt>>();
                query.iter(app.world()).count()
            };
            let before = menu_count(&mut app);
            app.world_mut().run_system(hud).unwrap();
            assert_eq!(menu_count(&mut app), before);
            return;
        }
        // Hud.as:221 draws the saved hero's own head in each squad slot: the
        // actor's head/face/hair layers when they are ready, otherwise the
        // baked head texture. Either way the slot must not fall back to a badge.
        let mut query = app.world_mut().query::<&Sprite>();
        let drawn: Vec<Handle<Image>> = query
            .iter(app.world())
            .map(|sprite| sprite.image.clone())
            .collect();
        let expected: Vec<Handle<Image>> = if layers.is_empty() {
            vec![stub]
        } else {
            layers
        };
        assert!(
            expected.iter().any(|handle| drawn.contains(handle)),
            "the squad slot must draw the hero face, not just a class badge"
        );
    }

    #[test]
    fn tutorial_follows_source_score_thresholds() {
        use crate::mission_runtime::tutorial_step;
        // tut1 waits for gameStarted, then only moves forward.
        let mut stage = 0;
        assert_eq!(tutorial_step(1, &mut stage, 0, false), None);
        let frames: Vec<_> = [0, 0, 1, 2, 1, 5, 6, 0]
            .into_iter()
            .map(|score| tutorial_step(1, &mut stage, score, true))
            .collect();
        assert_eq!(
            frames,
            [
                Some("hud_tutmove"),
                Some("hud_tutmove"),
                Some("hud_tutswitch"),
                None,
                None,
                Some("hud_tutstreak"),
                None,
                None
            ]
        );
        // tut2 shows tutmember from team score 5 until 20.
        let mut stage = 0;
        let frames: Vec<_> = [4, 5, 19, 20, 5]
            .into_iter()
            .map(|score| tutorial_step(2, &mut stage, score, true))
            .collect();
        assert_eq!(
            frames,
            [
                None,
                Some("hud_tutmember"),
                Some("hud_tutmember"),
                None,
                None
            ]
        );
    }

    #[test]
    fn tutorial_overlay_keeps_entity_until_stage_or_visibility_changes() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        {
            let mut menu = app.world_mut().resource_mut::<Frontend>();
            menu.campaign = true;
            menu.mission = 0;
        }
        app.world_mut().resource_mut::<Match>().tutorial = Some((1, 1, Some("hud_tutmove")));
        let draw = app.world_mut().register_system(super::draw);
        app.world_mut().run_system(draw).unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<Entity, With<GameplayTutorialArt>>();
        let before: Vec<_> = query.iter(app.world()).collect();
        assert_eq!(before.len(), 1);
        app.world_mut().run_system(draw).unwrap();
        assert_eq!(before, query.iter(app.world()).collect::<Vec<_>>());
        app.world_mut().resource_mut::<Match>().paused = true;
        app.world_mut().run_system(draw).unwrap();
        assert_eq!(query.iter(app.world()).count(), 0);
        app.world_mut().resource_mut::<Match>().paused = false;
        app.world_mut().run_system(draw).unwrap();
        assert_eq!(query.iter(app.world()).count(), 1);
    }
}

#[derive(Component)]
pub struct HealthBarArt;

/// Status.drawHpBars: healthBar width 10 + hpMax*0.085, armorBar
/// arMax*0.1 in white, a red hurt trail easing 10% per frame and darker
/// stripes every 25 HP; Unit.setBarColour picks the colour.
pub fn draw_health_bars(
    mut commands: Commands,
    game: Res<Match>,
    old: Query<Entity, With<HealthBarArt>>,
    mut bars: Local<HashMap<usize, (f32, f32, f32)>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    if !matches!(game.screen, Screen::Game | Screen::Results) || game.paused {
        bars.clear();
        return;
    }
    let world = &game.world;
    let player = world.controlled_unit;
    let teams = world.config.mode.is_team() || world.config.mode == GameMode::OneManArmy;
    for (index, unit) in world.units.iter().enumerate() {
        if unit.dead {
            bars.remove(&index);
            continue;
        }
        let max = 10. + unit.hp_max as f32 * 0.085;
        let health = (unit.hp / unit.hp_max.max(1.)) as f32 * max;
        let armor = if unit.armor_max > 0. {
            (unit.armor / unit.armor_max) as f32 * (unit.armor_max as f32 * 0.1)
        } else {
            0.
        };
        let entry = bars.entry(index).or_insert((health, armor, 0.));
        let lost = (entry.0 - health) + (entry.1 - armor);
        let mut hurt = if lost <= 0. { 0. } else { entry.2 + lost };
        hurt += (0. - hurt) * 0.1;
        *entry = (health, armor, hurt);
        // Unit.mc_hp sits in the Unit clip, so an enemy cloak fades the bar
        // with it (Status.as:934-947); the hurt trail keeps easing meanwhile.
        let fade = cloak_alpha(world, index).1;
        if fade <= 0. {
            continue;
        }
        let fill = if !teams {
            if index == player { 0xffcc00 } else { 0xffffff }
        } else if unit.team == world.units[player].team {
            if index == player { 0x0099ff } else { 0x00ffff }
        } else {
            0xff9900
        };
        let left = (unit.pos.x - game.camera.x) as f32 - 9.;
        let top = (unit.pos.y - game.camera.y) as f32 - 83.;
        let mut rect = |x: f32, w: f32, tint: Color, z: f32| {
            if w > 0. {
                commands.spawn((
                    Sprite::from_color(tint.with_alpha(tint.alpha() * fade), Vec2::new(w, 3.)),
                    xy(left + x + w * 0.5, top + 1.5, z),
                    HealthBarArt,
                ));
            }
        };
        rect(0., health, menu_actor::rgb(fill), 30.);
        rect(health, armor, Color::WHITE, 30.);
        rect(health + armor, hurt, color(1., 0., 0.).with_alpha(0.5), 30.);
        let stripe = max / (unit.hp_max as f32 / 25.).max(1.);
        let mut x = stripe;
        let mut dark = true;
        while x < health {
            if dark {
                rect(
                    x,
                    stripe.min(health - x),
                    Color::BLACK.with_alpha(0.2),
                    30.1,
                );
            }
            dark = !dark;
            x += stripe;
        }
    }
}
