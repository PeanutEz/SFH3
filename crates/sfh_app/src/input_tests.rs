//! Exercise the real input system without a native window or synthesized OS input.
use super::*;
use bevy::{asset::AssetApp, ecs::system::RunSystemOnce};

#[test]
fn overlapping_soldiers_keep_complete_display_order() {
    for unit in 0..9 {
        assert!(actor_depth(unit, 0) < actor_depth(unit, 1));
        assert!(actor_depth(unit, 1) < actor_depth(unit, 2));
        assert!(actor_depth(unit, 2) < actor_depth(unit, 3));
        assert!(actor_depth(unit, 3) < actor_depth(unit + 1, 0));
    }
}

#[test]
fn head_aim_inherits_torso_rotation_on_both_facings() {
    let body = 25_f32.to_radians();
    for facing_left in [false, true] {
        let forward = if facing_left {
            std::f32::consts::PI
        } else {
            0.
        };
        assert!((head_rotation(body + forward, body, facing_left) - body).abs() < 0.0001);
        let aimed = head_rotation(body + forward + 0.5, body, facing_left);
        assert!((aimed - (body + 0.3)).abs() < 0.0001);
    }
}

#[test]
fn saved_squad_cosmetics_survive_deploy_switch_respawn_and_restart() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut profile = profile::Profile::default();
    let mut second = profile.heroes[0].clone();
    second.id = 2;
    second.name = "Identity regression".into();
    second.class_id = "med".into();
    second.body = 11;
    second.head = 1;
    second.color = 6;
    second.face = 3;
    second.skin = 8;
    second.hair = 13;
    profile.heroes.push(second);
    profile.squad = vec![1, 2];
    let restored: profile::Profile =
        serde_json::from_slice(&serde_json::to_vec(&profile).unwrap()).unwrap();
    let mut menu = Frontend::load(&root, &restored, &Options::default());
    menu.campaign = false;
    let map: MapDef = read_json(root.join("derived/scripts/factory.json"));
    let mut world = load_world(&root, &map);
    world.configure(MatchConfig {
        team_size: 2,
        enemy_team_size: 1,
        heroes: mission_runtime::roster(&menu, &restored, 2, 1),
        ..default()
    });
    let check = |world: &World| {
        for (unit, saved) in world.units.iter().zip(&restored.heroes).take(2) {
            assert_eq!(unit.hero.name, saved.name);
            assert_eq!(unit.hero.class.id(), saved.class_id);
            assert_eq!(
                (
                    unit.hero.body_frame,
                    unit.hero.head_frame,
                    unit.hero.color,
                    unit.hero.face,
                    unit.hero.skin,
                    unit.hero.hair
                ),
                (
                    saved.body as u32,
                    saved.head as u32,
                    saved.color as u32,
                    saved.face as u32,
                    saved.skin as u32,
                    saved.hair as u32
                )
            );
        }
    };
    check(&world);
    assert!(world.set_controlled_unit(1));
    check(&world);
    world.units[1].dead = true;
    world.units[1].respawn_ticks = 0;
    world.step(Input::default());
    assert!(!world.units[1].dead);
    check(&world);
    world.reset();
    check(&world);
}

#[test]
fn pickup_collection_respawn_and_menu_keep_the_same_sprite() {
    let (mut app, path) = fixture(Screen::Game);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let catalog: PickupCatalog = read_json(root.join("derived/scripts/pickups.json"));
    app.world_mut().resource_mut::<Content>().pickups = catalog
        .pickups
        .into_iter()
        .map(|definition| {
            (
                definition.id.clone(),
                PickupVisual {
                    definition,
                    image: default(),
                },
            )
        })
        .collect();
    app.world_mut().resource_mut::<Match>().world.pickups =
        vec![Pickup::new(Point::new(120., 200.), PickupKind::Health, 90)];
    app.world_mut().run_system_once(present_pickups).unwrap();
    app.world_mut().run_system_once(present_pickups).unwrap();
    let entity = app
        .world_mut()
        .query_filtered::<Entity, With<PickupArt>>()
        .single(app.world())
        .unwrap();
    assert_eq!(
        *app.world().get::<Visibility>(entity).unwrap(),
        Visibility::Visible
    );
    app.world_mut().resource_mut::<Match>().world.pickups[0].taken_ticks = 90;
    app.world_mut().run_system_once(present_pickups).unwrap();
    assert_eq!(
        *app.world().get::<Visibility>(entity).unwrap(),
        Visibility::Hidden
    );
    app.world_mut().resource_mut::<Match>().world.pickups[0].taken_ticks = 0;
    app.world_mut().run_system_once(present_pickups).unwrap();
    assert_eq!(
        *app.world().get::<Visibility>(entity).unwrap(),
        Visibility::Visible
    );
    app.world_mut().resource_mut::<Match>().screen = Screen::Menu;
    app.world_mut().run_system_once(present_pickups).unwrap();
    assert_eq!(
        *app.world().get::<Visibility>(entity).unwrap(),
        Visibility::Hidden
    );
    assert_eq!(
        app.world_mut()
            .query_filtered::<Entity, With<PickupArt>>()
            .iter(app.world())
            .collect::<Vec<_>>(),
        vec![entity]
    );
    drop(app);
    cleanup(&path);
}

