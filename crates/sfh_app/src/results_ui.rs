//! HUD's end scoreboard, followed by the source PostGame hangar summary.
use super::flow_ui::SOLID;
use super::ui_theme::{self as theme, Align, palette, size};
use super::*;

const SCORE_ORIGIN: [f32; 2] = [242.3, 175.35];
const ROW_HEIGHT: f32 = 20.;

#[derive(Debug, PartialEq, Eq)]
enum ScoreRow {
    Team(usize),
    Player(usize),
}

/// MatchSettings.showScores: leading team first, then descending individual score.
/// Stable sorting keeps the roster order for ties, including Blue before Orange.
fn ordered_rows(teams: bool, scores: [u32; 2], standings: &[(usize, i32)]) -> Vec<ScoreRow> {
    let mut rows = Vec::new();
    if teams {
        let first = usize::from(scores[1] > scores[0]);
        for team in [first, 1 - first] {
            rows.push(ScoreRow::Team(team));
            let mut players: Vec<_> = standings
                .iter()
                .enumerate()
                .filter(|(_, (side, _))| *side == team)
                .collect();
            players.sort_by_key(|player| std::cmp::Reverse(player.1.1));
            rows.extend(
                players
                    .into_iter()
                    .map(|(index, _)| ScoreRow::Player(index)),
            );
        }
    } else {
        let mut players: Vec<_> = standings.iter().enumerate().collect();
        players.sort_by_key(|player| std::cmp::Reverse(player.1.1));
        rows.extend(
            players
                .into_iter()
                .map(|(index, _)| ScoreRow::Player(index)),
        );
    }
    rows
}

/// Reuse PostGame's original SimpleButton idle shape, cropped from its plate.
/// PostGame shows this source action only after its XP and funds counters finish.
fn continue_button(ui: &mut OriginalUi, commands: &mut Commands, action: Action) {
    let rect = ui
        .screens
        .get("postgame")
        .and_then(|s| s.nodes.iter().find(|n| n.name == "bt_back"))
        .map(|n| [n.x, n.y, n.width, n.height])
        .unwrap_or([341.1, 501.05, 108.24, 37.]);
    if let (Some(image), Some(piece)) = (
        ui.images.get("postgame_back"),
        ui.screens.get("postgame_back"),
    ) {
        ui.image(
            commands,
            image,
            [-piece.pivot[0], -piece.pivot[1], piece.width, piece.height],
            100.2,
        );
    }
    ui.source_field(commands, "postgame", "txt_back", "CONTINUE", [0., 0.], 112.);
    ui.hits.push(Hit { rect, action });
}

/// Crop a source dynamic-text raster at its original registration point.
fn title_art(ui: &OriginalUi, commands: &mut Commands, id: &str, origin: [f32; 2]) {
    if let (Some(image), Some(piece)) = (ui.images.get(id), ui.screens.get(id)) {
        ui.image(
            commands,
            image,
            [
                origin[0] - piece.pivot[0],
                origin[1] - piece.pivot[1],
                piece.width,
                piece.height,
            ],
            112.,
        );
    }
}

pub(super) fn draw_scoreboard(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    game: &Match,
    finished: bool,
) {
    // The arena and its actors stay behind the end HUD, as in HUD.InitEnd.
    // After the match the dim fades in through `original_ui::end_fade`.
    if !finished {
        ui.plate_at(
            commands,
            [0., 0., 800., 600.],
            Color::BLACK.with_alpha(0.62),
            100.,
        );
    }
    if finished {
        let title = if game.world.player_won() {
            "result_victory"
        } else if game.world.winner.is_none() {
            "result_draw"
        } else {
            "result_defeat"
        };
        title_art(ui, commands, title, [183.95, 127.5]);
    }
    draw_rows(ui, commands, game, SCORE_ORIGIN);
}

