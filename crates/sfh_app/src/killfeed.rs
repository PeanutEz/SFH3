//! Hud.as addKillFeed/addCustomFeed/addKillstreakFeed/processFeed.
use super::*;

const LIFETIME: u64 = 90;
const MAX_ROWS: usize = 13;

#[derive(Clone, Debug, PartialEq)]
struct Segment {
    text: String,
    rgb: u32,
}

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    id: u64,
    expires: u64,
    segments: Vec<Segment>,
}

#[derive(Resource, Default)]
pub struct Feed {
    match_id: String,
    tick: Option<u64>,
    next_id: u64,
    entries: Vec<Entry>,
}

impl Feed {
    pub fn active_rows(&self) -> usize {
        self.entries.len()
    }
    fn push(&mut self, tick: u64, segments: Vec<Segment>) {
        self.next_id += 1;
        self.entries.insert(
            0,
            Entry {
                id: self.next_id,
                expires: tick + LIFETIME,
                segments,
            },
        );
        self.entries.truncate(MAX_ROWS);
    }

    fn collect(&mut self, world: &World, name: impl Fn(&str) -> String) {
        self.entries.retain(|entry| world.tick < entry.expires);
        let segment = |text: String, rgb| Segment { text, rgb };
        let unit_segment = |index: usize| {
            world.units.get(index).map(|unit| {
                segment(
                    unit.hero.name.clone(),
                    if index == world.controlled_unit {
                        0x99ccff
                    } else if unit.team == 0
                        && (world.config.mode.is_team()
                            || world.config.mode == GameMode::OneManArmy)
                    {
                        0x6699ff
                    } else {
                        0xff6600
                    },
                )
            })
        };
        for event in &world.events {
            let segments = match event {
                Event::KillFeed {
                    unit,
                    attacker,
                    weapon,
                } => {
                    let (Some(killer), Some(victim)) =
                        (unit_segment(*attacker), unit_segment(*unit))
                    else {
                        continue;
                    };
                    // A delayed projectile carries its lethal weapon through the core
                    // hit context. Hazards/status deaths have no weapon metadata.
                    let weapon = weapon
                        .map(|name| match name {
                            // Stats_Guns.as:508-513 display names.
                            "turret" => "Shotgun Turret",
                            "sentry" => "Rocket Sentry",
                            name => name,
                        })
                        .map(|name| format!(" [{name}] "))
                        .unwrap_or_else(|| " ".into());
                    if unit == attacker {
                        vec![
                            segment("Suicide".into(), 0xff99ff),
                            segment(weapon, 0xcccccc),
                            killer,
                        ]
                    } else {
                        vec![killer, segment(weapon, 0xcccccc), victim]
                    }
                }
                Event::Skill { unit, id, .. } => {
                    let Some(user) = unit_segment(*unit) else {
                        continue;
                    };
                    vec![
                        user,
                        segment(" used killstreak ".into(), 0xcccccc),
                        segment(name(id), 0xccffff),
                    ]
                }
                Event::FlagCaptured { unit, .. } => {
                    // NodeCtfFlag.capture announces a score at the home stand.
                    let Some(mut user) = unit_segment(*unit) else {
                        continue;
                    };
                    let flag = if world.units[*unit].team == 0 {
                        "the enemy"
                    } else {
                        "your"
                    };
                    user.text.push_str(&format!(" has captured {flag} flag!"));
                    vec![user]
                }
                Event::Juggernaut { unit } => {
                    let Some(mut user) = unit_segment(*unit) else {
                        continue;
                    };
                    user.text.push_str(" is the One Man Army!");
                    vec![user]
                }
                Event::PointCaptured { point, team } => {
                    let rgb = world
                        .holdpoints
                        .get(*point)
                        .and_then(|point| point.captured_by)
                        .and_then(unit_segment)
                        .map_or(if *team == 0 { 0x6699ff } else { 0xff6600 }, |user| {
                            user.rgb
                        });
                    vec![segment(
                        format!(
                            "{} point has been captured!",
                            if *team == 0 { "Your" } else { "An enemy" }
                        ),
                        rgb,
                    )]
                }
                _ => continue,
            };
            self.push(world.tick, segments);
        }
    }
}

/// Runs once per simulation tick, so catch-up ticks cannot lose notifications.
pub fn collect(mut feed: ResMut<Feed>, game: Res<Match>, ui: Res<OriginalUi>) {
    if game.screen == Screen::Menu || feed.match_id != game.match_id {
        feed.entries.clear();
        feed.tick = None;
        feed.match_id = game.match_id.clone();
    }
    if game.screen == Screen::Menu || game.paused || feed.tick == Some(game.world.tick) {
        return;
    }
    feed.tick = Some(game.world.tick);
    feed.collect(&game.world, |id| ui.perk_name(id));
}