pub(crate) fn fixture(screen: Screen) -> (App, PathBuf) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    // Redirected Windows TEMP may deny atomic replacement. Use the same
    // workspace filesystem that the production save regressions exercise.
    let path = root.join("../target").canonicalize().unwrap().join(format!(
        "sfh-input-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let store = profile::ProfileStore::load_at(&path);
    let options = Options {
        asset_root: root.clone(),
        ..default()
    };
    let menu = Frontend::load(&root, &store.profile, &options);
    let mut app = App::new();
    app.add_message::<bevy::input::keyboard::KeyboardInput>();
    app.add_plugins((
        TaskPoolPlugin::default(),
        bevy::asset::AssetPlugin::default(),
    ));
    app.init_asset::<Image>()
        .init_asset::<Font>()
        .init_asset::<AudioSource>();
    let assets = app.world().resource::<AssetServer>();
    let mut ui = original_ui::OriginalUi::load(&root, assets);
    let page = ui.page.clone();
    ui.stream_art(assets, screen, &page);
    let map: MapDef = read_json(root.join("derived/scripts/factory.json"));
    let character: CharacterDef = read_json(root.join("derived/scripts/character.json"));
    app.insert_resource(Content {
        map,
        character,
        map_image: default(),
        body: default(),
        atlas: default(),
        weapons: default(),
        pickups: default(),
        characters: default(),
        character_definitions: default(),
        class_arms: default(),
        class_arm_definitions: default(),
        heads: default(),
    });
    app.insert_resource(Match {
        world: load_world(
            &root,
            &read_json::<MapDef>(root.join("derived/scripts/factory.json")),
        ),
        screen,
        paused: false,
        camera: default(),
        pointer: default(),
        pointer_inside: false,
        input: default(),
        queued_fire: false,
        suppress_fire: false,
        muted: false,
        frame: 0,
        captured: false,
        match_id: String::new(),
        reward: None,
        reward_before: None,
        killfeed: String::new(),
        killfeed_until: 0,
        hero_ids: vec![1],
        raw_xp: vec![0],
        achievements: default(),
        spectate: None,
        developers_stage: None,
        speech: None,
        end_ticks: 0,
        tutorial: None,
        corpse_focus: None,
        song_step: 0,
        song_title: None,
        exp_popups: Vec::new(),
    });
    app.insert_resource(options)
        .insert_resource(menu)
        .insert_resource(SaveGame(store))
        .insert_resource(ui);
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Messages<MouseWheel>>()
        .init_resource::<Time>();
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    (app, path)
}
fn press(app: &mut App, key: KeyCode) {
    let mut keys = ButtonInput::default();
    keys.press(key);
    app.insert_resource(keys);
    app.world_mut().run_system_once(collect_input).unwrap();
    skip_title_outro(app);
}
/// PLAY runs the Logo_Splash outro over real time; tests jump to its end.
pub(crate) fn skip_title_outro(app: &mut App) {
    let world = app.world_mut();
    world.resource_scope(|world, mut ui: Mut<original_ui::OriginalUi>| {
        if ui.title_playing() {
            let mut menu = world.resource_mut::<Frontend>();
            original_ui::finish_title_play(&mut ui, &mut menu);
        }
    });
}
fn click_menu(app: &mut App, position: Vec2) {
    // Build real screen hitboxes, then pass a native cursor coordinate through
    // collect_input's production letterbox mapping and mouse dispatch.
    app.world_mut()
        .run_system_once(original_ui::render)
        .unwrap();
    let world = app.world_mut();
    let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
    let mut window = windows.single_mut(world).unwrap();
    let scale = (window.width() / 800.).min(window.height() / 600.);
    let offset = Vec2::new(
        (window.width() - 800. * scale) * 0.5,
        (window.height() - 600. * scale) * 0.5,
    );
    window.set_cursor_position(Some(offset + position * scale));
    app.insert_resource(ButtonInput::<KeyCode>::default());
    let mut mouse = ButtonInput::default();
    mouse.press(MouseButton::Left);
    app.insert_resource(mouse);
    app.world_mut().run_system_once(collect_input).unwrap();
    skip_title_outro(app);
}
/// Draw the GetItem popup and let its spinner bring in the answer button.
pub(crate) fn finish_prompt(app: &mut App) {
    app.world_mut()
        .run_system_once(original_ui::render)
        .unwrap();
    app.world_mut()
        .resource_mut::<original_ui::OriginalUi>()
        .finish_prompt();
}
pub(crate) fn cleanup(path: &std::path::Path) {
    for candidate in [
        path.to_path_buf(),
        path.with_extension("json.bak"),
        path.with_extension("json.lock"),
    ] {
        let _ = std::fs::remove_file(candidate);
    }
}

#[test]
fn escape_opens_pause_and_escape_or_enter_resumes_without_latched_actions() {
    let (mut app, path) = fixture(Screen::Game);
    app.world_mut().resource_mut::<Match>().queued_fire = true;
    app.world_mut().resource_mut::<Match>().input.fire = true;
    press(&mut app, KeyCode::Escape);
    let game = app.world().resource::<Match>();
    assert!(
        game.paused,
        "Escape must stay paused through the complete input system"
    );
    assert!(!game.input.fire && !game.queued_fire);
    press(&mut app, KeyCode::Escape);
    assert!(!app.world().resource::<Match>().paused);
    press(&mut app, KeyCode::KeyP);
    assert!(app.world().resource::<Match>().paused);
    press(&mut app, KeyCode::Enter);
    assert!(!app.world().resource::<Match>().paused);
    drop(app);
    cleanup(&path);
}

#[test]
fn scoreboard_overlay_never_fires_the_weapon() {
    let (mut app, path) = fixture(Screen::Game);
    // Cursor inside the viewport, Tab held (scoreboard up) and a click.
    {
        let world = app.world_mut();
        let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
        let mut window = windows.single_mut(world).unwrap();
        let center = Vec2::new(window.width() * 0.5, window.height() * 0.5);
        window.set_cursor_position(Some(center));
    }
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::Tab);
    app.insert_resource(keys);
    let mut mouse = ButtonInput::default();
    mouse.press(MouseButton::Left);
    app.insert_resource(mouse);
    app.world_mut().run_system_once(collect_input).unwrap();
    assert!(
        app.world().resource::<Frontend>().scoreboard,
        "Tab must raise the source scoreboard"
    );
    let game = app.world().resource::<Match>();
    assert!(
        game.pointer_inside,
        "the click must land inside the viewport"
    );
    assert!(!game.input.fire, "a click on the scoreboard must not fire");
    assert!(!game.queued_fire, "the shot must not stay queued");
    drop(app);
    cleanup(&path);
}

#[test]
fn the_click_that_dismisses_pause_never_fires() {
    let (mut app, path) = fixture(Screen::Game);
    {
        let world = app.world_mut();
        let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
        let mut window = windows.single_mut(world).unwrap();
        let center = Vec2::new(window.width() * 0.5, window.height() * 0.5);
        window.set_cursor_position(Some(center));
    }
    // Resume sets the latch while the dismissing click is still held.
    app.world_mut().resource_mut::<Match>().suppress_fire = true;
    app.insert_resource(ButtonInput::<KeyCode>::default());
    let mut mouse = ButtonInput::default();
    mouse.press(MouseButton::Left);
    app.insert_resource(mouse);
    app.world_mut().run_system_once(collect_input).unwrap();
    let game = app.world().resource::<Match>();
    assert!(game.pointer_inside);
    assert!(!game.input.fire, "the held Resume click must not fire");
    assert!(!game.queued_fire);
    assert!(game.suppress_fire, "the latch waits for the release");
    // Released: the latch clears and a fresh press fires normally.
    app.insert_resource(ButtonInput::<MouseButton>::default());
    app.world_mut().run_system_once(collect_input).unwrap();
    assert!(!app.world().resource::<Match>().suppress_fire);
    let mut mouse = ButtonInput::default();
    mouse.press(MouseButton::Left);
    app.insert_resource(mouse);
    app.world_mut().run_system_once(collect_input).unwrap();
    assert!(app.world().resource::<Match>().input.fire);
    drop(app);
    cleanup(&path);
}