/// Room for a hero name on Battle Results, left of the level.
const POSTGAME_NAME_WIDTH: f32 = 166.;
/// MatchSettings.showScores / ScoreBar: exported timeline frames retain
/// the source blue/orange/FFA row shapes and DefineEditText typography.
pub(super) fn draw_rows(ui: &OriginalUi, commands: &mut Commands, game: &Match, origin: [f32; 2]) {
    let snapshot = if game.screen == Screen::Results {
        game.world.end_scoreboard.as_ref()
    } else {
        None
    };
    let values = snapshot.map(|s| s.rows.clone()).unwrap_or_else(|| {
        game.world
            .units
            .iter()
            .map(|u| (u.team, u.score, u.kills, u.deaths, u.dead))
            .collect()
    });
    let scores = snapshot.map_or(game.world.scores, |s| s.scores);
    let standings: Vec<_> = values.iter().map(|v| (v.0, v.1)).collect();
    let teams = game.world.config.mode.is_team();
    let rows = ordered_rows(teams, scores, &standings);
    let [x, top] = origin;
    let draw_row = |commands: &mut Commands, id: &str, y: f32, values: [&str; 4]| {
        if let (Some(image), Some(piece)) = (ui.images.get(id), ui.screens.get(id)) {
            ui.image(commands, image, [x, y, piece.width, piece.height], 104.);
        }
        for (field, value) in ["txt_name", "txt_score", "txt_kills", "txt_deaths"]
            .into_iter()
            .zip(values)
        {
            ui.source_field(commands, id, field, value, [x, y], 112.);
        }
    };
    let draw_icon = |commands: &mut Commands, id: &str, left: f32, y: f32| {
        let Some(icon) = ui.badges.get(id) else {
            return;
        };
        let size = Vec2::new(14.4, 14.35);
        // ScoreBar gives both icon fields a black outer glow.
        for (dx, dy) in [(-0.8, 0.), (0.8, 0.), (0., -0.8), (0., 0.8)] {
            commands.spawn((
                Sprite {
                    image: icon.clone(),
                    custom_size: Some(size),
                    color: Color::BLACK,
                    ..default()
                },
                xy(left + size.x * 0.5 + dx, y + size.y * 0.5 + dy, 109.9),
                OriginalUiArt,
            ));
        }
        ui.image(commands, icon, [left, y, size.x, size.y], 110.);
    };
    draw_row(
        commands,
        "score_row_top",
        top,
        ["Name", "Score", "Kills", "Deaths"],
    );
    for (index, row) in rows.iter().enumerate() {
        let y = top + (index + 1) as f32 * ROW_HEIGHT;
        match *row {
            ScoreRow::Team(team) => {
                let score = scores[team].to_string();
                draw_row(
                    commands,
                    &format!("score_row_team{}_player", team + 1),
                    y,
                    [
                        if team == 0 {
                            "Blue Team"
                        } else {
                            "Orange Team"
                        },
                        &score,
                        "",
                        "",
                    ],
                );
            }
            ScoreRow::Player(index) => {
                let unit = &game.world.units[index];
                let human = index == game.world.controlled_unit;
                let id = if teams {
                    format!(
                        "score_row_team{}_{}",
                        values[index].0 + 1,
                        if human { "player" } else { "ai" }
                    )
                } else {
                    format!("score_row_ffa_{}", if human { "player" } else { "ai" })
                };
                let (score, kills, deaths) = (
                    values[index].1.to_string(),
                    values[index].2.to_string(),
                    values[index].3.to_string(),
                );
                draw_row(commands, &id, y, [&unit.hero.name, &score, &kills, &deaths]);
                draw_icon(commands, unit.hero.class.id(), x + 0.4, y + 0.75);
                if values[index].4 {
                    draw_icon(commands, "dm", x + 294.9, y + 0.75);
                }
            }
        }
    }
}