#[derive(Component)]
struct FeedArt;

pub fn draw(
    mut commands: Commands,
    feed: Res<Feed>,
    game: Res<Match>,
    ui: Res<OriginalUi>,
    mut rows: Local<HashMap<u64, Entity>>,
) {
    let visible = game.screen == Screen::Game && !game.paused;
    rows.retain(|id, entity| {
        if feed.entries.iter().any(|entry| entry.id == *id) {
            commands.entity(*entity).insert(if visible {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            true
        } else {
            commands.entity(*entity).despawn();
            false
        }
    });
    if !visible {
        return;
    }
    let node = ui
        .screens
        .get("hud")
        .and_then(|screen| screen.nodes.iter().find(|node| node.name == "txt_feed"));
    let x = node.map_or(794., |node| (node.x + node.width - 4.).min(794.));
    let y = node.map_or(136., |node| node.y + 2.);
    for (index, entry) in feed.entries.iter().enumerate() {
        let transform = xy(
            x - ROW_PAD,
            y + ROW_PAD * 0.5 + index as f32 * ROW_STEP,
            96.,
        );
        if let Some(entity) = rows.get(&entry.id) {
            commands.entity(*entity).insert(transform);
            continue;
        }
        // txt_feed carries GlowFilter(black, blur 4, strength 3): eight black
        // copies of the row sit one pixel out behind the coloured spans.
        let text: String = entry
            .segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect();
        let font = TextFont {
            font: ui.font_book.clone().into(),
            font_size: FontSize::Px(FONT_SIZE),
            ..default()
        };
        let entity = commands
            .spawn((transform, Visibility::Inherited, FeedArt))
            .with_children(|parent| {
                for (dx, dy) in GLOW {
                    parent.spawn((
                        Text2d::new(text.clone()),
                        font.clone(),
                        TextColor(Color::BLACK),
                        TextLayout::new(Justify::Right, bevy::text::LineBreak::NoWrap),
                        bevy::sprite::Anchor::TOP_RIGHT,
                        Transform::from_xyz(dx, -dy, -0.01),
                    ));
                }
                parent
                    .spawn((
                        Text2d::new(""),
                        font.clone(),
                        TextLayout::new(Justify::Right, bevy::text::LineBreak::NoWrap),
                        bevy::sprite::Anchor::TOP_RIGHT,
                        Transform::default(),
                    ))
                    .with_children(|row| {
                        for segment in &entry.segments {
                            row.spawn((
                                TextSpan::new(segment.text.clone()),
                                font.clone(),
                                TextColor(source_rgb(segment.rgb)),
                            ));
                        }
                    });
                // Source Hud.killCont draws the text only: no row plate, so the
                // battle stays visible behind the feed.
            })
            .id();
        rows.insert(entry.id, entity);
    }
}

const FONT_SIZE: f32 = 12.;
const ROW_PAD: f32 = 4.;
const ROW_STEP: f32 = 17.;

/// Eight one-pixel offsets standing in for the GlowFilter blur.
const GLOW: [(f32, f32); 8] = [
    (1., 0.),
    (-1., 0.),
    (0., 1.),
    (0., -1.),
    (0.75, 0.75),
    (-0.75, 0.75),
    (0.75, -0.75),
    (-0.75, -0.75),
];

/// Hud.getUnitColour / addKillFeed colours as authored: player 0x99ccff,
/// team 1 0x6699ff, others 0xff6600, weapon text 0xcccccc, killstreak name
/// 0xccffff and the suicide tag 0xff99ff.
fn source_rgb(rgb: u32) -> Color {
    color(
        ((rgb >> 16) & 255) as f32 / 255.,
        ((rgb >> 8) & 255) as f32 / 255.,
        (rgb & 255) as f32 / 255.,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_kills_keep_source_order_colours_and_actual_weapon() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let mut game = app.world_mut().resource_mut::<Match>();
        game.world.tick = 10;
        game.world.units[1].team = 1;
        game.world.events = vec![
            Event::KillFeed {
                unit: 1,
                attacker: 0,
                weapon: Some("RPG"),
            },
            Event::KillFeed {
                unit: 0,
                attacker: 0,
                weapon: None,
            },
        ];
        let mut feed = Feed::default();
        feed.collect(&game.world, str::to_string);
        assert_eq!(feed.entries.len(), 2);
        assert_eq!(feed.entries[0].segments[0].text, "Suicide");
        assert_eq!(feed.entries[0].segments[0].rgb, 0xff99ff);
        // The suicide line keeps its source pink instead of the plain text tint.
        let suicide = source_rgb(0xff99ff).to_srgba();
        assert!(
            suicide.red > 0.9 && suicide.green < 0.7 && suicide.blue > 0.9,
            "suicide must stay pink, got {suicide:?}"
        );
        assert_ne!(source_rgb(0xff99ff), Color::WHITE);
        // The player's own name keeps the source light blue, not the theme yellow.
        let own = source_rgb(0x99ccff).to_srgba();
        assert!(own.blue > 0.95 && own.red < 0.65, "player colour {own:?}");
        assert_eq!(feed.entries[1].segments[0].rgb, 0x99ccff);
        assert_eq!(feed.entries[1].segments[1].text, " [RPG] ");
        assert_eq!(feed.entries[1].segments[2].rgb, 0xff6600);
        game.world.config.mode = GameMode::Deathmatch;
        game.world.units[1].team = 0;
        game.world.events.truncate(1);
        feed.collect(&game.world, str::to_string);
        assert_eq!(feed.entries[0].segments[2].rgb, 0xff6600);
    }

    #[test]
    fn feed_caps_at_thirteen_and_each_row_expires_after_ninety_ticks() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let mut game = app.world_mut().resource_mut::<Match>();
        game.world.events = vec![Event::Juggernaut { unit: 0 }];
        let mut feed = Feed::default();
        for tick in 1..=15 {
            game.world.tick = tick;
            feed.collect(&game.world, str::to_string);
        }
        assert_eq!(feed.entries.len(), MAX_ROWS);
        assert_eq!(feed.entries.last().unwrap().expires, 93);
        game.world.events.clear();
        game.world.tick = 93;
        feed.collect(&game.world, str::to_string);
        assert_eq!(feed.entries.len(), 12);
        game.world.tick = 105;
        feed.collect(&game.world, str::to_string);
        assert!(feed.entries.is_empty());
    }

    #[test]
    fn retained_rows_survive_pause_and_do_not_rebuild_each_frame() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let mut feed = Feed::default();
        feed.push(
            0,
            vec![Segment {
                text: "Wesley".into(),
                rgb: 0x99ccff,
            }],
        );
        app.insert_resource(feed);
        let draw = app.world_mut().register_system(draw);
        app.world_mut().run_system(draw).unwrap();
        let mut query = app.world_mut().query_filtered::<Entity, With<FeedArt>>();
        let initial: Vec<_> = query.iter(app.world()).collect();
        assert_eq!(initial.len(), 1);
        let ui_font = app.world().resource::<OriginalUi>().font_book.clone();
        let mut spans = app
            .world_mut()
            .query_filtered::<&TextFont, With<TextSpan>>();
        let fonts: Vec<_> = spans.iter(app.world()).collect();
        assert_eq!(fonts.len(), 1);
        assert_eq!(fonts[0].font, ui_font.into());
        assert_eq!(fonts[0].font_size, FontSize::Px(12.));
        app.world_mut().run_system(draw).unwrap();
        assert_eq!(initial, query.iter(app.world()).collect::<Vec<_>>());
        app.world_mut().resource_mut::<Match>().paused = true;
        app.world_mut().run_system(draw).unwrap();
        assert_eq!(
            app.world().get::<Visibility>(initial[0]),
            Some(&Visibility::Hidden)
        );
        app.world_mut().resource_mut::<Match>().paused = false;
        app.world_mut().run_system(draw).unwrap();
        assert_eq!(initial, query.iter(app.world()).collect::<Vec<_>>());
        assert_eq!(
            app.world().get::<Visibility>(initial[0]),
            Some(&Visibility::Inherited)
        );
    }

    #[test]
    fn collection_deduplicates_ticks_and_clears_between_matches() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        app.init_resource::<Feed>();
        let collect = app.world_mut().register_system(collect);
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.match_id = "first".into();
            game.world.events = vec![Event::Juggernaut { unit: 0 }];
        }
        app.world_mut().run_system(collect).unwrap();
        app.world_mut().run_system(collect).unwrap();
        assert_eq!(app.world().resource::<Feed>().entries.len(), 1);
        app.world_mut().resource_mut::<Match>().paused = true;
        app.world_mut().resource_mut::<Match>().world.tick += 1;
        app.world_mut().run_system(collect).unwrap();
        assert_eq!(app.world().resource::<Feed>().entries.len(), 1);
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.paused = false;
            game.match_id = "second".into();
            game.world.tick = 0;
            game.world.events.clear();
        }
        app.world_mut().run_system(collect).unwrap();
        assert!(app.world().resource::<Feed>().entries.is_empty());
    }
}