#[test]
fn title_mission_squad_deploy_flow_allocates_a_persisted_match_before_starting() {
    let (mut app, path) = fixture(Screen::Menu);
    press(&mut app, KeyCode::Enter);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "missions"
    );
    assert!(app.world().resource::<Frontend>().campaign);
    assert!(app.world().resource::<Match>().screen == Screen::Menu);
    press(&mut app, KeyCode::Enter);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "deploy"
    );
    assert!(app.world().resource::<Match>().screen == Screen::Menu);
    press(&mut app, KeyCode::Enter);
    let game = app.world().resource::<Match>();
    assert!(
        game.screen == Screen::Game,
        "page={} notice={}",
        app.world().resource::<original_ui::OriginalUi>().page,
        app.world().resource::<Frontend>().notice
    );
    assert!(!game.match_id.is_empty());
    assert_eq!(game.world.config.score_limit, 7);
    assert_eq!(game.world.config.heroes[0].name, "Wesley");
    assert!(
        path.exists(),
        "Normal match starts only after its ID is saved"
    );
    drop(app);
    cleanup(&path);
}

#[test]
fn protected_save_refuses_normal_deploy_and_keeps_the_failure_visible() {
    let (mut app, path) = fixture(Screen::Menu);
    std::fs::write(&path, br#"{"version":999}"#).unwrap();
    app.insert_resource(SaveGame(profile::ProfileStore::load_at(&path)));
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Enter);
    assert!(app.world().resource::<Match>().screen == Screen::Menu);
    assert!(
        app.world()
            .resource::<Frontend>()
            .notice
            .starts_with("Unable to save progress:")
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        r#"{"version":999}"#
    );
    drop(app);
    cleanup(&path);
}

#[test]
fn custom_squad_code_ui_rejects_invalid_deploy_and_loads_imported_opponents() {
    let (mut app, path) = fixture(Screen::Menu);
    press(&mut app, KeyCode::KeyC);
    click_menu(&mut app, Vec2::new(711., 389.));
    assert!(app.world().resource::<Frontend>().custom.use_squad_code);
    press(&mut app, KeyCode::Enter);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "custom"
    );
    assert!(
        app.world()
            .resource::<Frontend>()
            .notice
            .contains("Invalid squad code")
    );
    let code = squad_code::encode(&app.world().resource::<SaveGame>().0.profile).unwrap();
    app.world_mut().resource_mut::<Frontend>().custom.squad_code = code;
    press(&mut app, KeyCode::Enter);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "deploy"
    );
    press(&mut app, KeyCode::Enter);
    let game = app.world().resource::<Match>();
    assert!(game.screen == Screen::Game);
    assert_eq!(game.world.config.enemy_team_size, 1);
    assert_eq!(game.world.config.heroes[1].name, "EnemySquad 1");
    drop(app);
    cleanup(&path);
}

#[test]
fn active_cinematic_owns_input_and_cannot_deploy_or_navigate_under_overlay() {
    let (mut app, path) = fixture(Screen::Menu);
    let mut player = cinematics::CinematicPlayer::default();
    player.play_intro();
    app.insert_resource(player);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::KeyH);
    press(&mut app, KeyCode::Escape);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "title"
    );
    assert!(
        app.world()
            .resource::<cinematics::CinematicPlayer>()
            .is_active()
    );
    assert!(!app.world().resource::<Match>().input.fire);
    assert!(app.world().resource::<Match>().match_id.is_empty());
    drop(app);
    cleanup(&path);
}

#[test]
fn paid_slots_own_keyboard_focus_and_settle_after_source_ticks() {
    let (mut app, path) = fixture(Screen::Menu);
    app.world_mut()
        .resource_mut::<original_ui::OriginalUi>()
        .page = "store".into();
    let spin = app
        .world_mut()
        .resource_mut::<SaveGame>()
        .0
        .start_slot_spin()
        .unwrap();
    for key in [
        KeyCode::KeyH,
        KeyCode::KeyC,
        KeyCode::Escape,
        KeyCode::Enter,
    ] {
        press(&mut app, key);
    }
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "store"
    );
    assert_eq!(
        app.world()
            .resource::<SaveGame>()
            .0
            .profile
            .slot_spin
            .as_ref()
            .unwrap()
            .id,
        spin.id
    );
    app.world_mut()
        .run_system_once(original_ui::advance_slots)
        .unwrap();
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs(6));
    app.world_mut()
        .run_system_once(original_ui::advance_slots)
        .unwrap();
    assert!(
        app.world()
            .resource::<SaveGame>()
            .0
            .profile
            .slot_spin
            .is_none()
    );
    let after = app.world().resource::<SaveGame>().0.profile.credits;
    app.world_mut()
        .run_system_once(original_ui::advance_slots)
        .unwrap();
    assert_eq!(app.world().resource::<SaveGame>().0.profile.credits, after);
    drop(app);
    cleanup(&path);
}