fn summary(ui: &mut OriginalUi, commands: &mut Commands, game: &Match, profile: &profile::Profile) {
    if let Some(image) = ui.images.get("postgame") {
        ui.image(commands, image, [0., 0., 800., 600.], 100.);
    }
    title_art(ui, commands, "postgame_title", [98., 116.]);
    for index in 0..5 {
        let y = ui
            .screens
            .get("postgame")
            .and_then(|s| {
                s.nodes
                    .iter()
                    .find(|n| n.name == format!("squad{index}.txt_name"))
            })
            .map(|n| n.y)
            .unwrap_or(158.2 + index as f32 * 58.45);
        let hero = game.hero_ids.get(index).and_then(|id| profile.hero(*id));
        let id = if hero.is_some() {
            "postgame_squad_1"
        } else {
            "postgame_squad_2"
        };
        if let (Some(image), Some(piece)) = (ui.images.get(id), ui.screens.get(id)) {
            let at = ui
                .screens
                .get("postgame")
                .and_then(|s| s.nodes.iter().find(|n| n.name == format!("squad{index}")))
                .map(|n| [n.matrix[4], n.matrix[5]])
                .unwrap_or([179.15, y + 23.75]);
            ui.image(
                commands,
                image,
                [
                    at[0] - piece.pivot[0],
                    at[1] - piece.pivot[1],
                    piece.width,
                    piece.height,
                ],
                104.,
            );
        }
        let Some(hero) = hero else {
            continue;
        };
        let rect = [21.7, y + 1.9, 40., 40.];
        if !ui
            .menu_actors
            .as_ref()
            .is_some_and(|actors| actors.postgame_roster(commands, hero, rect))
        {
            ui.hero_portrait(commands, hero, rect);
        }
        if let Some(entity) = ui.source_field(
            commands,
            "postgame",
            &format!("squad{index}.txt_name"),
            &hero.name,
            [0., 0.],
            112.,
        ) {
            // The name field runs under the level, so stop short of "Lv 30".
            commands
                .entity(entity)
                .insert(ui_theme::FitWidth(POSTGAME_NAME_WIDTH));
        }
        if let Some(entity) = ui.source_field(
            commands,
            "postgame",
            &format!("squad{index}.txt_level"),
            format!("Lv {}", ui.progress.hero(hero).0),
            [0., 0.],
            112.,
        ) {
            commands
                .entity(entity)
                .insert(progression_ui::AnimatedValue::Level(hero.id));
        }
        let (status, tint, _) = menu_actor::status(hero.status);
        if let Some(entity) = ui.source_field(
            commands,
            "postgame",
            &format!("squad{index}.txt_status"),
            status,
            [0., 0.],
            112.,
        ) {
            commands
                .entity(entity)
                .insert(TextColor(menu_actor::rgb(tint)));
        }
        progression_ui::bar(ui, commands, hero, [75.85, y + 39.6, 215., 3.7], 109.);
    }
    let showcase = ui
        .results_showcase
        .filter(|id| game.hero_ids.contains(id))
        .or_else(|| game.hero_ids.first().copied());
    if let Some(hero) = showcase.and_then(|id| profile.hero(id))
        && let Some(actors) = &ui.menu_actors
    {
        actors.draw_unarmed(
            commands,
            hero,
            [ui.showcase_x, 456.45],
            -3.1345367,
            ui.animation_tick,
            ui.levelup_clip.map(|(start, _)| start),
        );
    }
    let before = game.reward_before.as_ref().map_or(profile.day, |p| p.day);
    if let Some(entity) = ui.source_field(
        commands,
        "postgame",
        "txt_day",
        ui.progress.day(before, profile.day).to_string(),
        [0., 0.],
        112.,
    ) {
        commands
            .entity(entity)
            .insert(progression_ui::AnimatedValue::Day { before });
    }
    if let Some(entity) = ui.source_field(
        commands,
        "postgame",
        "txt_funds",
        ui.progress.funds_text(true),
        [0., 0.],
        112.,
    ) {
        commands
            .entity(entity)
            .insert(progression_ui::AnimatedValue::Funds { remaining: true });
    }
    // PostGame shows its Back button only in state "done".
    if ui.results_done {
        continue_button(ui, commands, Action::ReturnToMenu);
    }
}

pub(super) fn draw(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    game: &Match,
    profile: &profile::Profile,
    notice: &str,
) {
    if ui.results_summary {
        summary(ui, commands, game, profile);
    } else {
        draw_scoreboard(ui, commands, game, true);
    }
    notice_bar(ui, commands, notice);
}