#[test]
fn custom_modifier_settings_reach_the_real_world_without_changing_campaign() {
    let (mut app, path) = fixture(Screen::Menu);
    {
        let mut menu = app.world_mut().resource_mut::<Frontend>();
        menu.campaign = false;
        menu.custom.modifier = "clips".into();
        menu.custom.difficulty = 6;
        menu.custom.enemies = 3;
        menu.custom.score = 50;
    }
    let root = app.world().resource::<Options>().asset_root.clone();
    let map: MapDef = read_json(root.join("derived/scripts/factory.json"));
    let mut world = load_world(&root, &map);
    configure_world(
        &mut world,
        &map,
        app.world().resource::<Frontend>(),
        app.world().resource::<SaveGame>(),
        app.world().resource::<Options>(),
    );
    assert_eq!(world.config.custom_modifier, "clips");
    assert_eq!(world.config.score_limit, 50);
    assert_eq!(world.config.enemy_team_size, 3);
    assert_eq!(world.units.len(), 4);
    assert_eq!(world.config.bot_difficulty, 1.);
    assert!(
        world
            .config
            .heroes
            .iter()
            .skip(1)
            .all(|hero| hero.level >= 24 && hero.level <= 35)
    );
    // Enemy teams are re-rolled on every setup (MatchSettings.as:283-300), so
    // disarm the bots: this test only covers Pack Mule's reload.
    for unit in world.units.iter_mut().skip(1) {
        unit.ammo = 0;
        unit.spare_ammo = 0;
    }
    let spare = world.units[0].spare_ammo;
    world.units[0].ammo = 0;
    let mut reloaded = false;
    for _ in 0..120 {
        // A random bot could still kill the captain inside the reload window.
        // Pickups cap health at its maximum, so top it up on every tick.
        world.units[0].hp = 1e6;
        world.step(Input {
            reload: true,
            ..default()
        });
        if world.units[0].ammo > 0 {
            reloaded = true;
            break;
        }
    }
    assert!(
        reloaded,
        "Pack Mule must reload an empty magazine in the integrated world"
    );
    assert_eq!(
        world.units[0].spare_ammo, spare,
        "Pack Mule must retain its spare ammo on reload"
    );
    {
        let mut menu = app.world_mut().resource_mut::<Frontend>();
        menu.campaign = true;
        menu.mission = 0;
    }
    configure_world(
        &mut world,
        &map,
        app.world().resource::<Frontend>(),
        app.world().resource::<SaveGame>(),
        app.world().resource::<Options>(),
    );
    assert!(world.config.custom_modifier.is_empty() || world.config.custom_modifier == "none");
    assert_eq!(world.config.score_limit, 7);
    assert_eq!(world.config.enemy_team_size, 1);
    drop(app);
    cleanup(&path);
}

#[test]
fn mission_deploy_saves_the_source_squad_limit_before_starting_the_world() {
    let (mut app, path) = fixture(Screen::Menu);
    {
        let mut save = app.world_mut().resource_mut::<SaveGame>();
        let second = save.0.recruit_hero("eng", "Second").unwrap();
        save.0.set_squad(vec![1, second]).unwrap();
    }
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Enter);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "deploy"
    );
    assert_eq!(app.world().resource::<SaveGame>().0.profile.squad, vec![1]);
    assert_eq!(profile::ProfileStore::load_at(&path).profile.squad, vec![1]);
    press(&mut app, KeyCode::Enter);
    let game = app.world().resource::<Match>();
    assert!(game.screen == Screen::Game);
    assert_eq!(game.hero_ids, vec![1]);
    assert_eq!(game.world.config.team_size, 1);
    drop(app);
    cleanup(&path);
}

#[test]
fn continuing_custom_or_daily_results_returns_to_campaign_missions() {
    for daily in [false, true] {
        let (mut app, path) = fixture(Screen::Results);
        {
            let mut menu = app.world_mut().resource_mut::<Frontend>();
            menu.campaign = false;
            menu.custom.score = 50;
            menu.daily = daily.then(|| profile::daily_descriptor("20261030").unwrap());
        }
        win(&mut app);
        app.world_mut().resource_mut::<Match>().end_ticks = END_SCREEN_TICKS;
        press(&mut app, KeyCode::Enter);
        assert!(app.world().resource::<Match>().screen == Screen::Results);
        // PostGame's counters must finish before Continue becomes available.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(60));
        app.world_mut()
            .run_system_once(original_ui::animate_progress)
            .unwrap();
        press(&mut app, KeyCode::Enter);
        let menu = app.world().resource::<Frontend>();
        assert!(
            menu.campaign,
            "Continue must match the campaign mission list it displays"
        );
        assert!(menu.daily.is_none());
        assert_eq!(
            app.world().resource::<original_ui::OriginalUi>().page,
            "missions"
        );
        assert!(app.world().resource::<Match>().screen == Screen::Menu);
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Enter);
        let game = app.world().resource::<Match>();
        assert!(game.screen == Screen::Game);
        assert_eq!(game.world.config.score_limit, 7);
        assert_eq!(game.world.config.enemy_team_size, 1);
        drop(app);
        cleanup(&path);
    }
}

fn win(app: &mut App) {
    let mut game = app.world_mut().resource_mut::<Match>();
    let team = game.world.units[game.world.controlled_unit].team;
    game.world.outcome = sfh_core::MatchOutcome::Winner { team, unit: None };
}

/// PostGame.as:345-360 moves SD.curStage to the stage a first win unlocks and
/// SD.as:355 selects the newest stage when the save is loaded. Without it the
/// Deploy page of the one-hero first mission has no Start button.
#[test]
fn a_first_win_selects_the_unlocked_mission_and_so_does_a_restart() {
    let (mut app, path) = fixture(Screen::Results);
    {
        let mut save = app.world_mut().resource_mut::<SaveGame>();
        save.0.recruit_hero("eng", "Second").unwrap();
        let id = save.0.allocate_match_id().unwrap();
        let result = profile::MatchResult {
            won: true,
            mission: Some(0),
            difficulty: 1,
            ..default()
        };
        let reward = save.0.record_match(&id, result).unwrap();
        app.world_mut().resource_mut::<Match>().reward = reward;
    }
    app.world_mut().resource_mut::<Frontend>().campaign = true;
    assert_eq!(app.world().resource::<Frontend>().mission, 0);
    win(&mut app);
    app.world_mut().resource_mut::<Match>().end_ticks = END_SCREEN_TICKS;
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.world().resource::<Frontend>().mission, 1);

    // A save that still names the first mission, as older builds left it.
    let mut store = profile::ProfileStore::load_at(&path);
    store.set_mission(0).unwrap();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let menu = Frontend::load(&root, &store.profile, &Options::default());
    assert_eq!(menu.mission, 1);
    drop(app);
    cleanup(&path);
}

/// The second mission starts once the empty slot next to the captain is filled.
#[test]
fn the_second_mission_starts_after_adding_the_new_hero() {
    let (mut app, path) = fixture(Screen::Menu);
    let second = {
        let mut save = app.world_mut().resource_mut::<SaveGame>();
        save.0.profile.campaign[0].best_difficulty = 1;
        save.0.recruit_hero("eng", "Second").unwrap()
    };
    {
        let mut menu = app.world_mut().resource_mut::<Frontend>();
        menu.campaign = true;
        menu.mission = 1;
    }
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Enter);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "deploy"
    );
    click_menu(&mut app, Vec2::new(245., 450.));
    click_menu(&mut app, Vec2::new(82., 539.));
    assert_eq!(
        app.world().resource::<SaveGame>().0.profile.squad,
        vec![1, second]
    );
    click_menu(&mut app, Vec2::new(400., 550.));
    let game = app.world().resource::<Match>();
    assert!(game.screen == Screen::Game);
    assert_eq!(game.world.config.team_size, 2);
    drop(app);
    cleanup(&path);
}

#[test]
fn replaying_an_old_mission_keeps_it_selected() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let path = dir.join(format!("sfh-replay-mission-{}.json", std::process::id()));
    let mut store = profile::ProfileStore::load_at(&path);
    let mut win = |mission| {
        store.set_mission(mission).unwrap();
        let id = store.allocate_match_id().unwrap();
        let result = profile::MatchResult {
            won: true,
            mission: Some(mission),
            difficulty: 1,
            ..default()
        };
        store.record_match(&id, result).unwrap();
        store.profile.settings.selected_mission
    };
    assert_eq!([win(0), win(1), win(0)], [1, 2, 0]);
    // Mission 4 unlocks challenge 5 and mission 6; the source selects the last.
    assert_eq!([win(2), win(3), win(4)], [3, 5, 4]);
    cleanup(&path);
}

#[test]
fn lost_match_skips_postgame_and_returns_to_missions() {
    // Game.as destroy(): only hud.won reaches PostGame; a loss starts Menu.
    let (mut app, path) = fixture(Screen::Results);
    assert!(!app.world().resource::<Match>().world.player_won());
    press(&mut app, KeyCode::Enter);
    assert!(app.world().resource::<Match>().screen == Screen::Results);
    app.world_mut().resource_mut::<Match>().end_ticks = END_SCREEN_TICKS;
    press(&mut app, KeyCode::Enter);
    assert!(app.world().resource::<Match>().screen == Screen::Menu);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "missions"
    );
    drop(app);
    cleanup(&path);
}

#[test]
fn end_timeline_cannot_be_skipped_by_shortcuts_or_the_old_continue_location() {
    for won in [false, true] {
        let (mut app, path) = fixture(Screen::Results);
        if won {
            win(&mut app);
        }
        for key in [KeyCode::Enter, KeyCode::Escape, KeyCode::KeyH] {
            press(&mut app, key);
            assert!(app.world().resource::<Match>().screen == Screen::Results);
            assert!(
                !app.world()
                    .resource::<original_ui::OriginalUi>()
                    .results_finished()
            );
        }
        click_menu(&mut app, Vec2::new(400., 520.));
        assert!(app.world().resource::<Match>().screen == Screen::Results);
        let mut texts = app.world_mut().query::<&Text2d>();
        assert!(!texts.iter(app.world()).any(|t| t.0 == "CONTINUE"));
        drop(app);
        cleanup(&path);
    }
}

#[test]
fn hero_mod_slots_open_their_inventory_category_and_equip_the_correct_kind() {
    fn settle_menu(app: &mut App) {
        app.world_mut()
            .run_system_once(original_ui::animate_progress)
            .unwrap();
        app.world_mut()
            .run_system_once(original_ui::render)
            .unwrap();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(2));
        app.world_mut()
            .run_system_once(original_ui::animate_progress)
            .unwrap();
    }
    let (mut app, path) = fixture(Screen::Menu);
    {
        let mut save = app.world_mut().resource_mut::<SaveGame>();
        for (index, armor) in [false, true].into_iter().enumerate() {
            let definition = profile::attachment_catalog()
                .iter()
                .find(|item| item.armor == armor)
                .unwrap();
            save.0.profile.attachments.push(profile::AttachmentItem {
                id: 900 + index as u64,
                perk_id: definition.id.clone(),
            });
        }
    }
    for (armor, x, expected) in [(false, 620., 900), (true, 735., 901)] {
        app.world_mut()
            .resource_mut::<original_ui::OriginalUi>()
            .page = "heroes".into();
        click_menu(&mut app, Vec2::new(x, 420.));
        // Menu.as box_right gun/armor box -> heroesInv filtered to that kind;
        // clicking a box equips it and returns to Heroes.
        assert_eq!(
            app.world().resource::<original_ui::OriginalUi>().page,
            "heroesInv"
        );
        settle_menu(&mut app);
        click_menu(&mut app, Vec2::new(278., 103.));
        assert_eq!(
            app.world().resource::<original_ui::OriginalUi>().page,
            "heroes"
        );
        let hero = app
            .world()
            .resource::<SaveGame>()
            .0
            .profile
            .hero(1)
            .unwrap();
        assert_eq!(
            if armor {
                hero.armor_mod
            } else {
                hero.weapon_mod
            },
            Some(expected)
        );
    }
    let saved = profile::ProfileStore::load_at(&path);
    assert_eq!(saved.profile.hero(1).unwrap().weapon_mod, Some(900));
    assert_eq!(saved.profile.hero(1).unwrap().armor_mod, Some(901));
    drop(app);
    cleanup(&path);
}

#[test]
fn deploy_picker_captain_and_remove_change_the_persisted_squad() {
    let (mut app, path) = fixture(Screen::Menu);
    let (second, third) = {
        let mut save = app.world_mut().resource_mut::<SaveGame>();
        let second = save.0.recruit_hero("eng", "Second").unwrap();
        let third = save.0.recruit_hero("eng", "Reserve").unwrap();
        save.0.set_squad(vec![1, second]).unwrap();
        (second, third)
    };
    let mut daily = profile::daily_descriptor("20261030").unwrap();
    daily.team1 = 3;
    app.world_mut().resource_mut::<Frontend>().daily = Some(daily);
    app.world_mut()
        .resource_mut::<original_ui::OriginalUi>()
        .page = "deploy".into();
    click_menu(&mut app, Vec2::new(550., 450.));
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "deploy"
    );
    // Existing squad members are dimmed/disabled in the source picker.
    click_menu(&mut app, Vec2::new(30., 539.));
    assert_eq!(
        app.world().resource::<SaveGame>().0.profile.squad,
        vec![1, second]
    );
    // The hidden idle Start button must not launch underneath the roster.
    click_menu(&mut app, Vec2::new(400., 550.));
    assert!(app.world().resource::<Match>().screen == Screen::Menu);
    click_menu(&mut app, Vec2::new(135., 539.));
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "deploy"
    );
    assert_eq!(
        app.world().resource::<SaveGame>().0.profile.squad,
        vec![1, second, third]
    );
    click_menu(&mut app, Vec2::new(245., 300.));
    assert_eq!(
        app.world().resource::<SaveGame>().0.profile.squad,
        vec![second, 1, third]
    );
    click_menu(&mut app, Vec2::new(575., 515.));
    assert_eq!(
        app.world().resource::<SaveGame>().0.profile.squad,
        vec![second, 1]
    );
    // Menu.as bt_remove also empties the captain slot (SD.squad[0] = -1):
    // the plate asks for a captain, bt_start hides and the save keeps a
    // valid captain until one is chosen.
    click_menu(&mut app, Vec2::new(424., 515.));
    assert_eq!(
        app.world().resource::<SaveGame>().0.profile.squad,
        vec![second, 1]
    );
    click_menu(&mut app, Vec2::new(400., 550.));
    assert!(app.world().resource::<Match>().screen == Screen::Menu);
    // bt_change opens the picker for the empty captain slot; a tile fills it.
    click_menu(&mut app, Vec2::new(400., 470.));
    click_menu(&mut app, Vec2::new(135., 539.));
    assert_eq!(
        app.world().resource::<SaveGame>().0.profile.squad,
        vec![third, 1]
    );
    assert_eq!(
        profile::ProfileStore::load_at(&path).profile.squad,
        vec![third, 1]
    );
    drop(app);
    cleanup(&path);
}