/// Status notice along the bottom of an overlay.
pub(super) fn notice_bar(ui: &OriginalUi, commands: &mut Commands, notice: &str) {
    if notice.is_empty() {
        return;
    }
    let rect = [15., 545., 770., 22.];
    theme::rect_sprite(commands, rect, SOLID, 111.);
    theme::outline(commands, rect, palette::BORDER, 1., 111.01);
    theme::rect_sprite(
        commands,
        [rect[0], rect[1], 3., rect[3]],
        palette::ACCENT,
        111.02,
    );
    theme::label(
        commands,
        &ui.font_medium,
        notice,
        rect,
        size::BODY,
        palette::TEXT,
        Align::Center,
        112.,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_uses_source_rows_and_separate_columns_at_bar_container_origin() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        app.world_mut().resource_mut::<Match>().paused = true;
        app.world_mut()
            .run_system_once(crate::original_ui::render)
            .unwrap();
        let mut text = app.world_mut().query::<(&Text2d, &Transform)>();
        for title in [
            "Name",
            "Score",
            "Kills",
            "Deaths",
            "Blue Team",
            "Orange Team",
        ] {
            assert!(
                text.iter(app.world()).any(|(value, _)| value.0 == title),
                "{title}"
            );
        }
        assert!(
            !text
                .iter(app.world())
                .any(|(value, _)| value.0.contains("SOLDIER"))
        );
        // Text starts at barCont.x + source field x + the Flash 2px gutter.
        assert!(
            text.iter(app.world())
                .any(|(value, transform)| value.0 == "Name"
                    && (transform.translation.x - (132.3 + 15.7 + 2. - 400.)).abs() < 0.001)
        );
    }

    #[test]
    fn tab_keeps_one_source_table_and_suppresses_legacy_text_through_reopen() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut app, path) = crate::input_tests::fixture(Screen::Game);
        let legacy = app
            .world_mut()
            .spawn((
                Label(LabelKind::Scoreboard),
                Text2d::new("SOLDIER      KILLS  DEATHS  SCORE\nYOU  0  0  0"),
                TextColor(Color::WHITE),
                Visibility::Visible,
            ))
            .id();
        let old_backdrop = app
            .world_mut()
            .spawn((ScreenOverlay, Visibility::Visible))
            .id();
        let render = app.world_mut().register_system(crate::original_ui::render);
        let hud = app.world_mut().register_system(crate::original_ui::hud);
        let present = app.world_mut().register_system(crate::present);
        let header = app.world().resource::<OriginalUi>().images["score_row_top"].clone();

        for tab in [true, true, false, true, false] {
            app.world_mut().resource_mut::<Frontend>().scoreboard = tab;
            app.world_mut().run_system(present).unwrap();
            assert_eq!(
                *app.world().get::<Visibility>(legacy).unwrap(),
                Visibility::Hidden
            );
            assert!(app.world().get::<Text2d>(legacy).unwrap().0.is_empty());
            app.world_mut().run_system(render).unwrap();
            app.world_mut().run_system(hud).unwrap();
            assert_eq!(
                *app.world().get::<Visibility>(legacy).unwrap(),
                Visibility::Hidden
            );
            assert_eq!(
                *app.world().get::<Visibility>(old_backdrop).unwrap(),
                Visibility::Hidden
            );
            let mut sprites = app.world_mut().query::<&Sprite>();
            assert_eq!(
                sprites
                    .iter(app.world())
                    .filter(|s| s.image == header)
                    .count(),
                usize::from(tab)
            );
            let mut texts = app.world_mut().query::<&Text2d>();
            assert_eq!(
                texts.iter(app.world()).filter(|t| t.0 == "Name").count(),
                usize::from(tab)
            );
            assert!(
                !texts
                    .iter(app.world())
                    .any(|t| t.0.contains("SOLDIER") || t.0.contains("BOT 01"))
            );
        }
        // HUD must also suppress a legacy label made visible before it runs,
        // rather than relying on presentation system ordering.
        *app.world_mut().get_mut::<Visibility>(legacy).unwrap() = Visibility::Visible;
        app.world_mut()
            .run_system_once(crate::original_ui::hud)
            .unwrap();
        assert_eq!(
            *app.world().get::<Visibility>(legacy).unwrap(),
            Visibility::Hidden
        );
        drop(app);
        crate::input_tests::cleanup(&path);
    }

    #[test]
    fn source_team_table_lists_leading_team_and_highest_scoring_members_first() {
        let rows = ordered_rows(true, [8, 12], &[(0, 3), (1, 4), (0, 5), (1, 8)]);
        assert_eq!(
            rows,
            [
                ScoreRow::Team(1),
                ScoreRow::Player(3),
                ScoreRow::Player(1),
                ScoreRow::Team(0),
                ScoreRow::Player(2),
                ScoreRow::Player(0)
            ]
        );
    }

    #[test]
    fn ties_preserve_blue_team_and_roster_order_and_ffa_has_no_team_headers() {
        assert_eq!(
            ordered_rows(true, [5, 5], &[(1, 5), (0, 5), (0, 5)]),
            [
                ScoreRow::Team(0),
                ScoreRow::Player(1),
                ScoreRow::Player(2),
                ScoreRow::Team(1),
                ScoreRow::Player(0)
            ]
        );
        assert_eq!(
            ordered_rows(false, [0, 0], &[(2, -1), (1, 7), (0, 7)]),
            [
                ScoreRow::Player(1),
                ScoreRow::Player(2),
                ScoreRow::Player(0)
            ]
        );
    }
}