#[test]
fn dismiss_keeps_the_roster_until_the_confirmation_action_is_clicked() {
    let (mut app, path) = fixture(Screen::Menu);
    let recruit = app
        .world_mut()
        .resource_mut::<SaveGame>()
        .0
        .recruit_hero("eng", "Second")
        .unwrap();
    // Menu.as:976: bt_dismiss needs stages.length > 3.
    for mission in &mut app
        .world_mut()
        .resource_mut::<SaveGame>()
        .0
        .profile
        .campaign[..3]
    {
        mission.best_difficulty = 1;
    }
    app.world_mut()
        .resource_mut::<original_ui::OriginalUi>()
        .page = "heroes".into();
    click_menu(&mut app, Vec2::new(740., 480.));
    assert!(
        app.world()
            .resource::<SaveGame>()
            .0
            .profile
            .hero(recruit)
            .is_some()
    );
    assert!(
        profile::ProfileStore::load_at(&path)
            .profile
            .hero(recruit)
            .is_some()
    );
    click_menu(&mut app, Vec2::new(450., 466.));
    assert!(
        app.world()
            .resource::<SaveGame>()
            .0
            .profile
            .hero(recruit)
            .is_some()
    );
    // A confirmation coordinate after cancel must have no dismiss action.
    click_menu(&mut app, Vec2::new(335., 466.));
    assert!(
        app.world()
            .resource::<SaveGame>()
            .0
            .profile
            .hero(recruit)
            .is_some()
    );
    click_menu(&mut app, Vec2::new(740., 480.));
    finish_prompt(&mut app);
    click_menu(&mut app, Vec2::new(335., 466.));
    assert!(
        app.world()
            .resource::<SaveGame>()
            .0
            .profile
            .hero(recruit)
            .is_none()
    );
    assert!(
        profile::ProfileStore::load_at(&path)
            .profile
            .hero(recruit)
            .is_none()
    );
    drop(app);
    cleanup(&path);
}

#[test]
fn dismiss_confirmation_owns_keyboard_focus_and_blocks_background_actions() {
    let (mut app, path) = fixture(Screen::Menu);
    app.world_mut()
        .resource_mut::<SaveGame>()
        .0
        .recruit_hero("eng", "Second")
        .unwrap();
    // Menu.as:976: bt_dismiss needs stages.length > 3.
    for mission in &mut app
        .world_mut()
        .resource_mut::<SaveGame>()
        .0
        .profile
        .campaign[..3]
    {
        mission.best_difficulty = 1;
    }
    app.world_mut()
        .resource_mut::<original_ui::OriginalUi>()
        .page = "heroes".into();
    let original_hero = app.world().resource::<SaveGame>().0.profile.selected_hero;
    click_menu(&mut app, Vec2::new(740., 480.));
    app.world_mut().resource_mut::<Frontend>().campaign = true;
    for key in [KeyCode::KeyC, KeyCode::KeyI, KeyCode::Enter] {
        press(&mut app, key);
        assert_eq!(
            app.world().resource::<original_ui::OriginalUi>().page,
            "heroes"
        );
        assert!(app.world().resource::<Frontend>().campaign);
        assert_eq!(app.world().resource::<SaveGame>().0.profile.heroes.len(), 2);
    }
    // Clicking an underlying portrait must never switch or remove a hero.
    click_menu(&mut app, Vec2::new(20., 535.));
    assert_eq!(
        app.world().resource::<SaveGame>().0.profile.selected_hero,
        original_hero
    );
    assert_eq!(app.world().resource::<SaveGame>().0.profile.heroes.len(), 2);
    click_menu(&mut app, Vec2::new(740., 480.));
    press(&mut app, KeyCode::Escape);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "heroes"
    );
    // Escape cancels; a later click at the old confirmation location is inert.
    click_menu(&mut app, Vec2::new(320., 355.));
    assert_eq!(app.world().resource::<SaveGame>().0.profile.heroes.len(), 2);
    click_menu(&mut app, Vec2::new(740., 480.));
    finish_prompt(&mut app);
    // GetItem fire frame 171 uses the original bt_fire, y448.35..485.35.
    click_menu(&mut app, Vec2::new(335., 466.));
    assert_eq!(app.world().resource::<SaveGame>().0.profile.heroes.len(), 1);
    assert!(
        profile::ProfileStore::load_at(&path)
            .profile
            .hero(original_hero)
            .is_none()
    );
    drop(app);
    cleanup(&path);
}

#[test]
fn source_custom_arrow_hitboxes_cycle_both_directions_without_overlapping_controls() {
    let (mut app, path) = fixture(Screen::Menu);
    press(&mut app, KeyCode::KeyC);
    {
        let mut menu = app.world_mut().resource_mut::<Frontend>();
        menu.mode = 0;
        menu.custom.score = 10;
        menu.score_override = None;
        menu.custom.difficulty = 1;
    }
    let campaign_tier = app.world().resource::<Frontend>().difficulty;
    click_menu(&mut app, Vec2::new(606., 145.));
    assert_eq!(app.world().resource::<Frontend>().mode_id(), "tgg");
    click_menu(&mut app, Vec2::new(768., 145.));
    assert_eq!(app.world().resource::<Frontend>().mode_id(), "tdm");
    app.world_mut().resource_mut::<Frontend>().custom.score = 10;
    click_menu(&mut app, Vec2::new(606., 187.));
    assert_eq!(app.world().resource::<Frontend>().custom_score(), 100);
    click_menu(&mut app, Vec2::new(768., 187.));
    assert_eq!(app.world().resource::<Frontend>().custom_score(), 10);
    click_menu(&mut app, Vec2::new(636., 444.));
    assert_eq!(app.world().resource::<Frontend>().custom.difficulty, 6);
    click_menu(&mut app, Vec2::new(768., 444.));
    let menu = app.world().resource::<Frontend>();
    assert_eq!(menu.custom.difficulty, 1);
    assert_eq!(menu.difficulty, campaign_tier);
    assert_eq!(menu.mode_id(), "tdm");
    assert_eq!(menu.custom_score(), 10);
    assert!(app.world().resource::<Match>().screen == Screen::Menu);
    drop(app);
    cleanup(&path);
}

#[test]
fn campaign_route_selects_unlocked_source_nodes_and_ignores_locked_nodes() {
    let (mut app, path) = fixture(Screen::Menu);
    app.world_mut()
        .resource_mut::<SaveGame>()
        .0
        .profile
        .campaign[0]
        .best_difficulty = 1;
    press(&mut app, KeyCode::Enter);
    let catalog: serde_json::Value =
        serde_json::from_str(include_str!("../../../assets/derived/scripts/ui.json")).unwrap();
    let point = |index: usize| {
        let node = &catalog["campaign"]["nodes"][index];
        Vec2::new(
            10.45 + node["x"].as_f64().unwrap() as f32,
            102. + node["y"].as_f64().unwrap() as f32,
        )
    };
    assert!(
        app.world()
            .resource::<SaveGame>()
            .0
            .profile
            .mission_unlocked(1)
    );
    assert!(
        !app.world()
            .resource::<SaveGame>()
            .0
            .profile
            .mission_unlocked(2)
    );
    click_menu(&mut app, point(1));
    assert_eq!(app.world().resource::<Frontend>().mission, 1);
    click_menu(&mut app, point(2));
    assert_eq!(app.world().resource::<Frontend>().mission, 1);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "missions"
    );
    drop(app);
    cleanup(&path);
}

#[test]
fn source_recruit_modal_cancel_and_once_per_day_hire_persist() {
    let (mut app, path) = fixture(Screen::Menu);
    app.world_mut()
        .resource_mut::<original_ui::OriginalUi>()
        .preview_flow("recruit");
    click_menu(&mut app, Vec2::new(450., 466.));
    assert_eq!(app.world().resource::<SaveGame>().0.profile.heroes.len(), 1);
    app.world_mut()
        .resource_mut::<original_ui::OriginalUi>()
        .preview_flow("recruit");
    // Nothing answers while the spinner turns (GetItem frames 138-147).
    app.world_mut()
        .run_system_once(original_ui::render)
        .unwrap();
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.world().resource::<SaveGame>().0.profile.heroes.len(), 1);
    finish_prompt(&mut app);
    click_menu(&mut app, Vec2::new(335., 466.));
    assert_eq!(app.world().resource::<SaveGame>().0.profile.heroes.len(), 2);
    assert_eq!(
        profile::ProfileStore::load_at(&path).profile.last_hire_day,
        Some(1)
    );
    app.world_mut()
        .resource_mut::<original_ui::OriginalUi>()
        .preview_flow("recruit");
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.world().resource::<SaveGame>().0.profile.heroes.len(), 2);
    assert!(app.world().resource::<Match>().screen == Screen::Menu);
    drop(app);
    cleanup(&path);
}
#[test]
fn recruit_tile_disappears_for_the_hired_day_and_returns_on_the_next_day() {
    let (mut app, path) = fixture(Screen::Menu);
    {
        let mut save = app.world_mut().resource_mut::<SaveGame>();
        save.0.profile.credits = 25_000;
        save.0.profile.unlocked_classes = ["eli", "eng", "gun", "jug", "med", "mer", "nin", "sni"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        for mission in save.0.profile.campaign.iter_mut().take(3) {
            mission.best_difficulty = 1;
        }
        for (class, name) in [
            ("med", "Test Medic"),
            ("gun", "Test Gunslinger"),
            ("sni", "Test Sniper"),
        ] {
            save.0.recruit_hero(class, name).unwrap();
        }
        let before = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../artifacts/recruit-end-ui-before-profile.json");
        std::fs::write(before, serde_json::to_vec_pretty(&save.0.profile).unwrap()).unwrap();
    }
    press(&mut app, KeyCode::KeyH);
    let render = app.world_mut().register_system(original_ui::render);
    app.world_mut().run_system(render).unwrap();
    let catalog: serde_json::Value = read_json(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/derived/scripts/ui_panels.json"),
    );
    let image = catalog["screens"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "hero_recruit_tile")
        .unwrap()["image"]
        .as_str()
        .unwrap()
        .to_string();
    let recruit = app.world().resource::<AssetServer>().load::<Image>(image);
    let mut images = app.world_mut().query::<&Sprite>();
    assert!(images.iter(app.world()).any(|s| s.image == recruit));
    app.world_mut()
        .resource_mut::<SaveGame>()
        .0
        .hire_random_hero()
        .unwrap();
    assert_eq!(app.world().resource::<SaveGame>().0.profile.heroes.len(), 5);
    app.world_mut()
        .resource_mut::<SaveGame>()
        .0
        .dismiss_reward(false)
        .unwrap();
    let after = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../artifacts/recruit-end-ui-after-profile.json");
    std::fs::write(
        after,
        serde_json::to_vec_pretty(&app.world().resource::<SaveGame>().0.profile).unwrap(),
    )
    .unwrap();
    // A new render after the actual hire must remove both art and its hit.
    app.world_mut()
        .resource_mut::<original_ui::OriginalUi>()
        .preview_flow("heroes");
    press(&mut app, KeyCode::KeyH);
    app.world_mut().run_system(render).unwrap();
    assert!(!images.iter(app.world()).any(|s| s.image == recruit));
    app.world_mut().resource_mut::<SaveGame>().0.profile.day += 1;
    let next = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../artifacts/recruit-end-ui-next-day-profile.json");
    std::fs::write(
        next,
        serde_json::to_vec_pretty(&app.world().resource::<SaveGame>().0.profile).unwrap(),
    )
    .unwrap();
    press(&mut app, KeyCode::KeyH);
    app.world_mut().run_system(render).unwrap();
    assert!(images.iter(app.world()).any(|s| s.image == recruit));
    drop(app);
    cleanup(&path);
}
#[test]
fn source_options_reset_requires_explicit_confirmation_and_back_returns() {
    let (mut app, path) = fixture(Screen::Menu);
    press(&mut app, KeyCode::Enter);
    click_menu(&mut app, Vec2::new(36., 585.));
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "options"
    );
    click_menu(&mut app, Vec2::new(540., 510.));
    press(&mut app, KeyCode::Enter);
    // Enter never confirms this destructive action.
    assert!(app.world().resource::<original_ui::OriginalUi>().page == "options");
    press(&mut app, KeyCode::Escape);
    click_menu(&mut app, Vec2::new(540., 510.));
    // Menu's inline bt_deleteyes is at x335.85..425.85, y500.05..519.05.
    click_menu(&mut app, Vec2::new(380., 510.));
    assert_eq!(app.world().resource::<SaveGame>().0.profile.credits, 400);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "title"
    );
    press(&mut app, KeyCode::Enter);
    click_menu(&mut app, Vec2::new(36., 585.));
    click_menu(&mut app, Vec2::new(85., 585.));
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "missions"
    );
    drop(app);
    cleanup(&path);
}

fn start_paused_match(app: &mut App) {
    {
        let mut game = app.world_mut().resource_mut::<Match>();
        game.match_id = "pause-test".into();
        let start = game.world.config.start_delay_ticks;
        while game.world.tick < start {
            game.world.step(Input::default());
        }
    }
    press(app, KeyCode::Escape);
    assert!(app.world().resource::<Match>().paused);
}

#[test]
fn quitting_from_pause_is_silent_and_never_fires() {
    let (mut app, path) = fixture(Screen::Game);
    start_paused_match(&mut app);
    let ammo = app.world().resource::<Match>().world.units[0].ammo;
    let tick = app.world().resource::<Match>().world.tick;
    // Hud.as:475-481 Quit -> Confirm/Cancel; 464-471 Confirm -> Game.destroy.
    click_menu(&mut app, Vec2::new(605., 472.));
    let (confirm, sounds) = app
        .world()
        .resource::<original_ui::OriginalUi>()
        .pause_state();
    assert!(confirm);
    assert!(
        sounds.is_empty(),
        "Hud pause buttons play no cue: {sounds:?}"
    );
    app.insert_resource(ButtonInput::<MouseButton>::default());
    app.world_mut().run_system_once(collect_input).unwrap();
    click_menu(&mut app, Vec2::new(190., 472.));
    let (_, sounds) = app
        .world()
        .resource::<original_ui::OriginalUi>()
        .pause_state();
    assert!(sounds.is_empty(), "Confirm plays no cue: {sounds:?}");
    // The confirming click is still held for a few frames.
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .clear();
    for _ in 0..3 {
        app.world_mut().run_system_once(collect_input).unwrap();
    }
    let game = app.world().resource::<Match>();
    assert!(game.screen == Screen::Menu);
    assert!(!game.input.fire && !game.queued_fire);
    assert_eq!(game.world.units[0].ammo, ammo);
    assert_eq!(game.world.tick, tick);
    drop(app);
    cleanup(&path);
}

#[test]
fn resume_click_is_silent_and_held_button_never_fires() {
    let (mut app, path) = fixture(Screen::Game);
    start_paused_match(&mut app);
    click_menu(&mut app, Vec2::new(190., 472.));
    let (_, sounds) = app
        .world()
        .resource::<original_ui::OriginalUi>()
        .pause_state();
    assert!(sounds.is_empty(), "Resume plays no cue: {sounds:?}");
    assert!(!app.world().resource::<Match>().paused);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .clear();
    app.world_mut().run_system_once(collect_input).unwrap();
    assert!(!app.world().resource::<Match>().input.fire);
    // Escape closing the pause with the mouse held must not fire either.
    press(&mut app, KeyCode::Escape);
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::Escape);
    let mut mouse = ButtonInput::default();
    mouse.press(MouseButton::Left);
    mouse.clear();
    app.insert_resource(keys);
    app.insert_resource(mouse);
    app.world_mut().run_system_once(collect_input).unwrap();
    assert!(!app.world().resource::<Match>().paused);
    app.insert_resource(ButtonInput::<KeyCode>::default());
    app.world_mut().run_system_once(collect_input).unwrap();
    let game = app.world().resource::<Match>();
    assert!(!game.input.fire && !game.queued_fire);
    drop(app);
    cleanup(&path);
}

#[test]
fn escape_goes_up_one_level_from_a_sub_page() {
    let (mut app, path) = fixture(Screen::Menu);
    for (page, campaign, parent) in [
        ("heroesInv", true, "heroes"),
        ("workshopInv", true, "workshop"),
        ("deploy", true, "missions"),
        ("deploy", false, "custom"),
        ("custom", false, "missions"),
        ("medals", true, "missions"),
        ("heroes", true, "title"),
    ] {
        app.world_mut().resource_mut::<Frontend>().campaign = campaign;
        app.world_mut()
            .resource_mut::<original_ui::OriginalUi>()
            .page = page.into();
        press(&mut app, KeyCode::Escape);
        assert_eq!(
            app.world().resource::<original_ui::OriginalUi>().page,
            parent,
            "Escape on {page}"
        );
    }
    drop(app);
    cleanup(&path);
}

#[test]
fn escape_on_the_title_asks_before_quitting_and_starts_on_cancel() {
    let exits = |app: &App| app.world().resource::<Messages<AppExit>>().len();
    let open = |app: &App| {
        app.world()
            .resource::<original_ui::OriginalUi>()
            .dialog
            .is_some()
    };
    let (mut app, path) = fixture(Screen::Menu);
    app.init_resource::<Messages<AppExit>>();
    press(&mut app, KeyCode::Escape);
    assert!(open(&app), "Escape on the title opens the question");
    press(&mut app, KeyCode::Escape);
    assert!(!open(&app), "a second Escape only closes it");
    press(&mut app, KeyCode::Escape);
    press(&mut app, KeyCode::Enter);
    assert!(!open(&app), "Enter starts on Cancel");
    assert_eq!(exits(&app), 0);
    // Menu shortcuts stay blocked while the question is open.
    press(&mut app, KeyCode::Escape);
    press(&mut app, KeyCode::KeyH);
    assert_eq!(
        app.world().resource::<original_ui::OriginalUi>().page,
        "title"
    );
    press(&mut app, KeyCode::ArrowRight);
    press(&mut app, KeyCode::Enter);
    assert_eq!(exits(&app), 1);
    drop(app);
    cleanup(&path);
}
