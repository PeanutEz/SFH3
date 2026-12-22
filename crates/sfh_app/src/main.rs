use bevy::{
    app::AppExit,
    audio::Volume,
    camera::{ScalingMode, Viewport},
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
        mouse::MouseWheel,
    },
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::{Monitor, PrimaryMonitor, PrimaryWindow},
};
use serde::Deserialize;
use sfh_core::{
    ClassId, CollisionMask, Event, GameMode, HeroConfig, Input, MatchConfig, Pickup, PickupKind,
    Vec2 as Point, Waypoint, WaypointAction, WeaponId, World,
};
use std::{collections::HashMap, path::PathBuf};
mod asset_reader;
mod camera_motion;
mod cinematics;
mod clipboard;
mod effects;
mod frontend;
mod gameplay_actor;
mod hud_portraits;
#[cfg(test)]
mod input_tests;
mod map_decor;
mod mission_runtime;
mod music;
mod objectives;
mod original_ui;
mod profile;
mod radar;
mod ragdoll;
mod squad_code;
mod startup_error;
mod weapon_presentation;
use frontend::*;

#[derive(Resource, Default)]
struct Options {
    smoke: bool,
    demo: bool,
    start: bool,
    frames: Option<u64>,
    capture: Option<String>,
    asset_root: PathBuf,
    map: Option<String>,
    mode: Option<String>,
    score: Option<u32>,
    profile_path: Option<PathBuf>,
    seconds: Option<u64>,
    /// Repeat the enemy team and match randomness of an earlier match.
    match_seed: Option<u64>,
    menu_page: Option<String>,
    preview_item: Option<u64>,
    preview_pointer: Option<Vec2>,
    capture_event: Option<String>,
    /// Read-only capture fixture: streak/end or `status:fire+armor+heal`.
    preview_match: Option<String>,
}
#[derive(Deserialize)]
struct SpawnDef {
    x: f64,
    y: f64,
    #[serde(default)]
    id: String,
    #[serde(default)]
    team: usize,
}
#[derive(Deserialize)]
struct ObjectiveDef {
    /// The waypoint bots route to (NodeCtfFlag.id).
    #[serde(default)]
    id: String,
    x: f64,
    y: f64,
    #[serde(default)]
    team: usize,
}
#[derive(Deserialize)]
struct PickupDef {
    x: f64,
    y: f64,
    kind: String,
    respawn_seconds: f64,
}
#[derive(Deserialize)]
struct PickupArtDef {
    id: String,
    texture: String,
    width: f32,
    height: f32,
    pivot: [f32; 2],
    hover_offset_y: f32,
    bob_amplitude: f32,
}
#[derive(Deserialize)]
struct PickupCatalog {
    pickups: Vec<PickupArtDef>,
}
/// NodePickup (symbol 3066) ground art: pad/beams per colour and the rim.
#[derive(Deserialize, Clone)]
struct PickupNodeDef {
    texture: String,
    width: f32,
    height: f32,
    pivot: [f32; 2],
}
#[derive(Deserialize, Clone)]
struct PickupRimDef {
    texture: String,
    width: f32,
    height: f32,
    pivot: [f32; 2],
    placement: [f32; 6],
    ring_offset: [f32; 2],
    frames: u32,
    colors: HashMap<String, [u8; 3]>,
}
#[derive(Deserialize, Default)]
struct PickupNodeCatalog {
    #[serde(default)]
    nodes: HashMap<String, PickupNodeDef>,
    rim: Option<PickupRimDef>,
}
#[derive(Resource)]
struct PickupNodes {
    nodes: HashMap<String, (PickupNodeDef, Handle<Image>)>,
    rim: Option<(PickupRimDef, Handle<Image>)>,
}
#[derive(Component)]
struct PickupNode(usize);
/// Squashed rim placement; its child sprite spins (sprite 3034).
#[derive(Component)]
struct PickupRim {
    index: usize,
    frame: f32,
}
#[derive(Component)]
struct PickupRimSprite;
/// NodePickup frame label for a pickup kind.
fn pickup_node_colour(kind: &str) -> &'static str {
    if kind.starts_with("ammo") {
        "yellow"
    } else if kind.starts_with("armor") {
        "white"
    } else {
        "green"
    }
}
struct PickupVisual {
    definition: PickupArtDef,
    image: Handle<Image>,
}
#[derive(Deserialize)]
struct WaypointDef {
    id: String,
    x: f64,
    y: f64,
    #[serde(default)]
    connectors: Vec<String>,
}
#[derive(Deserialize)]
struct ActionDef {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    action: String,
    #[serde(default)]
    connectors: Vec<String>,
}
#[derive(Deserialize)]
struct BackgroundDef {
    image: String,
    layer: String,
    width: f32,
    height: f32,
    origin: [f32; 2],
    #[serde(default)]
    usebox_width: f32,
    #[serde(default)]
    usebox_height: f32,
}
#[derive(Deserialize)]
struct MapDef {
    #[serde(default)]
    id: String,
    width: u32,
    height: u32,
    visual: String,
    mask: String,
    spawns: Vec<SpawnDef>,
    waypoints: Vec<WaypointDef>,
    #[serde(default)]
    actions: Vec<ActionDef>,
    #[serde(default)]
    backgrounds: Vec<BackgroundDef>,
    #[serde(default)]
    ctf_flags: Vec<ObjectiveDef>,
    #[serde(default)]
    holdpoints: Vec<ObjectiveDef>,
    #[serde(default)]
    pickups: Vec<PickupDef>,
}
#[derive(Deserialize, Clone)]
struct Clip {
    frames: Vec<usize>,
    #[serde(rename = "loop", default)]
    looping: bool,
}
#[derive(Deserialize, Clone)]
struct Pose {
    head: [f32; 2],
    shoulder: [f32; 2],
}
#[derive(Deserialize, Clone)]
struct PartDef {
    texture: String,
    #[serde(default)]
    atlas: Option<String>,
    width: u32,
    height: u32,
    pivot: [f32; 2],
    #[serde(default)]
    columns: u32,
    #[serde(default)]
    rows: u32,
}
#[derive(Deserialize, Clone)]
struct CharacterDef {
    atlas: String,
    cell_width: u32,
    cell_height: u32,
    columns: u32,
    pivot: [f32; 2],
    animations: HashMap<String, Clip>,
    frames: Vec<Pose>,
    head: PartDef,
    front_arm: PartDef,
    back_arm: PartDef,
}
#[derive(Deserialize)]
struct CharacterEntry {
    id: String,
    manifest: String,
}
#[derive(Deserialize)]
struct CharacterCatalog {
    characters: Vec<CharacterEntry>,
}
#[derive(Deserialize)]
struct HeadDef {
    frame: u32,
    texture: String,
}
#[derive(Deserialize)]
struct HeadCatalog {
    heads: Vec<HeadDef>,
}
struct CharacterArt {
    definition: CharacterDef,
    body: Handle<Image>,
    atlas: Handle<TextureAtlasLayout>,
    head: Handle<Image>,
}
#[derive(Deserialize, Clone)]
struct WeaponDef {
    id: String,
    #[serde(default)]
    source_id: String,
    front_arm: PartDef,
    back_arm: PartDef,
    animations: HashMap<String, Clip>,
    sounds: HashMap<String, String>,
}
#[derive(Deserialize)]
struct WeaponCatalog {
    weapons: Vec<WeaponDef>,
}
#[derive(Deserialize)]
struct ClassWeapons {
    id: String,
    weapons: Vec<WeaponDef>,
}
#[derive(Deserialize)]
struct ClassWeaponCatalog {
    classes: Vec<ClassWeapons>,
}
struct WeaponArt {
    definition: WeaponDef,
    front: Sprite,
    back: Sprite,
    shot: Option<Handle<AudioSource>>,
    reload: Option<Handle<AudioSource>>,
}
#[derive(Resource)]
struct Content {
    map: MapDef,
    character: CharacterDef,
    map_image: Handle<Image>,
    body: Handle<Image>,
    /// Held so the layout stays loaded.
    #[allow(dead_code)]
    atlas: Handle<TextureAtlasLayout>,
    weapons: HashMap<String, WeaponArt>,
    pickups: HashMap<String, PickupVisual>,
    characters: HashMap<String, CharacterArt>,
    character_definitions: HashMap<String, CharacterDef>,
    class_arms: HashMap<String, WeaponArt>,
    class_arm_definitions: HashMap<String, HashMap<String, WeaponDef>>,
    heads: HashMap<u32, Handle<Image>>,
}
impl Content {
    fn weapon(&self, u: &sfh_core::Unit) -> &WeaponArt {
        let name = weapon_key(u.loadout[u.weapon_slot]);
        self.class_arms
            .get(&format!(
                "{}_color{}|{name}",
                u.hero.class.id(),
                u.hero.color
            ))
            .or_else(|| {
                self.class_arms
                    .get(&format!("{}|{name}", u.hero.class.id()))
            })
            .unwrap_or_else(|| &self.weapons[name])
    }
    fn actor(&self, u: &sfh_core::Unit) -> &CharacterArt {
        self.characters
            .get(&self.actor_key(u))
            .unwrap_or_else(|| self.characters.get("eng").expect("Engineer art"))
    }
    fn actor_key(&self, u: &sfh_core::Unit) -> String {
        [
            format!(
                "{}_{}",
                u.hero.class.id(),
                u.hero.body_frame + u.hero.color.saturating_sub(1)
            ),
            format!("{}_{}", u.hero.class.id(), u.hero.body_frame),
            u.hero.class.id().to_string(),
        ]
        .into_iter()
        .find(|key| self.character_definitions.contains_key(key))
        .unwrap_or_else(|| "eng".to_string())
    }
}
#[derive(Resource)]
struct Match {
    world: World,
    screen: Screen,
    paused: bool,
    camera: Point,
    pointer: Vec2,
    pointer_inside: bool,
    input: Input,
    queued_fire: bool,
    /// True while the mouse hold that dismissed the pause menu is still down;
    /// the click that pressed Resume must not pull the trigger.
    suppress_fire: bool,
    muted: bool,
    frame: u64,
    captured: bool,
    match_id: String,
    reward: Option<profile::MatchReward>,
    reward_before: Option<profile::Profile>,
    killfeed: String,
    killfeed_until: u64,
    hero_ids: Vec<u64>,
    raw_xp: Vec<u64>,
    achievements: profile::MatchAchievementStats,
    /// Hud.as head click: squad member viewed while the player is dead,
    /// confirmed by bt_select before it becomes human-controlled.
    spectate: Option<usize>,
    /// Game.script for `extra.developers`; None when the mission has no script.
    developers_stage: Option<u8>,
    speech: Option<mission_runtime::Speech>,
    /// Ticks simulated since the match ended (Hud end frames 101-251).
    end_ticks: u32,
    /// Mission `extra.tut1`/`tut2` script: (kind, stage, current HUD frame).
    tutorial: Option<(u8, u8, Option<&'static str>)>,
    /// Arena.setFocus on a dead unit: its ragdoll torso (dead.rdBody).
    corpse_focus: Option<Point>,
    /// Hud prevSong/nextSong clicks waiting for music::update.
    song_step: i32,
    /// Hud txt_song; None when the mission forces a song (MatchSettings.useSong).
    song_title: Option<String>,
    /// Unit.displayExp this tick: (victim position, EXP) for the human's kills.
    exp_popups: Vec<(Point, u64)>,
}
impl Match {
    /// The arena remains alive beneath Hud's end timeline until Game.destroy.
    fn arena_visible(&self) -> bool {
        self.screen == Screen::Game
            || (self.screen == Screen::Results && self.end_ticks < END_SCREEN_TICKS)
    }
}
/// Hud "start" label (frame 9) to frame70 startGame.
const START_DELAY_TICKS: u64 = 61;
/// Hud frame101 InitEnd to frame251 EndGame (Game.destroy).
const END_SCREEN_TICKS: u32 = 150;
#[derive(Resource)]
struct SaveGame(profile::ProfileStore);
#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Menu,
    Game,
    Results,
}
#[derive(Component)]
struct MainCamera;
#[derive(Component)]
struct MapArt;
#[derive(Component)]
struct BackgroundArt(usize);
#[derive(Component)]
struct Body(usize);
#[derive(Component)]
struct Attachment {
    unit: usize,
    kind: PartKind,
}
#[derive(Clone, Copy)]
enum PartKind {
    Head,
    FrontArm,
    BackArm,
}
#[derive(Component)]
struct Health(usize);
#[derive(Component)]
struct HealthBg(usize);
#[derive(Component)]
struct Crosshair;
/// Aimer (symbol3722) child: 0..4 line1..line4, 4 circle.
#[derive(Component)]
struct AimerPart(u8);
#[derive(Component)]
struct TracerArt;
#[derive(Component)]
struct PickupArt(usize);
#[derive(Component)]
struct ScreenOverlay;
// Presentation approximation: a rigid articulated pose, not the original Box2D ragdoll.
#[derive(Component)]
struct CorpseActor {
    pos: Point,
    vel: Point,
    rotation: f32,
    spin: f32,
    age: u32,
}
#[derive(Component)]
struct Label(LabelKind);
#[derive(Clone, Copy)]
enum LabelKind {
    Title,
    Subtitle,
    Action,
    Hint,
    Score,
    Ammo,
    Status,
    Help,
    Profile,
    MapChoice,
    ModeChoice,
    ModeDescription,
    Difficulty,
    Campaign,
    Notice,
    Navigation,
    Objective,
    Scoreboard,
    Killfeed,
}

fn render_plugin() -> bevy::render::RenderPlugin {
    use bevy::render::settings::{Backends, WgpuSettings};
    let mut render_settings = WgpuSettings::default();
    if cfg!(target_os = "windows") && Backends::from_env().is_none() {
        // On the tested Radeon 780M driver, DX12 draws menu sprites using
        // incorrect transforms. Vulkan renders the same assets correctly.
        render_settings.backends = Some(Backends::VULKAN);
    }
    bevy::render::RenderPlugin {
        render_creation: render_settings.into(),
        ..default()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut options = Options::default();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--smoke-test" => {
                options.smoke = true;
                options.demo = true;
            }
            "--demo" => options.demo = true,
            "--menu-page" => {
                i += 1;
                options.menu_page = args.get(i).cloned();
            }
            "--preview-item" => {
                i += 1;
                options.preview_item = args.get(i).and_then(|value| value.parse().ok());
            }
            "--preview-match" => {
                i += 1;
                options.preview_match = args.get(i).cloned();
                options.menu_page = Some("hud".into());
            }
            "--capture-event" => {
                i += 1;
                options.capture_event = args.get(i).cloned();
            }
            "--preview-pointer" => {
                i += 1;
                options.preview_pointer = args.get(i).and_then(|value| {
                    let (x, y) = value.split_once(',')?;
                    let point = Vec2::new(x.parse().ok()?, y.parse().ok()?);
                    (point.is_finite()
                        && (0.0..=800.0).contains(&point.x)
                        && (0.0..=600.0).contains(&point.y))
                    .then_some(point)
                });
            }
            "--start" => options.start = true,
            "--frames" => {
                i += 1;
                options.frames = args.get(i).and_then(|x| x.parse().ok());
            }
            "--capture" => {
                i += 1;
                options.capture = args.get(i).cloned();
            }
            "--asset-root" | "--assets" => {
                i += 1;
                options.asset_root = args.get(i).map(PathBuf::from).unwrap_or_default();
            }
            "--map" => {
                i += 1;
                options.map = args.get(i).cloned();
            }
            "--mode" => {
                i += 1;
                options.mode = args.get(i).cloned();
            }
            "--score" => {
                i += 1;
                options.score = args.get(i).and_then(|s| s.parse().ok());
            }
            "--seconds" => {
                i += 1;
                options.seconds = args.get(i).and_then(|s| s.parse().ok());
            }
            "--match-seed" => {
                i += 1;
                options.match_seed = args.get(i).and_then(|s| s.parse().ok());
            }
            "--profile" => {
                i += 1;
                options.profile_path = args.get(i).map(PathBuf::from);
            }
            "--help" | "-h" => {
                println!(
                    "SFH3 Rust\n--demo --smoke-test --frames N --capture PATH --asset-root PATH\n--start --map ID --mode ID --score N --seconds N --match-seed N --profile PATH\nA/D move, W/Space jump, S crouch, mouse aim/fire, R reload, Q switch, Esc/P pause, M mute, Tab scoreboard.\nMenu: click tabs/items, H heroes, I inventory, S store, W workshop, C custom, arrows map/mode, F difficulty, Enter select/deploy. E killstreak, 1-5 squad, [/] music. Pause/results: H menu."
                );
                return;
            }
            _ => {}
        }
        i += 1;
    }
    if let [_, option, message] = args.as_slice()
        && option == startup_error::SHOW_ERROR
    {
        startup_error::show(message.clone(), render_plugin());
        return;
    }
    if options.asset_root.as_os_str().is_empty() {
        // A portable build must use the assets shipped with that executable,
        // even when a shortcut starts it from an older SFH3 installation.
        // A macOS app keeps them in Contents/Resources.
        let exe = std::env::current_exe().unwrap_or_default();
        options.asset_root = ["assets", "../Resources/assets"]
            .into_iter()
            .filter_map(|place| Some(exe.parent()?.join(place)))
            .find(|path| path.is_dir())
            .unwrap_or_else(|| "assets".into());
    }
    options.asset_root = std::fs::canonicalize(&options.asset_root).unwrap_or(options.asset_root);
    let missing = startup_error::missing_assets(&options.asset_root);
    if !missing.is_empty() {
        let message = startup_error::missing_assets_message(&options.asset_root, &missing);
        eprintln!("{message}");
        // Scripted runs must fail at once instead of waiting for a person.
        if !options.smoke && options.capture.is_none() && options.frames.is_none() {
            startup_error::show(message, render_plugin());
        }
        std::process::exit(1);
    }
    if !options.smoke && options.capture.is_none() && options.frames.is_none() {
        startup_error::show_window_on_failure();
    }
    if options.smoke && options.frames.is_none() {
        options.frames = Some(240);
    }
    if options.capture.is_some() && options.frames.is_none() {
        options.frames = Some(240);
    }
    if options.preview_match.is_some() {
        assert!(
            options.capture.is_some() && options.profile_path.is_some(),
            "--preview-match requires --capture and an explicit fixture --profile"
        );
    }
    let asset_path = options.asset_root.to_string_lossy().into_owned();
    println!("SFH_ASSETS {asset_path}");
    let store = options
        .profile_path
        .as_ref()
        .map(|p| profile::ProfileStore::load_at(p.clone()))
        .unwrap_or_else(profile::ProfileStore::load);
    println!("SFH_PROFILE {}", store.path().display());
    App::new()
        .add_plugins(asset_reader::WholeFileAssets(options.asset_root.clone()))
        .insert_resource(SaveGame(store))
        .insert_resource(options)
        .insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.1)))
        .insert_resource(Time::<Fixed>::from_hz(30.0))
        .add_plugins(
            DefaultPlugins
                .set(render_plugin())
                .set(AssetPlugin {
                    file_path: asset_path,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Strike Force Heroes 3 — Rust".into(),
                        resolution: (1000, 750).into(),
                        resizable: true,
                        // Below this the stage text cannot be read.
                        resize_constraints: WindowResizeConstraints {
                            min_width: 640.,
                            min_height: 480.,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(hud_portraits::HudPortraitPlugin)
        .add_plugins(cinematics::CinematicsPlugin)
        .add_plugins(original_ui::title_ui::TitlePlugin)
        .add_systems(Startup, (setup, radar::setup))
        .add_systems(Startup, start_cinematics.after(setup))
        .add_systems(Update, fit_monitor)
        .add_systems(PreUpdate, (viewport, collect_input).chain())
        .init_resource::<camera_motion::CameraMotion>()
        // Menu transitions: undo last frame's motion first, re-apply after Update.
        .init_resource::<original_ui::ui_motion::UiMotion>()
        .add_systems(First, original_ui::ui_motion::restore)
        .add_systems(
            Update,
            original_ui::ui_motion::remember_hover.after(original_ui::render),
        )
        .add_systems(
            PostUpdate,
            (
                original_ui::ui_motion::apply,
                original_ui::ui_theme::fit_text.after(bevy::sprite::update_text2d_layout),
            )
                .chain()
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .init_resource::<original_ui::gameplay_ui::killfeed::Feed>()
        .add_systems(
            FixedUpdate,
            (
                simulate,
                effects::collect,
                original_ui::gameplay_ui::killfeed::collect,
                camera_motion::update,
                advance_corpses,
                ragdoll::advance,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                ensure_character_art,
                ensure_class_arms,
                (present, map_decor::present).chain(),
                squad_preview_background,
                gameplay_actor::present,
                show_menu,
                original_ui::on_demand::stream,
                original_ui::animate_progress,
                original_ui::advance_slots,
                original_ui::render,
                original_ui::hud,
                original_ui::gameplay_ui::killfeed::draw,
                radar::draw,
                original_ui::gameplay_ui::draw,
                present_corpses,
                ragdoll::present,
                present_pickups,
                effects::present,
                objectives::present,
                (
                    music::update,
                    music::fade,
                    original_ui::medal_popup,
                    original_ui::play_ui_sounds,
                    original_ui::expire_menu_notice,
                    original_ui::title_play_fade,
                    original_ui::end_fade,
                    original_ui::gameplay_ui::draw_health_bars,
                    apply_quality,
                    smoke_capture,
                )
                    .chain(),
            )
                .chain(),
        )
        .run();
}

/// Game.as:142 / Hud qual button: Main.STAGE.quality low/medium/high is
/// Flash anti-aliasing; the closest runtime equivalent is camera MSAA.
fn apply_quality(
    mut commands: Commands,
    save: Res<SaveGame>,
    cameras: Query<(Entity, Option<&bevy::render::view::Msaa>), With<MainCamera>>,
) {
    use bevy::render::view::Msaa;
    let wanted = match save.0.profile.settings.graph_quality {
        0 => Msaa::Off,
        1 => Msaa::Sample2,
        _ => Msaa::Sample4,
    };
    for (entity, current) in &cameras {
        if current != Some(&wanted) {
            commands.entity(entity).insert(wanted);
        }
    }
}

fn start_cinematics(
    options: Res<Options>,
    save: Res<SaveGame>,
    mut player: ResMut<cinematics::CinematicPlayer>,
) {
    match options.menu_page.as_deref() {
        Some("intro") => player.play_intro(),
        Some("ending") => player.play_ending(),
        Some("rollingcredits") => player.play_credits(),
        None if !options.start
            && !options.smoke
            && !options.demo
            && save.0.profile.slot_spin.is_none()
            && save.0.profile.slot_prize.is_none() =>
        {
            player.play_intro()
        }
        _ => {}
    }
}
fn read_json<T: for<'a> Deserialize<'a>>(path: PathBuf) -> T {
    try_read_json(&path).unwrap_or_else(|problem| startup_error::fail(problem))
}
fn try_read_json<T: for<'a> Deserialize<'a>>(path: &std::path::Path) -> Result<T, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("Invalid {}: {e}", path.display()))
}
fn xy(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x - 400., 300. - y, z)
}
fn color(r: f32, g: f32, b: f32) -> Color {
    Color::srgb(r, g, b)
}
fn wrap_angle(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
// Flash adds each complete UnitMC to the display list. Keep all four parts
// together when soldiers overlap, rather than putting every back arm behind
// every other soldier's body.
fn actor_depth(unit: usize, part: u8) -> f32 {
    9. + unit as f32 * 0.4 + part as f32 * 0.1
}

fn head_rotation(aim: f32, body: f32, facing_left: bool) -> f32 {
    let forward = if facing_left {
        std::f32::consts::PI
    } else {
        0.
    };
    body + wrap_angle(aim - body - forward) * 0.6
}
fn body_frame(character: &CharacterDef, name: &str, tick: u32, crouch: bool) -> usize {
    let alias = match name {
        "run1" => "run",
        "runback1" => "runback",
        "duck" => "crouch",
        _ => name,
    };
    let clip = character
        .animations
        .get(name)
        .or_else(|| character.animations.get(alias))
        .or_else(|| {
            character
                .animations
                .get(if crouch { "crouch" } else { "idle" })
        });
    clip.filter(|c| !c.frames.is_empty())
        .map(|c| {
            c.frames[if c.looping {
                tick as usize % c.frames.len()
            } else {
                (tick as usize).min(c.frames.len() - 1)
            }]
        })
        .unwrap_or(0)
}
fn label(
    commands: &mut Commands,
    font: &Handle<Font>,
    text: &str,
    size: f32,
    x: f32,
    y: f32,
    kind: LabelKind,
) {
    commands.spawn((
        Text2d::new(text),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(Color::WHITE),
        TextLayout::justify(Justify::Center),
        xy(x, y, 95.),
        Label(kind),
    ));
}

/// Reads a map and builds its arena. Takes 5-26 ms for the 13 maps (measured on
/// one PC), so it runs inside the frame that starts the match.
fn load_map(root: &std::path::Path, manifest: &str) -> Result<(MapDef, World), String> {
    let map: MapDef = try_read_json(&root.join(manifest))?;
    let world = try_load_world(root, &map)?;
    Ok((map, world))
}
/// An original script for tests that compare with it. `SFH3_datas` is not in
/// git, so those comparisons are skipped where the folder is missing.
#[cfg(test)]
fn original_script(name: &str) -> Option<String> {
    let path = format!(
        "{}/../../SFH3_datas/scripts/{name}.as",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).ok();
    if text.is_none() {
        println!("skipped: SFH3_datas/scripts/{name}.as is not on this machine");
    }
    text
}
#[cfg(test)]
fn load_world(root: &std::path::Path, map: &MapDef) -> World {
    try_load_world(root, map).unwrap()
}
fn try_load_world(root: &std::path::Path, map: &MapDef) -> Result<World, String> {
    let path = root.join(&map.mask);
    let img = image::open(&path)
        .map_err(|e| format!("Cannot read {}: {e}", path.display()))?
        .into_rgba8();
    if img.dimensions() != (map.width, map.height) {
        return Err(format!("Invalid {}: wrong picture size", path.display()));
    }
    let mask = CollisionMask::new(map.width, map.height, img.into_raw());
    // Arena.spawns holds team-0 nodes; spawnsT1/T2 are CTF-only (Unit.getSpawnNode).
    let shared: Vec<_> = map.spawns.iter().filter(|s| s.team == 0).collect();
    let spawns = if shared.is_empty() {
        map.spawns.iter().collect()
    } else {
        shared
    }
    .into_iter()
    .map(|s| Point { x: s.x, y: s.y })
    .collect();
    let waypoints = map
        .waypoints
        .iter()
        .map(|w| Waypoint {
            id: w.id.clone(),
            pos: Point { x: w.x, y: w.y },
            connections: w.connectors.clone(),
            actions: map
                .actions
                .iter()
                .filter(|a| a.connectors.iter().any(|id| id == &w.id))
                .map(|a| WaypointAction {
                    pos: Point { x: a.x, y: a.y },
                    size: Point {
                        x: a.width,
                        y: a.height,
                    },
                    action: a.action.clone(),
                })
                .collect(),
        })
        .collect();
    let mut world = World::new(mask, spawns, waypoints);
    world.set_spawn_waypoints(
        map.spawns
            .iter()
            .map(|spawn| (Point::new(spawn.x, spawn.y), spawn.id.clone()))
            .collect(),
    );
    Ok(world)
}
fn weapon_id(id: &str) -> WeaponId {
    WeaponId::from_name(profile::source_weapon_id(id))
        .unwrap_or_else(|| panic!("Weapon '{id}' has no gameplay definition"))
}
fn weapon_key(id: WeaponId) -> &'static str {
    id.name()
}
fn configure_world(
    world: &mut World,
    map: &MapDef,
    menu: &Frontend,
    save: &SaveGame,
    options: &Options,
) {
    let mode = GameMode::from_id(menu.mode_id()).unwrap_or(GameMode::TeamDeathmatch);
    let mission = menu.selected_mission();
    let allies = menu
        .daily
        .as_ref()
        .map(|d| d.team1)
        .or_else(|| mission.map(|m| m.team1))
        .unwrap_or(save.0.profile.squad.len())
        .min(save.0.profile.squad.len())
        .clamp(1, 5);
    let allies = if !menu.campaign && menu.daily.is_none() && !mode.is_team() {
        1
    } else {
        allies
    };
    let enemies = menu
        .daily
        .as_ref()
        .map(|d| d.team2)
        .or_else(|| mission.map(|m| m.team2))
        .unwrap_or_else(|| {
            menu.custom_opponents()
                .map_or(menu.custom.enemies, |s| s.len())
        })
        .clamp(1, if mode.is_team() { 5 } else { 10 - allies });
    let seed = options
        .match_seed
        .unwrap_or_else(mission_runtime::next_match_seed);
    if !options.demo && !options.smoke {
        info!("Match seed {seed}; --match-seed {seed} repeats its enemy team and randomness");
    }
    let heroes = if options.demo || options.smoke {
        // Captures with --demo/--smoke-test keep a stable roster seed.
        mission_runtime::roster_with_seed(
            menu,
            &save.0.profile,
            allies,
            enemies,
            mission_runtime::capture_seed(menu),
        )
    } else {
        // MatchSettings.setupMatch rebuilds the enemy team on every deploy
        // (UT.rand/UT.randEl = Math.random), so each match gets a new seed.
        mission_runtime::roster_with_seed(menu, &save.0.profile, allies, enemies, seed)
    };
    let mut config = MatchConfig {
        mode,
        score_limit: menu
            .score_override
            .or_else(|| menu.daily.as_ref().map(|d| d.score))
            .or_else(|| mission.map(|m| m.score).filter(|s| *s > 0))
            .unwrap_or(mode.default_score()),
        team_size: allies,
        enemy_team_size: enemies,
        bot_difficulty: if !menu.campaign && menu.daily.is_none() {
            1.
        } else {
            [0.45, 0.7, 1.0][menu.difficulty]
        },
        // Source matches end only on score (MatchSettings.as); --seconds is a test timeout.
        time_limit_ticks: options.seconds.map(|s| s.max(1).saturating_mul(30)),
        starting_weapon: weapon_id(&save.0.profile.equipped_weapon),
        heroes,
        weapon_timings: read_json::<WeaponCatalog>(
            options.asset_root.join("derived/scripts/weapons.json"),
        )
        .weapons
        .iter()
        .map(|w| sfh_core::WeaponTiming {
            weapon: weapon_id(&w.source_id),
            fire_ticks: w
                .animations
                .get("fire")
                .map(|c| c.frames.len() as u32)
                .unwrap_or(0),
            reload_ticks: w
                .animations
                .get("reload")
                .map(|c| c.frames.len() as u32)
                .unwrap_or(0),
        })
        .collect(),
        gun_game_variant: match mission.and_then(|m| m.extra["gungame"].as_str()) {
            Some("reverse") => sfh_core::GunGameVariant::Reverse,
            Some("rocket") => sfh_core::GunGameVariant::Rocket,
            _ => sfh_core::GunGameVariant::Standard,
        },
        start_delay_ticks: START_DELAY_TICKS,
        campaign: menu.campaign && menu.daily.is_none(),
        // Flash Math.random differs every match; demo/smoke stay reproducible.
        seed: (!options.demo && !options.smoke).then(|| mission_runtime::match_seed(seed, 1)),
        ..Default::default()
    };
    custom_runtime::apply_match_config(menu, &save.0.profile, &mut config);
    world.configure(config);
    let mut flags = [world.flags[0].home, world.flags[1].home];
    if map.ctf_flags.len() >= 2 {
        let a = map
            .ctf_flags
            .iter()
            .find(|f| f.team == 1)
            .unwrap_or(&map.ctf_flags[0]);
        let b = map
            .ctf_flags
            .iter()
            .find(|f| f.team == 2)
            .unwrap_or(&map.ctf_flags[1]);
        flags = [Point::new(a.x, a.y), Point::new(b.x, b.y)];
        if !a.id.is_empty() && !b.id.is_empty() {
            world.set_flag_waypoints([a.id.clone(), b.id.clone()]);
        }
    }
    world.set_objectives(
        flags,
        map.holdpoints
            .iter()
            .map(|p| Point::new(p.x, p.y))
            .collect(),
    );
    world.set_team_spawns([
        map.spawns
            .iter()
            .filter(|s| s.team == 1)
            .map(|s| Point::new(s.x, s.y))
            .collect(),
        map.spawns
            .iter()
            .filter(|s| s.team == 2)
            .map(|s| Point::new(s.x, s.y))
            .collect(),
    ]);
    for warning in world.config.source_warnings() {
        warn!("{warning}");
    }
    world.set_pickups(
        map.pickups
            .iter()
            .map(|p| {
                let mut pickup = Pickup::new(
                    Point::new(p.x, p.y),
                    PickupKind::from_id(p.kind.trim_start_matches('$'))
                        .unwrap_or_else(|| panic!("Unknown source pickup '{}'", p.kind)),
                    (p.respawn_seconds * 30.) as u32,
                );
                pickup.ground = !p.kind.starts_with('$');
                pickup
            })
            .collect(),
    );
}
fn spawn_terrain(
    commands: &mut Commands,
    assets: &AssetServer,
    map: &MapDef,
    image: Handle<Image>,
) {
    commands.spawn((Sprite::from_image(image), Transform::default(), MapArt));
    for (index, bg) in map.backgrounds.iter().enumerate() {
        commands.spawn((
            Sprite::from_image(assets.load(bg.image.clone())),
            Transform::default(),
            MapArt,
            BackgroundArt(index),
        ));
    }
}
fn arm_sprite(
    assets: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    part: &PartDef,
) -> Sprite {
    if let Some(path) = &part.atlas {
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(part.width, part.height),
            part.columns,
            part.rows,
            None,
            None,
        ));
        Sprite::from_atlas_image(assets.load(path.clone()), TextureAtlas { layout, index: 0 })
    } else {
        Sprite::from_image(assets.load(part.texture.clone()))
    }
}
fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    options: Res<Options>,
    mut save: ResMut<SaveGame>,
) {
    let mut menu = Frontend::load(&options.asset_root, &save.0.profile, &options);
    if let Some(warning) = &save.0.warning {
        warn!("{warning}");
    }
    let (map, mut world) = load_map(&options.asset_root, &menu.selected_map().manifest)
        .unwrap_or_else(|problem| startup_error::fail(problem));
    let character: CharacterDef =
        read_json(options.asset_root.join("derived/scripts/character.json"));
    configure_world(&mut world, &map, &menu, &save, &options);
    let map_image: Handle<Image> = assets.load(map.visual.clone());
    let body: Handle<Image> = assets.load(character.atlas.clone());
    let max_index = character
        .animations
        .values()
        .flat_map(|a| a.frames.iter())
        .copied()
        .max()
        .unwrap_or(0);
    let rows = (max_index as u32 / character.columns) + 1;
    let atlas = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::new(character.cell_width, character.cell_height),
        character.columns,
        rows,
        None,
        None,
    ));

    let optional_sound = |path: &str| -> Option<Handle<AudioSource>> {
        options
            .asset_root
            .join(path)
            .exists()
            .then(|| assets.load(path.to_string()))
    };
    let font_path = "derived/fonts/QTypeSquare-Bold.ttf";
    let font = if options.asset_root.join(font_path).exists() {
        assets.load(font_path)
    } else {
        warn!("Original font unavailable; UI uses fallback font");
        Handle::default()
    };
    let catalog: WeaponCatalog = read_json(options.asset_root.join("derived/scripts/weapons.json"));
    let weapons = catalog
        .weapons
        .into_iter()
        .map(|definition| {
            let shot = definition
                .sounds
                .get("shot")
                .and_then(|p| optional_sound(p));
            let reload = definition
                .sounds
                .get("reload")
                .and_then(|p| optional_sound(p));
            let front = arm_sprite(&assets, &mut layouts, &definition.front_arm);
            let back = arm_sprite(&assets, &mut layouts, &definition.back_arm);
            (
                if definition.source_id.is_empty() {
                    weapon_id(&definition.id).name().into()
                } else {
                    definition.source_id.clone()
                },
                WeaponArt {
                    definition,
                    front,
                    back,
                    shot,
                    reload,
                },
            )
        })
        .collect();
    let pickup_catalog: PickupCatalog =
        read_json(options.asset_root.join("derived/scripts/pickups.json"));
    let node_catalog: PickupNodeCatalog =
        read_json(options.asset_root.join("derived/scripts/pickups.json"));
    commands.insert_resource(PickupNodes {
        nodes: node_catalog
            .nodes
            .into_iter()
            .map(|(colour, def)| {
                let image = assets.load(def.texture.clone());
                (colour, (def, image))
            })
            .collect(),
        rim: node_catalog.rim.map(|def| {
            let image = assets.load(def.texture.clone());
            (def, image)
        }),
    });
    let pickups = pickup_catalog
        .pickups
        .into_iter()
        .map(|definition| {
            let image = assets.load(definition.texture.clone());
            (definition.id.clone(), PickupVisual { definition, image })
        })
        .collect();
    let character_catalog: CharacterCatalog =
        read_json(options.asset_root.join("derived/scripts/characters.json"));
    let character_definitions: HashMap<String, CharacterDef> = character_catalog
        .characters
        .into_iter()
        .map(|entry| {
            let definition: CharacterDef = read_json(options.asset_root.join(entry.manifest));
            (entry.id, definition)
        })
        .collect();
    // Keep one existing Engineer atlas as the loading fallback. The other
    // source costumes are approximately88MB each when decoded and must only
    // be requested for actors that are actually in the active match.
    let fallback = character_definitions
        .get("eng")
        .expect("Engineer definition")
        .clone();
    let fallback_head = assets.load(fallback.head.texture.clone());
    let characters = HashMap::from([(
        "eng".to_string(),
        CharacterArt {
            definition: fallback,
            body: body.clone(),
            atlas: atlas.clone(),
            head: fallback_head,
        },
    )]);
    let class_catalog: ClassWeaponCatalog = read_json(
        options
            .asset_root
            .join("derived/scripts/class_weapons.json"),
    );
    let class_arm_definitions = class_catalog
        .classes
        .into_iter()
        .map(|c| {
            (
                c.id,
                c.weapons
                    .into_iter()
                    .map(|w| (w.source_id.clone(), w))
                    .collect(),
            )
        })
        .collect();
    let heads = read_json::<HeadCatalog>(options.asset_root.join("derived/scripts/heads.json"))
        .heads
        .into_iter()
        .map(|h| (h.frame, assets.load(h.texture)))
        .collect();
    let content = Content {
        map,
        character,
        map_image: map_image.clone(),
        body: body.clone(),
        atlas: atlas.clone(),

        weapons,
        pickups,
        characters,
        character_definitions,
        class_arms: HashMap::new(),
        class_arm_definitions,
        heads,
    };
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: 800.,
                height: 600.,
            },
            ..OrthographicProjection::default_2d()
        }),
        MainCamera,
    ));
    spawn_terrain(&mut commands, &assets, &content.map, map_image);
    for unit in 0..10 {
        commands.spawn((
            Sprite::from_atlas_image(
                body.clone(),
                TextureAtlas {
                    layout: atlas.clone(),
                    index: 0,
                },
            ),
            Transform::default(),
            Body(unit),
        ));
        for (kind, part) in [
            (PartKind::BackArm, &content.character.back_arm),
            (PartKind::Head, &content.character.head),
            (PartKind::FrontArm, &content.character.front_arm),
        ] {
            let sprite = arm_sprite(&assets, &mut layouts, part);
            commands.spawn((sprite, Transform::default(), Attachment { unit, kind }));
        }
        // Overhead bars are drawn by gameplay_ui::draw_health_bars.
    }
    commands.spawn((
        Sprite::from_color(Color::BLACK.with_alpha(0.72), Vec2::new(800., 600.)),
        xy(400., 300., 80.),
        ScreenOverlay,
    ));
    for part in 0..5u8 {
        let path = if part == 4 {
            "derived/images/ui_aimer_circle.png"
        } else {
            "derived/images/ui_aimer_line1.png"
        };
        commands.spawn((
            Sprite {
                image: assets.load(path),
                custom_size: Some(Vec2::splat(128.)),
                ..default()
            },
            xy(400., 300., 90.),
            Crosshair,
            AimerPart(part),
        ));
    }
    label(
        &mut commands,
        &font,
        "STRIKE FORCE",
        32.,
        400.,
        108.,
        LabelKind::Title,
    );
    label(
        &mut commands,
        &font,
        "HEROES 3",
        32.,
        400.,
        142.,
        LabelKind::Subtitle,
    );
    label(
        &mut commands,
        &font,
        "DEPLOY",
        22.,
        400.,
        444.,
        LabelKind::Action,
    );
    label(&mut commands, &font, "", 13., 400., 193., LabelKind::Hint);
    label(&mut commands, &font, "", 24., 400., 29., LabelKind::Score);
    label(&mut commands, &font, "", 20., 678., 552., LabelKind::Ammo);
    label(&mut commands, &font, "", 19., 127., 552., LabelKind::Status);
    label(
        &mut commands,
        &font,
        "A/D move   W/SPACE jump   S crouch   MOUSE fire   R reload   Q switch",
        12.,
        400.,
        580.,
        LabelKind::Help,
    );
    setup_menu(&mut commands, &font);
    commands.insert_resource(music::Music::load(&options.asset_root));
    commands.insert_resource(gameplay_actor::GameplayActors::load(
        &options.asset_root,
        &assets,
    ));
    commands.insert_resource(ragdoll::Ragdolls::load(&options.asset_root, &assets));
    let muted = save.0.profile.settings.muted;
    let match_id = if options.demo || !options.start {
        String::new()
    } else {
        save.0.allocate_match_id().unwrap_or_else(|e| {
            menu.notice = format!("SAVE: {e}");
            String::new()
        })
    };
    commands.insert_resource(map_decor::Scenery::load(&options.asset_root));
    commands.insert_resource(objectives::Objectives::load(
        &options.asset_root,
        &assets,
        &mut layouts,
    ));
    commands.insert_resource(effects::Effects::load(
        &options.asset_root,
        &assets,
        &mut layouts,
    ));
    let mut original = original_ui::OriginalUi::load(&options.asset_root, &assets);
    if options.menu_page.is_none()
        && (save.0.profile.slot_spin.is_some() || save.0.profile.slot_prize.is_some())
    {
        original.page = "store".into();
    }
    if let Some(page) = &options.menu_page {
        original.page = page.clone();
        if matches!(page.as_str(), "intro" | "ending" | "rollingcredits") {
            original.page = "title".into();
        }
        if page == "custom_code" {
            original.page = "custom".into();
            menu.custom.use_squad_code = true;
            menu.custom.squad_code = squad_code::encode(&save.0.profile).unwrap_or_default();
        }
        original.preview_flow(page);
        if page == "dismiss" {
            original.preview_dismiss(save.0.profile.selected_hero);
        }
        if page == "sellprompt" {
            original.preview_sell_prompt(&save.0.profile);
        }
        if page == "missions" {
            menu.campaign = true;
        } else if page == "custom" {
            menu.campaign = false;
            menu.daily = None;
        }
    }
    if let Some(item) = options.preview_item {
        original.preview_item(item, &save.0.profile);
    }
    original.dialog = save.0.problem_message().map(|(title, body)| {
        original_ui::dialog::Open::new(original_ui::dialog::Dialog::Notice { title, body })
    });
    // Queue the first page's art now so the loading screen waits for it.
    let first_page = original.page.clone();
    original.stream_art(&assets, Screen::Menu, &first_page);
    commands.insert_resource(original);
    commands.insert_resource(content);
    let camera = world
        .units
        .first()
        .map(|u| Point {
            x: (u.pos.x - 400.).max(0.),
            y: (u.pos.y - 300.).max(0.),
        })
        .unwrap_or_default();
    commands.insert_resource(menu);
    let hero_ids = save
        .0
        .profile
        .squad
        .iter()
        .take(world.config.team_size)
        .copied()
        .collect::<Vec<_>>();
    let raw_xp = vec![0; hero_ids.len()];
    commands.insert_resource(Match {
        world,
        screen: if options.menu_page.as_deref() == Some("postgame")
            || options.menu_page.as_deref() == Some("victory")
        {
            Screen::Results
        } else if options.demo
            || options.start
            || matches!(options.menu_page.as_deref(), Some("pause" | "scoreboard"))
        {
            Screen::Game
        } else {
            Screen::Menu
        },
        paused: options.menu_page.as_deref() == Some("pause"),
        camera,
        pointer: Vec2::new(400., 300.),
        pointer_inside: false,
        input: Input::default(),
        queued_fire: false,
        suppress_fire: false,
        muted,
        frame: 0,
        captured: false,
        match_id,
        reward: None,
        reward_before: None,
        killfeed: String::new(),
        killfeed_until: 0,
        hero_ids,
        raw_xp,
        achievements: Default::default(),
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
}

/// Largest share of the monitor the first window may take; the rest is for the
/// title bar and the taskbar.
const MONITOR_SHARE: Vec2 = Vec2::new(0.95, 0.83);

/// How much a new window must shrink to fit its monitor, if at all.
fn shrink_to_monitor(window: Vec2, monitor: Vec2) -> Option<f32> {
    let room = monitor * MONITOR_SHARE / window.max(Vec2::ONE);
    let scale = room.min_element();
    (scale > 0. && scale < 1.).then_some(scale)
}

/// The window opens at 1000x750 units, which at 150% scaling is taller than a
/// 1080p monitor.
fn fit_monitor(
    monitor: Query<&Monitor, Added<PrimaryMonitor>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let Ok(monitor) = monitor.single() else {
        return;
    };
    let size = window.resolution.physical_size().as_vec2();
    let room = Vec2::new(
        monitor.physical_width as f32,
        monitor.physical_height as f32,
    );
    if let Some(scale) = shrink_to_monitor(size, room) {
        let size = (size * scale).as_uvec2();
        window.resolution.set_physical_resolution(size.x, size.y);
        window.position = WindowPosition::Centered(MonitorSelection::Primary);
    }
}

#[cfg(test)]
#[test]
fn a_window_taller_than_the_monitor_shrinks_and_others_stay() {
    let screen = Vec2::new(1920., 1080.);
    assert_eq!(shrink_to_monitor(Vec2::new(1000., 750.), screen), None);
    let scale = shrink_to_monitor(Vec2::new(1500., 1125.), screen).unwrap();
    assert!((1125. * scale - 1080. * MONITOR_SHARE.y).abs() < 0.1);
    assert_eq!(shrink_to_monitor(Vec2::new(1000., 750.), Vec2::ZERO), None);
}

fn viewport(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut camera: Single<&mut Camera, With<MainCamera>>,
) {
    let size = window.resolution.physical_size();
    let scale = (size.x as f32 / 800.).min(size.y as f32 / 600.);
    // One window unit is one stage pixel, so text is rasterised at the size it
    // is shown at instead of being stretched.
    let scale = scale.max(0.1);
    if window.resolution.scale_factor() != scale {
        window.resolution.set_scale_factor_override(Some(scale));
    }
    let area =
        UVec2::new((800. * scale).round() as u32, (600. * scale).round() as u32).max(UVec2::ONE);
    camera.viewport = Some(Viewport {
        physical_position: (size.saturating_sub(area)) / 2,
        physical_size: area,
        ..default()
    });
}
fn ensure_character_art(
    mut content: ResMut<Content>,
    game: Res<Match>,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    save: Res<SaveGame>,
    ui: Res<original_ui::OriginalUi>,
    actors: Res<gameplay_actor::GameplayActors>,
) {
    if actors.enabled() {
        return;
    }
    let preview = if game.screen == Screen::Menu {
        original_ui::preview_units(&ui, &save.0.profile)
    } else {
        Vec::new()
    };
    let units = if game.screen == Screen::Game {
        &game.world.units
    } else {
        &preview
    };
    let active = units
        .iter()
        .map(|unit| content.actor_key(unit))
        .chain(std::iter::once("eng".to_string()))
        .collect::<std::collections::HashSet<_>>();
    content.characters.retain(|key, _| active.contains(key));
    for unit in units {
        let key = content.actor_key(unit);
        if content.characters.contains_key(&key) {
            continue;
        }
        let Some(definition) = content.character_definitions.get(&key).cloned() else {
            continue;
        };
        let body = assets.load(definition.atlas.clone());
        let head = assets.load(definition.head.texture.clone());
        let rows = definition
            .frames
            .len()
            .div_ceil(definition.columns as usize) as u32;
        let atlas = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(definition.cell_width, definition.cell_height),
            definition.columns,
            rows,
            None,
            None,
        ));
        content.characters.insert(
            key,
            CharacterArt {
                definition,
                body,
                atlas,
                head,
            },
        );
    }
}
fn ensure_class_arms(
    mut content: ResMut<Content>,
    game: Res<Match>,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    save: Res<SaveGame>,
    ui: Res<original_ui::OriginalUi>,
    actors: Res<gameplay_actor::GameplayActors>,
) {
    if actors.enabled() {
        return;
    }
    let preview = if game.screen == Screen::Menu {
        original_ui::preview_units(&ui, &save.0.profile)
    } else {
        Vec::new()
    };
    let units = if game.screen == Screen::Game {
        &game.world.units
    } else {
        &preview
    };
    let active = units
        .iter()
        .map(|unit| {
            let base = unit.hero.class.id();
            let colored = format!("{}_color{}", base, unit.hero.color);
            let class = if content.class_arm_definitions.contains_key(&colored) {
                colored.as_str()
            } else {
                base
            };
            format!("{class}|{}", unit.loadout[unit.weapon_slot].name())
        })
        .collect::<std::collections::HashSet<_>>();
    content.class_arms.retain(|key, _| active.contains(key));
    for unit in units {
        let base_class = unit.hero.class.id();
        let color_class = format!("{}_color{}", base_class, unit.hero.color);
        let class = if content.class_arm_definitions.contains_key(&color_class) {
            color_class.as_str()
        } else {
            base_class
        };
        let name = unit.loadout[unit.weapon_slot].name();
        let key = format!("{class}|{name}");
        if content.class_arms.contains_key(&key) {
            continue;
        }
        let Some(definition) = content
            .class_arm_definitions
            .get(class)
            .and_then(|guns| guns.get(name))
            .cloned()
        else {
            continue;
        };
        let front = arm_sprite(&assets, &mut layouts, &definition.front_arm);
        let back = arm_sprite(&assets, &mut layouts, &definition.back_arm);
        let shot = definition
            .sounds
            .get("shot")
            .map(|p| assets.load(p.clone()));
        let reload = definition
            .sounds
            .get("reload")
            .map(|p| assets.load(p.clone()));
        content.class_arms.insert(
            key,
            WeaponArt {
                definition,
                front,
                back,
                shot,
                reload,
            },
        );
    }
}
fn collect_input(
    window: Single<&Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    (mut wheel, mut typed): (MessageReader<MouseWheel>, MessageReader<KeyboardInput>),
    options: Res<Options>,
    mut game: ResMut<Match>,
    mut commands: Commands,
    mut sinks: Query<&mut AudioSink>,
    corpses: Query<Entity, Or<(With<CorpseActor>, With<ragdoll::Ragdoll>)>>,
    mut menu: ResMut<Frontend>,
    mut save: ResMut<SaveGame>,
    mut content: ResMut<Content>,
    assets: Res<AssetServer>,
    terrain: Query<Entity, With<MapArt>>,
    mut original: ResMut<original_ui::OriginalUi>,
    (mut cinematic, loading): (
        Option<ResMut<cinematics::CinematicPlayer>>,
        Option<Res<original_ui::title_ui::LoadingScreen>>,
    ),
) {
    let wheel_switch = wheel.read().any(|e| e.y != 0.);
    if let Some(preview) = options.preview_match.as_deref() {
        apply_match_preview(&mut game, preview);
        return;
    }
    game.pointer_inside = false;
    if let Some(p) = window.cursor_position() {
        let s = (window.width() / 800.).min(window.height() / 600.);
        let off = Vec2::new(
            (window.width() - 800. * s) * 0.5,
            (window.height() - 600. * s) * 0.5,
        );
        let logical = (p - off) / s;
        if logical.x >= 0. && logical.x <= 800. && logical.y >= 0. && logical.y <= 600. {
            game.pointer = logical;
            game.pointer_inside = true;
        }
    }
    // CLI menu captures are deterministic and never depend on the OS cursor.
    if options.capture.is_some() && options.menu_page.is_some() {
        game.pointer_inside = options.preview_pointer.is_some();
        if let Some(point) = options.preview_pointer {
            game.pointer = point;
        }
    }
    if let Some(player) = cinematic.as_mut() {
        if let Some(completion) = player.take_completion() {
            if completion == cinematics::CinematicCompletion::Intro {
                original.page = "title".into();
            }
            game.input = Input::default();
            game.queued_fire = false;
            return;
        }
        if player.is_active() {
            game.input = Input::default();
            game.queued_fire = false;
            return;
        }
    }
    if game.screen == Screen::Menu
        && loading
            .as_ref()
            .is_none_or(|l| l.state == original_ui::title_ui::LoadState::Done)
        && original_ui::dialog::input(&mut original, &game, &keys, &mouse, &mut commands)
    {
        return;
    }
    if game.screen == Screen::Menu
        && original_ui::rename_input(
            &mut original,
            &mut menu,
            &mut save.0,
            &game,
            &mouse,
            &mut typed,
        )
    {
        return;
    }
    menu.scoreboard = (keys.pressed(KeyCode::Tab)
        || (options.capture.is_some() && options.menu_page.as_deref() == Some("scoreboard")))
        && game.screen == Screen::Game
        && !game.paused;
    if keys.just_pressed(KeyCode::KeyM) {
        game.muted = !game.muted;
        for mut sink in &mut sinks {
            sink.set_volume(Volume::Linear(if game.muted { 0. } else { 0.17 }));
        }
        if let Err(e) = save.0.set_muted(game.muted) {
            menu.notice = format!("Save failed: {e}");
        }
    }
    // Game.togglePause ignores requests before gameStarted.
    if (keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP))
        && game.screen == Screen::Game
        && game.world.started()
    {
        game.paused = !game.paused;
        game.input = Input::default();
        game.queued_fire = false;
        // Like the Resume button: a mouse button still held when the pause
        // closes is not a trigger pull.
        game.suppress_fire = !game.paused;
        return;
    }
    if keys.just_pressed(KeyCode::KeyH)
        && (game.paused || (game.screen == Screen::Results && original.results_finished()))
    {
        if game.screen == Screen::Game && !game.match_id.is_empty() {
            let (id, stats) = (game.match_id.clone(), game.achievements.clone());
            if let Err(e) = save.0.record_quit_counters(&id, &stats) {
                menu.notice = format!("Save failed: {e}");
            }
        }
        game.screen = Screen::Menu;
        original.page = "missions".into();
        menu.campaign = true;
        menu.daily = None;
        game.paused = false;
        game.input = Input::default();
        game.queued_fire = false;
        return;
    }
    if !window.focused && !options.demo && game.screen == Screen::Game && game.world.started() {
        game.paused = true;
        game.input = Input::default();
        game.queued_fire = false;
        return;
    }
    if !game.arena_visible() {
        let original_menu = game.screen == Screen::Menu;
        // The startup loading screen covers the title; don't let clicks or
        // Enter reach the PLAY button underneath it.
        let loading_covers_menu =
            loading.is_some_and(|l| l.state != original_ui::title_ui::LoadState::Done);
        if original_menu && !loading_covers_menu {
            original_ui::input(
                &mut original,
                &mut menu,
                &mut save.0,
                &mut game,
                &keys,
                &mouse,
            );
            if let Some(request) = original.cinematic_request.take() {
                if let Some(player) = cinematic.as_mut() {
                    match request {
                        cinematics::CinematicCompletion::Ending => player.play_ending(),
                        cinematics::CinematicCompletion::Credits => player.play_credits(),
                        cinematics::CinematicCompletion::Intro => player.play_intro(),
                    }
                }
                return;
            }
            if !original.deploy {
                return;
            }
            original.deploy = false;
        }
        if !original_menu {
            original_ui::input(
                &mut original,
                &mut menu,
                &mut save.0,
                &mut game,
                &keys,
                &mouse,
            );
            if let Some(request) = original.cinematic_request.take()
                && let Some(player) = cinematic.as_mut()
            {
                if request == cinematics::CinematicCompletion::Ending {
                    player.play_ending();
                } else {
                    player.play_credits();
                }
            }
            return;
        }
        {
            if menu.campaign && !save.0.profile.mission_unlocked(menu.mission) {
                menu.notice = "MISSION LOCKED  /  Complete the previous mission first".into();
                return;
            }
            let entry = menu.maps.iter().find(|m| m.id == menu.map_id());
            let Some(entry) = entry else {
                menu.notice = "Map assets unavailable for this mission".into();
                return;
            };
            let (map, mut world) = match load_map(&options.asset_root, &entry.manifest) {
                Ok(loaded) => loaded,
                Err(problem) => {
                    warn!("{problem}");
                    menu.notice =
                        "This map's files are damaged. Extract the whole package again.".into();
                    return;
                }
            };
            let match_id = if options.demo {
                String::new()
            } else {
                match save.0.allocate_match_id() {
                    Ok(id) => id,
                    Err(error) => {
                        menu.notice = format!("Unable to save progress: {error}");
                        return;
                    }
                }
            };
            configure_world(&mut world, &map, &menu, &save, &options);
            content.map_image = assets.load(map.visual.clone());
            for entity in &terrain {
                commands.entity(entity).despawn();
            }
            spawn_terrain(&mut commands, &assets, &map, content.map_image.clone());
            content.map = map;
            game.world = world;
            game.hero_ids = save
                .0
                .profile
                .squad
                .iter()
                .take(game.world.config.team_size)
                .copied()
                .collect();
            game.raw_xp = vec![0; game.hero_ids.len()];
            game.achievements = Default::default();
            game.spectate = None;
            game.speech = None;
            game.end_ticks = 0;
            game.tutorial = (menu.campaign && menu.daily.is_none())
                .then(|| menu.selected_mission())
                .flatten()
                .and_then(|m| {
                    if m.extra.get("tut1").is_some_and(|v| !v.is_null()) {
                        Some(1)
                    } else if m.extra.get("tut2").is_some_and(|v| !v.is_null()) {
                        Some(2)
                    } else {
                        None
                    }
                })
                .map(|kind| (kind, 0, None));
            game.developers_stage = (menu.campaign && menu.daily.is_none())
                .then(|| menu.selected_mission())
                .flatten()
                .filter(|m| m.extra.get("developers").is_some_and(|d| d.is_object()))
                .map(|_| 0);
            game.screen = Screen::Game;
            game.paused = false;
            game.input = Input::default();
            game.queued_fire = false;
            // The Start click may still be held on the first live frame.
            game.suppress_fire = true;
            game.reward = None;
            game.reward_before = None;
            game.killfeed.clear();
            game.camera = Point {
                x: (game.world.units[0].pos.x - 400.).max(0.),
                y: (game.world.units[0].pos.y - 300.).max(0.),
            };
            game.match_id = match_id;
            if !options.demo {
                let map = menu.map_id().to_string();
                let mode = menu.mode_id().to_string();
                if let Err(e) = save.0.set_selection(&map, &mode) {
                    menu.notice = format!("Save failed: {e}");
                }
                if menu.campaign
                    && let Err(e) = save.0.set_mission(menu.mission)
                {
                    menu.notice = format!("Save failed: {e}");
                }
            }
            for entity in &corpses {
                commands.entity(entity).despawn();
            }
        }
        return;
    }
    if game.paused {
        original_ui::input(
            &mut original,
            &mut menu,
            &mut save.0,
            &mut game,
            &keys,
            &mouse,
        );
        game.input = Input::default();
        game.queued_fire = false;
        return;
    }
    let squad_keys = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ];
    let mut select = squad_keys.iter().position(|key| keys.just_pressed(*key));
    if mouse.just_pressed(MouseButton::Left)
        && game.pointer_inside
        && game.pointer.y >= 535.
        && game.pointer.y <= 583.
    {
        select = (0..game.hero_ids.len())
            .find(|index| (game.pointer.x - (276. + *index as f32 * 60.45)).abs() < 24.);
    }
    // Hud.as:400,507-535: heads are only clickable while the player is dead
    // (or already spectating); a click views that hero, bt_select takes it.
    let can_switch = game.world.units[game.world.controlled_unit].dead || game.spectate.is_some();
    if let Some(index) = select.filter(|i| *i < game.hero_ids.len() && can_switch) {
        game.spectate = (index != game.world.controlled_unit).then_some(index);
        game.input = Input::default();
        game.queued_fire = false;
        return;
    }
    if let Some(index) = game.spectate {
        let pointer = game.pointer;
        let select_hit = mouse.just_pressed(MouseButton::Left)
            && game.pointer_inside
            && (312.75..=474.75).contains(&pointer.x)
            && (492.9..=521.9).contains(&pointer.y);
        if select_hit || keys.just_pressed(KeyCode::Enter) {
            game.world.set_controlled_unit(index);
            game.spectate = None;
        }
        game.input = Input::default();
        game.queued_fire = false;
        return;
    }
    game.input.left = keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    game.input.right = keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);
    game.input.crouch = keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown);
    game.input.jump |= keys.just_pressed(KeyCode::KeyW)
        || keys.just_pressed(KeyCode::Space)
        || keys.just_pressed(KeyCode::ArrowUp);
    game.queued_fire |= mouse.just_pressed(MouseButton::Left) && game.pointer_inside;
    game.input.fire = (mouse.pressed(MouseButton::Left) && game.pointer_inside) || game.queued_fire;
    let right_click = mouse.just_pressed(MouseButton::Right) && game.pointer_inside;
    game.input.reload |= keys.just_pressed(KeyCode::KeyR)
        || (right_click && save.0.profile.settings.right_click == 0);
    // AI.doKey: E (69) or Ctrl (17) uses the killstreak.
    game.input.skill |= keys.just_pressed(KeyCode::KeyE)
        || keys.just_pressed(KeyCode::ControlLeft)
        || keys.just_pressed(KeyCode::ControlRight)
        || (right_click && save.0.profile.settings.right_click == 1);
    game.input.switch_weapon |= keys.just_pressed(KeyCode::KeyQ)
        || keys.just_pressed(KeyCode::ShiftLeft)
        || keys.just_pressed(KeyCode::ShiftRight)
        || wheel_switch
        || (right_click && save.0.profile.settings.right_click == 2);
    game.input.aim = Point {
        x: game.pointer.x as f64 + game.camera.x,
        y: game.pointer.y as f64 + game.camera.y,
    };
    // Hud.showScores only overlays the scoreboard; the port keeps simulating,
    // but a click that dismisses the board must not reach the weapon. Only the
    // action fields are cleared so the hero keeps its aim and movement.
    if menu.scoreboard {
        game.input.fire = false;
        game.input.skill = false;
        game.queued_fire = false;
    }
    // The pause menu's Resume click keeps the mouse held for a frame; that hold
    // is not a trigger pull, so wait for a fresh press.
    if game.suppress_fire {
        if mouse.pressed(MouseButton::Left) {
            game.input.fire = false;
            game.queued_fire = false;
        } else {
            game.suppress_fire = false;
        }
    }
}

/// Deterministic visual review only; never steps simulation or grants rewards.
fn apply_match_preview(game: &mut Match, value: &str) {
    game.world.tick = game.world.config.start_delay_ticks + 120;
    game.pointer_inside = false;
    game.input = Input::default();
    game.paused = false;
    for unit in &mut game.world.units {
        unit.spawn_ticks = 0;
        unit.animation = "idle";
        unit.anim_tick = 0;
    }
    let fields: Vec<_> = value.split(':').collect();
    if fields.first() == Some(&"squad") {
        apply_squad_preview(game, &fields);
    } else if fields.first() == Some(&"ctf") {
        assert_eq!(game.world.config.mode, GameMode::CaptureTheFlag);
        let index = game.world.controlled_unit;
        let unit = &mut game.world.units[index];
        let left = fields.get(1) == Some(&"left");
        unit.facing_left = left;
        unit.animation = "run1";
        unit.anim_tick = fields.get(2).and_then(|n| n.parse().ok()).unwrap_or(0);
        unit.weapon_slot = 1;
        unit.aim = Point::new(
            unit.pos.x + if left { -200. } else { 200. },
            unit.pos.y - 40.,
        );
        if let Some(flag) = game
            .world
            .flags
            .iter_mut()
            .find(|flag| flag.team != unit.team)
        {
            flag.carrier = Some(index);
        }
    } else if fields.first() == Some(&"status") || fields.first() == Some(&"mixed") {
        apply_status_preview(game, &fields);
    } else if fields.first() == Some(&"end") {
        let won = fields.get(2) != Some(&"loss");
        let team = usize::from(!won);
        game.screen = Screen::Results;
        game.end_ticks = fields
            .get(1)
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(43)
            .min(149);
        game.world.finished = true;
        game.world.winner = Some(team);
        game.world.outcome = sfh_core::MatchOutcome::Winner { team, unit: None };
    } else if let Some(cost) = fields.first().and_then(|id| sfh_core::streak_cost(id)) {
        game.screen = Screen::Game;
        let index = game.world.controlled_unit;
        let unit = &mut game.world.units[index];
        unit.hero.streak = Some(fields[0].into());
        unit.streak_charge = if fields.get(1) == Some(&"charging") {
            cost * 0.5
        } else {
            cost
        };
        if fields.get(1) == Some(&"active") && unit.streak_ticks == 0 {
            game.world.activate_skill(index);
        }
    } else {
        panic!("Invalid --preview-match value: {value}");
    }
}

/// HUD source2076 review fixture; global respawn remains the source HUD text.
fn apply_squad_preview(game: &mut Match, fields: &[&str]) {
    let state = fields.get(1).copied().unwrap_or("dead");
    let background = fields.get(2).copied().unwrap_or("map");
    assert!(
        matches!(state, "alive" | "dead" | "spectate"),
        "Invalid squad state: {state}"
    );
    assert!(
        matches!(background, "red" | "gray" | "black" | "map"),
        "Invalid squad background: {background}"
    );
    apply_status_preview(game, &["status", "inspire"]);
    let template = game.world.units[0].clone();
    game.world.units = vec![template; 4];
    game.hero_ids = vec![1, 2, 3, 4];
    game.spectate = (state == "spectate").then_some(2);
    game.world.events.clear();
    for (index, unit) in game.world.units.iter_mut().enumerate() {
        unit.hero.status = (index as u32 + 1) * 100;
        unit.hero.name = format!("Portrait {}", index + 1);
        unit.status = Default::default();
        unit.status_visual = None;
        unit.pos = Point::new(
            game.camera.x + 130. + index as f64 * 170.,
            game.camera.y + 420.,
        );
        unit.aim = Point::new(unit.pos.x + 200., unit.pos.y - 55.);
        unit.dead = index == 0 && state != "alive";
        unit.hp = if unit.dead { 0. } else { unit.hp_max };
        unit.respawn_ticks = if unit.dead { 75 } else { 0 };
    }
}
#[derive(Component)]
struct SquadPreviewBackground;
fn squad_preview_background(
    mut commands: Commands,
    options: Res<Options>,
    backgrounds: Query<Entity, With<SquadPreviewBackground>>,
) {
    let background = options.preview_match.as_deref().and_then(|value| {
        let mut parts = value.split(':');
        (parts.next() == Some("squad"))
            .then(|| parts.nth(1))
            .flatten()
    });
    let tint = match background {
        Some("red") => Some(Color::srgb(220. / 255., 10. / 255., 20. / 255.)),
        Some("gray") => Some(Color::srgb(128. / 255., 128. / 255., 128. / 255.)),
        Some("black") => Some(Color::BLACK),
        _ => None,
    };
    if let Some(tint) = tint {
        if backgrounds.is_empty() {
            commands.spawn((
                Sprite::from_color(tint, Vec2::new(800., 600.)),
                xy(400., 300., 88.),
                SquadPreviewBackground,
            ));
        }
    } else {
        for entity in &backgrounds {
            commands.entity(entity).despawn();
        }
    }
}

/// Three identical source actors make the filter and team-target scope easy
/// to compare. No world tick, reward/save operation or live profile is used.
fn apply_status_preview(game: &mut Match, fields: &[&str]) {
    let value = fields.get(1).copied().unwrap_or("mixed");
    let mixed = fields.first() == Some(&"mixed") || value == "mixed";
    let states: Vec<_> = if value == "mixed" {
        vec!["fire", "armor", "heal"]
    } else {
        let mut states: Vec<_> = value.split('+').collect();
        if mixed {
            states.extend(["armor", "heal"]);
        }
        states
    };
    assert!(
        states.iter().all(|id| matches!(
            *id,
            "fire"
                | "acid"
                | "ice"
                | "zap"
                | "crap"
                | "critboost"
                | "rofboost"
                | "heal"
                | "regen"
                | "armor"
                | "rage"
                | "jug"
                | "inspire"
        )),
        "Invalid status preview: {value}"
    );

    game.screen = Screen::Game;
    game.end_ticks = 0;
    game.queued_fire = false;
    game.world.finished = false;
    game.world.winner = None;
    game.world.winning_unit = None;
    game.world.outcome = sfh_core::MatchOutcome::InProgress;
    game.world.end_scoreboard = None;
    game.world.config.mode = GameMode::TeamDeathmatch;
    game.world.config.team_size = 3;
    game.world.config.enemy_team_size = 0;
    game.world.juggernaut = None;
    game.world.events.clear();
    game.world.tracers.clear();
    game.world.ray_effects.clear();
    game.world.projectiles.clear();
    game.world.turrets.clear();
    let caster = game.world.controlled_unit.min(game.world.units.len() - 1);
    let mut template = game.world.units[caster].clone();
    template.team = 0;
    template.dead = false;
    template.hp = template.hp_max;
    template.armor = 0.;
    template.status = Default::default();
    template.status_visual = None;
    template.spawn_ticks = 0;
    template.respawn_ticks = 0;
    template.vel = Point::default();
    template.rotation = 0.;
    template.facing_left = false;
    template.grounded = true;
    template.crouching = false;
    template.animation = "idle";
    template.anim_tick = 0;
    template.reload_ticks = 0;
    template.fire_ticks = 0;
    template.target = None;
    template.jug_scale = 0.;
    template.streak_ticks = 0;
    template.streak_charge = 0.;
    // Reusing the controlled hero's source spawn keeps the fixture within
    // the selected arena. Place the three feet at stage (220/400/580,420).
    if game.world.units.len() != 3 || game.world.controlled_unit != 0 {
        let anchor = template.pos;
        game.camera.x = (anchor.x - 400.).clamp(0., (game.world.mask.width as f64 - 800.).max(0.));
        game.camera.y = (anchor.y - 420.).clamp(0., (game.world.mask.height as f64 - 600.).max(0.));
    }
    game.world.units = vec![template; 3];
    game.world.controlled_unit = 0;
    for (index, unit) in game.world.units.iter_mut().enumerate() {
        unit.pos = Point::new(
            game.camera.x + 220. + index as f64 * 180.,
            game.camera.y + 420.,
        );
        unit.aim = Point::new(unit.pos.x + 200., unit.pos.y - 55.);
    }
    for state in states {
        // Team boosts and armor use the real source-derived targeting path;
        // direct states are visual fixtures, not invented weapon payloads.
        let skill = match state {
            "regen" => Some("heal"),
            "heal" | "critboost" | "rofboost" | "armor" => Some(state),
            _ => None,
        };
        if let Some(skill) = skill {
            let unit = &mut game.world.units[0];
            unit.hero.streak = Some(skill.into());
            unit.streak_ticks = 0;
            unit.streak_charge = sfh_core::streak_cost(skill).unwrap();
            assert!(
                game.world.activate_skill(0),
                "Fixture skill must activate: {skill}"
            );
        } else {
            if state == "jug" {
                game.world.juggernaut = Some(0);
            }
            for unit in &mut game.world.units {
                match state {
                    "fire" => unit.status.fire = 180,
                    "acid" => unit.status.acid = 180,
                    "ice" => unit.status.ice = 180,
                    "zap" => unit.status.zap = 180,
                    "crap" => unit.status.crap = 180,
                    "rage" => unit.status.rage_ticks = 180,
                    "inspire" => unit.status.inspire_boost = 15,
                    "jug" => {}
                    _ => unreachable!(),
                }
            }
        }
    }
    for unit in &mut game.world.units {
        unit.status_visual = None;
    }
}

fn simulate(
    mut game: ResMut<Match>,
    options: Res<Options>,
    content: Res<Content>,
    actors: Res<gameplay_actor::GameplayActors>,
    ragdolls: Res<ragdoll::Ragdolls>,
    assets: Res<AssetServer>,
    mut commands: Commands,
    mut save: ResMut<SaveGame>,
    mut menu: ResMut<Frontend>,
) {
    if options.preview_match.is_some() {
        return;
    }
    let post_match = game.screen == Screen::Results && game.end_ticks < END_SCREEN_TICKS;
    if !(game.screen == Screen::Game || post_match) || game.paused {
        return;
    }
    if !assets.is_loaded_with_dependencies(content.map_image.id())
        || !assets.is_loaded_with_dependencies(content.body.id())
        || (game.world.tick == 0
            && !actors.ready_for_spawn(&game.world, &content.character, &assets))
    {
        return;
    }
    // Guns.makeBullet and UnitEnterFrame use the authored arm1 registration
    // in local coordinates, with distinct firing and aiming origins.
    for unit in &mut game.world.units {
        let registration = actors.weapon_source_registration(unit, &content.character);
        unit.set_source_weapon_registration(registration);
    }
    if post_match {
        let input = game.input;
        game.world.step_after_end(input);
        game.end_ticks += 1;
    } else if options.demo || game.spectate.is_some() {
        // Game.setPlayer(_, false): the previous player turns into a bot.
        game.world.step_bots();
    } else {
        let input = game.input;
        game.world.step(input);
    }
    let script = &mut *game;
    if let Some(stage) = script.developers_stage.as_mut()
        && let Some(speech) = mission_runtime::developers_step(&mut script.world, stage)
    {
        script.speech = Some(speech);
    }
    if let Some((kind, mut stage, _)) = game.tutorial {
        let frame = mission_runtime::tutorial_step(
            kind,
            &mut stage,
            game.world.team_score(0),
            game.world.started(),
        );
        game.tutorial = Some((kind, stage, frame));
    }
    if game
        .speech
        .as_ref()
        .is_some_and(|s| game.world.tick >= s.until_tick)
    {
        game.speech = None;
    }
    game.queued_fire = false;
    game.input.jump = false;
    game.input.reload = false;
    game.input.switch_weapon = false;
    game.input.skill = false;
    let mut earned = vec![0u64; game.hero_ids.len()];
    let mut exp_popups = Vec::new();
    let mut counters = std::collections::BTreeMap::<String, u64>::new();
    let mut secrets = Vec::new();
    for event in &game.world.events {
        if let Event::Achievement { id, amount } = event
            && game.screen == Screen::Game
        {
            if matches!(*id, "secret1" | "secret2" | "secret3") {
                if !game
                    .achievements
                    .secrets
                    .iter()
                    .any(|earned| earned.as_str() == *id)
                    && !secrets.contains(id)
                {
                    secrets.push(*id);
                }
            } else {
                *counters.entry((*id).into()).or_default() += *amount;
            }
        }
        if let Event::Hit { unit, damage, .. } = event
            && game.screen == Screen::Game
            && *unit == game.world.controlled_unit
            && game.world.units[*unit].hero.class == ClassId::Juggernaut
        {
            // Status.damage counts the original incoming amount before
            // armor absorbs it, truncating each uint achievement argument.
            *counters.entry("jug".into()).or_default() += *damage as u64;
        }
        if let Event::Death {
            unit,
            attacker,
            impact,
        } = event
        {
            let u = &game.world.units[*unit];
            let killer = &game.world.units[*attacker];
            let direction = if killer.pos.x <= u.pos.x { 1. } else { -1. };
            if !ragdoll::spawn(
                &mut commands,
                &ragdolls,
                u,
                killer,
                &game.world.config.custom_modifier,
                save.0.profile.settings.blood,
                game.world.tick,
                menu.map_id(),
                *impact,
                *unit,
            ) {
                spawn_corpse(&mut commands, &assets, &content, &actors, u, direction);
            }
            if game.screen == Screen::Game
                && *attacker < earned.len()
                && unit != attacker
                && u.team != killer.team
            {
                let level = u.hero.level.min(killer.hero.level + 3);
                let xp = custom_runtime::kill_xp(
                    &menu,
                    &save.0.profile,
                    (4. + level as f64 * 1.4) as u64,
                );
                earned[*attacker] += xp;
                if *attacker == game.world.controlled_unit {
                    exp_popups.push((u.pos, xp));
                }
                if *attacker == game.world.controlled_unit {
                    *counters.entry("enemies".into()).or_default() += 1;
                    let headshot = game
                        .world
                        .events
                        .iter()
                        .rev()
                        .find_map(|e| {
                            if let Event::Hit {
                                unit: victim,
                                headshot,
                                ..
                            } = e
                            {
                                (*victim == *unit).then_some(*headshot)
                            } else {
                                None
                            }
                        })
                        .unwrap_or(false);
                    if killer.hero.class == ClassId::Sniper && headshot {
                        *counters.entry("sni".into()).or_default() += 1;
                    }
                    if killer.hero.class == ClassId::Mercenary && killer.streak_ticks > 0 {
                        *counters.entry("mer".into()).or_default() += 1;
                    }
                    if killer.hero.class == ClassId::Elite
                        && (u.status.fire > 0
                            || u.status.acid > 0
                            || u.status.ice > 0
                            || u.status.zap > 0)
                    {
                        *counters.entry("eli".into()).or_default() += 1;
                    }
                }
            }
        }
        // NodeCtfFlag/NodeHoldpoint: only the human earns capture EXP.
        if let Event::FlagCaptured { unit, .. } = event
            && game.screen == Screen::Game
            && *unit < earned.len()
            && *unit == game.world.controlled_unit
        {
            earned[*unit] += capture_exp(&game.world, *unit, 0.7);
        }
        if let Event::PointCaptured { point, .. } = event
            && let Some(unit) = game.world.holdpoints[*point].captured_by
            && game.screen == Screen::Game
            && unit < earned.len()
            && unit == game.world.controlled_unit
        {
            earned[unit] += capture_exp(&game.world, unit, 0.4);
        }
        if let Event::Skill { unit, .. } = event
            && *unit == game.world.controlled_unit
        {
            let class = game.world.units[*unit].hero.class;
            if matches!(class, ClassId::Gunslinger | ClassId::Medic) {
                *counters.entry(class.id().into()).or_default() += 1;
            }
        }
    }
    game.exp_popups = exp_popups;
    for (xp, amount) in game.raw_xp.iter_mut().zip(earned) {
        *xp += amount;
    }
    for (id, value) in counters {
        *game.achievements.counters.entry(id).or_default() += value;
    }
    game.achievements
        .secrets
        .extend(secrets.into_iter().map(str::to_string));
    if !game.muted && save.0.profile.settings.sound {
        music::play_source_events(&mut commands, &assets, &game);
        for event in &game.world.events {
            // Guns.as playScreenSound: shots are heard only on screen, at 0.4.
            // Unit.die plays nothing; S_Die1 is a menu cue.
            let on_screen = |unit: usize| {
                let p = game.world.units[unit].pos;
                let (x, y) = (p.x - game.camera.x, p.y - game.camera.y);
                x > 0. && x < 800. && y > 0. && y < 600.
            };
            let sound = match event {
                Event::Shot {
                    unit,
                    weapon,
                    play_sound: true,
                } if on_screen(*unit) => content
                    .weapons
                    .values()
                    .find(|w| w.definition.source_id == *weapon || w.definition.id == *weapon)
                    .and_then(|w| w.shot.as_ref()),
                Event::Reload { unit } if *unit == game.world.controlled_unit => {
                    let u = &game.world.units[*unit];
                    content
                        .weapons
                        .get(weapon_key(u.loadout[u.weapon_slot]))
                        .and_then(|w| w.reload.as_ref())
                }
                _ => None,
            };
            if let Some(sound) = sound {
                commands.spawn((
                    AudioPlayer::new(sound.clone()),
                    PlaybackSettings::DESPAWN
                        .with_volume(Volume::Linear(0.4 * music::sound_gain())),
                ));
            }
        }
    }
    let last_kill = game.world.events.iter().rev().find_map(|e| {
        if let Event::Death { unit, attacker, .. } = e {
            Some((*unit, *attacker))
        } else {
            None
        }
    });
    if let Some((victim, killer)) = last_kill {
        let name = |i: usize| game.world.units[i].hero.name.clone();
        game.killfeed = format!("{}  >  {}", name(killer), name(victim));
        game.killfeed_until = game.world.tick + 90;
    }
    if game.world.finished && game.screen == Screen::Game {
        game.screen = Screen::Results;
        if !options.demo && !game.match_id.is_empty() {
            let p = &game.world.units[0];
            let result = profile::MatchResult {
                won: game.world.player_won(),
                kills: p.kills,
                deaths: p.deaths,
                mission: menu.campaign.then_some(menu.mission),
                difficulty: (menu.difficulty + 1) as u8,
            };
            let heroes = game
                .hero_ids
                .iter()
                .enumerate()
                .map(|(i, id)| profile::HeroMatchResult {
                    hero_id: *id,
                    raw_xp: game.raw_xp[i],
                    deaths: game.world.units[i].deaths,
                })
                .collect::<Vec<_>>();
            let before = save.0.profile.clone();
            let reward = if let Some(daily) = &menu.daily {
                save.0.record_daily_match_with_stats(
                    &game.match_id,
                    result,
                    &heroes,
                    &daily.date,
                    &game.achievements,
                )
            } else {
                save.0.record_squad_match_with_stats(
                    &game.match_id,
                    result,
                    &heroes,
                    &game.achievements,
                )
            };
            match reward {
                Ok(reward) => {
                    game.reward_before = reward.as_ref().map(|_| before);
                    game.reward = reward;
                }
                Err(e) => menu.notice = format!("Save failed: {e}"),
            }
        }
        println!(
            "SFH_RESULT mode={} ticks={} winner={:?} player_won={} kills={} deaths={} reward_saved={}",
            game.world.config.mode.id(),
            game.world.tick,
            game.world.winner,
            game.world.player_won(),
            game.world.units[0].kills,
            game.world.units[0].deaths,
            game.reward.is_some()
        );
    }
    let p = &game.world.units[game.spectate.unwrap_or(game.world.controlled_unit)];
    // Arena.as:869-870 follows rdBody (+50 y) while the focused unit is dead.
    let focus = match game.corpse_focus {
        Some(torso) if p.dead => Point::new(torso.x, torso.y + 50.),
        _ => p.pos,
    };
    let target = Point {
        x: (focus.x - 400. + (game.pointer.x as f64 - 400.) * p.gun_stats().vision)
            .clamp(0., (content.map.width as f64 - 800.).max(0.)),
        y: (focus.y - 300. + (game.pointer.y as f64 - 300.) * p.gun_stats().vision - 20.)
            .clamp(0., (content.map.height as f64 - 600.).max(0.)),
    };
    game.camera.x += (target.x - game.camera.x) * 0.7;
    game.camera.y += (target.y - game.camera.y) * 0.7;
}

/// min(getUnitExp(level + 3), getUnitExp(enemyLvlAvg)) * enemyAmt * mult,
/// with uint getUnitExp and Game.enemyLvlAvg (Game.as:120-132).
fn capture_exp(world: &World, unit: usize, mult: f64) -> u64 {
    let unit_exp = |level: u32| (4. + level as f64 * 1.4) as u32 as f64;
    let enemies: Vec<u32> = world
        .units
        .iter()
        .filter(|u| u.team != world.units[unit].team)
        .map(|u| u.hero.level)
        .collect();
    if enemies.is_empty() {
        return 0;
    }
    let average = enemies.iter().sum::<u32>() / enemies.len() as u32;
    let level = world.units[unit].hero.level;
    (unit_exp(level + 3).min(unit_exp(average)) * enemies.len() as f64 * mult) as i64 as u64
}

fn spawn_corpse(
    commands: &mut Commands,
    assets: &AssetServer,
    content: &Content,
    actors: &gameplay_actor::GameplayActors,
    u: &sfh_core::Unit,
    direction: f64,
) {
    let actor = content.actor(u);
    let character = &actor.definition;
    let frame = body_frame(character, u.animation, u.anim_tick, u.crouching);
    let pose = &character.frames[frame];
    let weapon = content.weapon(u);
    let flip = if u.facing_left { -1. } else { 1. };
    let mut body = Sprite::from_atlas_image(
        actor.body.clone(),
        TextureAtlas {
            layout: actor.atlas.clone(),
            index: frame,
        },
    );
    body.flip_x = u.facing_left;
    let body_x = (character.cell_width as f32 * 0.5 - character.pivot[0]) * flip;
    let body_y = character.cell_height as f32 * 0.5 - character.pivot[1] + 30.;
    let corpse = commands
        .spawn((
            Transform::default(),
            Visibility::Visible,
            CorpseActor {
                pos: Point {
                    x: u.pos.x,
                    y: u.pos.y - 30.,
                },
                vel: Point {
                    x: u.vel.x + direction * 5.,
                    y: -5.,
                },
                rotation: 0.,
                spin: direction as f32 * 0.12,
                age: 0,
            },
        ))
        .id();
    if actors.spawn_corpse_parts(commands, corpse, u, content) {
        return;
    }
    commands.entity(corpse).with_children(|parent| {
        parent.spawn((body, Transform::from_xyz(body_x, -body_y, 1.)));
        for (part, anchor, z) in [
            (&weapon.definition.back_arm, pose.shoulder, 0.),
            (&character.head, pose.head, 2.),
            (&weapon.definition.front_arm, pose.shoulder, 3.),
        ] {
            let mut sprite = Sprite::from_image(assets.load(part.texture.clone()));
            sprite.flip_x = u.facing_left;
            let dx = (part.width as f32 * 0.5 - part.pivot[0]) * flip;
            let dy = part.height as f32 * 0.5 - part.pivot[1];
            parent.spawn((
                sprite,
                Transform::from_xyz(anchor[0] * flip + dx, -(anchor[1] + 30. + dy), z),
            ));
        }
    });
}

fn advance_corpses(
    mut commands: Commands,
    game: Res<Match>,
    mut corpses: Query<(Entity, &mut CorpseActor)>,
) {
    if game.paused || !game.arena_visible() {
        return;
    }
    for (entity, mut corpse) in &mut corpses {
        corpse.age += 1;
        if corpse.age > 240 {
            commands.entity(entity).despawn();
            continue;
        }
        corpse.vel.y = (corpse.vel.y + 0.8).min(20.);
        corpse.pos.x += corpse.vel.x;
        corpse.pos.y += corpse.vel.y;
        corpse.pos.x = corpse.pos.x.clamp(20., game.world.mask.width as f64 - 20.);
        if game.world.mask.solid(corpse.pos.x, corpse.pos.y + 20.) {
            for _ in 0..64 {
                if game.world.mask.solid(corpse.pos.x, corpse.pos.y + 20.) {
                    corpse.pos.y -= 1.
                } else {
                    break;
                }
            }
            corpse.vel.y = 0.;
            corpse.vel.x *= 0.78;
            corpse.spin *= 0.65;
        }
        corpse.rotation += corpse.spin;
    }
}

fn present_corpses(game: Res<Match>, mut corpses: Query<(&CorpseActor, &mut Transform)>) {
    for (corpse, mut transform) in &mut corpses {
        *transform = xy(
            (corpse.pos.x - game.camera.x) as f32,
            (corpse.pos.y - game.camera.y) as f32,
            6.,
        );
        transform.rotation = Quat::from_rotation_z(-corpse.rotation);
    }
}

#[allow(clippy::type_complexity)]
fn present_pickups(
    mut commands: Commands,
    game: Res<Match>,
    content: Res<Content>,
    time: Res<Time>,
    nodes: Option<Res<PickupNodes>>,
    mut icons: Query<
        (&PickupArt, &mut Sprite, &mut Transform, &mut Visibility),
        (
            Without<PickupNode>,
            Without<PickupRim>,
            Without<PickupRimSprite>,
        ),
    >,
    mut pads: Query<
        (&PickupNode, &mut Sprite, &mut Transform, &mut Visibility),
        (
            Without<PickupArt>,
            Without<PickupRim>,
            Without<PickupRimSprite>,
        ),
    >,
    mut rims: Query<
        (&mut PickupRim, &mut Transform, &mut Visibility, &Children),
        (
            Without<PickupArt>,
            Without<PickupNode>,
            Without<PickupRimSprite>,
        ),
    >,
    mut rim_sprites: Query<
        (&mut Sprite, &mut Transform),
        (
            With<PickupRimSprite>,
            Without<PickupArt>,
            Without<PickupNode>,
            Without<PickupRim>,
        ),
    >,
) {
    if let Some(nodes) = nodes.as_deref() {
        present_pickup_nodes(
            &mut commands,
            &game,
            &time,
            nodes,
            &mut pads,
            &mut rims,
            &mut rim_sprites,
        );
    }
    let mut existing = std::collections::HashSet::new();
    for (icon, mut sprite, mut transform, mut visibility) in &mut icons {
        existing.insert(icon.0);
        let Some(pickup) = game.world.pickups.get(icon.0) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        *visibility = if game.arena_visible() && pickup.taken_ticks == 0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let art = &content.pickups[pickup.kind.id()];
        let d = &art.definition;
        // NodePickup: y - 30 - yMoveToRot(yRot, 4); y-down here, so -sin.
        let bob = -(pickup.y_rot as f32).to_radians().sin() * d.bob_amplitude;
        sprite.image = art.image.clone();
        *transform = xy(
            (pickup.pos.x - game.camera.x) as f32 + d.width * 0.5 - d.pivot[0],
            (pickup.pos.y - game.camera.y) as f32 + d.hover_offset_y + bob + d.height * 0.5
                - d.pivot[1],
            7. + icon.0 as f32 * 0.001,
        );
    }
    if !game.arena_visible() {
        return;
    }
    for (index, _) in game.world.pickups.iter().enumerate() {
        if existing.contains(&index) {
            continue;
        }
        // Populate once. Subsequent frames update the same entity, including
        // after collection, respawn and a map change.
        commands.spawn((
            Sprite::default(),
            Transform::default(),
            Visibility::Hidden,
            PickupArt(index),
        ));
    }
}

/// NodePickup.EnterFrame: the ground node stays, at alpha 0.5 while taken;
/// its rim plays only while the pickup is available.
#[allow(clippy::type_complexity)]
fn present_pickup_nodes(
    commands: &mut Commands,
    game: &Match,
    time: &Time,
    nodes: &PickupNodes,
    pads: &mut Query<
        (&PickupNode, &mut Sprite, &mut Transform, &mut Visibility),
        (
            Without<PickupArt>,
            Without<PickupRim>,
            Without<PickupRimSprite>,
        ),
    >,
    rims: &mut Query<
        (&mut PickupRim, &mut Transform, &mut Visibility, &Children),
        (
            Without<PickupArt>,
            Without<PickupNode>,
            Without<PickupRimSprite>,
        ),
    >,
    rim_sprites: &mut Query<
        (&mut Sprite, &mut Transform),
        (
            With<PickupRimSprite>,
            Without<PickupArt>,
            Without<PickupNode>,
            Without<PickupRim>,
        ),
    >,
) {
    let shown = game.arena_visible();
    let mut have_pad = std::collections::HashSet::new();
    for (pad, mut sprite, mut transform, mut visibility) in pads.iter_mut() {
        have_pad.insert(pad.0);
        let Some(pickup) = game.world.pickups.get(pad.0) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let Some((def, image)) = nodes
            .nodes
            .get(pickup_node_colour(pickup.kind.id()))
            .filter(|_| pickup.ground)
        else {
            *visibility = Visibility::Hidden;
            continue;
        };
        sprite.image = image.clone();
        sprite.custom_size = Some(Vec2::new(def.width, def.height));
        sprite.color = Color::WHITE.with_alpha(if pickup.taken_ticks > 0 { 0.5 } else { 1. });
        *transform = xy(
            (pickup.pos.x - game.camera.x) as f32 + def.width * 0.5 - def.pivot[0],
            (pickup.pos.y - game.camera.y) as f32 + def.height * 0.5 - def.pivot[1],
            6.9 + pad.0 as f32 * 0.001,
        );
        *visibility = if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let mut have_rim = std::collections::HashSet::new();
    if let Some((def, image)) = &nodes.rim {
        let m = def.placement;
        let center = [
            m[0] * def.ring_offset[0] + m[4],
            m[3] * def.ring_offset[1] + m[5],
        ];
        // Image centre relative to the ring origin, in Bevy's y-up space.
        let offset = Vec2::new(
            def.width * 0.5 - def.pivot[0],
            -(def.height * 0.5 - def.pivot[1]),
        );
        for (mut rim, mut transform, mut visibility, children) in rims.iter_mut() {
            have_rim.insert(rim.index);
            let Some(pickup) = game.world.pickups.get(rim.index) else {
                *visibility = Visibility::Hidden;
                continue;
            };
            if !pickup.ground {
                *visibility = Visibility::Hidden;
                continue;
            }
            let taken = pickup.taken_ticks > 0;
            if !taken {
                rim.frame = (rim.frame + time.delta_secs() * 30.) % def.frames as f32;
            }
            let mut t = xy(
                (pickup.pos.x - game.camera.x) as f32 + center[0],
                (pickup.pos.y - game.camera.y) as f32 + center[1],
                6.95 + rim.index as f32 * 0.001,
            );
            t.scale = Vec3::new(m[0], m[3], 1.);
            *transform = t;
            *visibility = if shown {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            // Flash turns clockwise with y down: counter-clockwise in Bevy.
            let angle = -rim.frame / def.frames as f32 * std::f32::consts::TAU;
            let [r, g, b] = def
                .colors
                .get(pickup_node_colour(pickup.kind.id()))
                .copied()
                .unwrap_or([255, 255, 255]);
            for child in children.iter() {
                if let Ok((mut sprite, mut child_transform)) = rim_sprites.get_mut(child) {
                    sprite.image = image.clone();
                    sprite.custom_size = Some(Vec2::new(def.width, def.height));
                    sprite.color = Color::srgba_u8(r, g, b, if taken { 128 } else { 255 });
                    let rotation = Quat::from_rotation_z(angle);
                    *child_transform = Transform {
                        translation: (rotation * offset.extend(0.)),
                        rotation,
                        scale: Vec3::ONE,
                    };
                }
            }
        }
    }
    if !shown {
        return;
    }
    for index in 0..game.world.pickups.len() {
        if !have_pad.contains(&index) {
            commands.spawn((
                Sprite::default(),
                Transform::default(),
                Visibility::Hidden,
                PickupNode(index),
            ));
        }
        if nodes.rim.is_some() && !have_rim.contains(&index) {
            commands
                .spawn((
                    Transform::default(),
                    Visibility::Hidden,
                    PickupRim { index, frame: 0. },
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Sprite::default(),
                        Transform::default(),
                        Visibility::Inherited,
                        PickupRimSprite,
                    ));
                });
        }
    }
}

fn present(
    mut commands: Commands,
    game: Res<Match>,
    content: Res<Content>,
    mut map: Query<
        (&mut Transform, Option<&BackgroundArt>),
        (
            With<MapArt>,
            Without<Body>,
            Without<Attachment>,
            Without<Health>,
            Without<HealthBg>,
            Without<Crosshair>,
            Without<Label>,
        ),
    >,
    mut bodies: Query<
        (&Body, &mut Sprite, &mut Transform, &mut Visibility),
        (
            Without<MapArt>,
            Without<Attachment>,
            Without<Health>,
            Without<HealthBg>,
            Without<Crosshair>,
            Without<Label>,
        ),
    >,
    mut weapons: Query<
        (&Attachment, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<MapArt>,
            Without<Body>,
            Without<Health>,
            Without<HealthBg>,
            Without<Crosshair>,
            Without<Label>,
        ),
    >,
    mut health: Query<
        (&Health, &mut Sprite, &mut Transform, &mut Visibility),
        (
            Without<MapArt>,
            Without<Body>,
            Without<Attachment>,
            Without<HealthBg>,
            Without<Crosshair>,
            Without<Label>,
        ),
    >,
    mut health_bg: Query<
        (&HealthBg, &mut Transform, &mut Visibility),
        (
            Without<MapArt>,
            Without<Body>,
            Without<Attachment>,
            Without<Health>,
            Without<Crosshair>,
            Without<Label>,
        ),
    >,
    mut cross: Query<
        (&AimerPart, &mut Transform, &mut Visibility),
        (
            With<Crosshair>,
            Without<MapArt>,
            Without<Body>,
            Without<Attachment>,
            Without<Health>,
            Without<HealthBg>,
            Without<Label>,
        ),
    >,
    mut texts: Query<(&Label, &mut Text2d, &mut Visibility, &mut TextColor), Without<Crosshair>>,
    mut overlays: Query<
        &mut Visibility,
        (
            With<ScreenOverlay>,
            Without<Body>,
            Without<Attachment>,
            Without<Health>,
            Without<HealthBg>,
            Without<Crosshair>,
            Without<Label>,
        ),
    >,
    tracers: Query<Entity, With<TracerArt>>,
    menu: Res<Frontend>,
    save: Res<SaveGame>,
    mut effects: Option<ResMut<effects::Effects>>,
) {
    let camera = game.camera;
    for (mut t, bg) in &mut map {
        if let Some(bg) = bg {
            let layer = &content.map.backgrounds[bg.0];
            let (left, top) = if layer.layer == "sky" {
                (0., 0.)
            } else {
                (
                    (800. - layer.usebox_width)
                        * (camera.x as f32 / (content.map.width as f32 - 800.).max(1.)),
                    (600. - layer.usebox_height)
                        * (camera.y as f32 / (content.map.height as f32 - 600.).max(1.)),
                )
            };
            *t = xy(
                left + layer.origin[0] + layer.width * 0.5,
                top + layer.origin[1] + layer.height * 0.5,
                -40. + bg.0 as f32 * 5.,
            );
        } else {
            *t = xy(
                content.map.width as f32 * 0.5 - camera.x as f32,
                content.map.height as f32 * 0.5 - camera.y as f32,
                -10.,
            );
        }
    }
    for (body, mut sprite, mut t, mut vis) in &mut bodies {
        let Some(u) = game.world.units.get(body.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let actor = content.actor(u);
        let character = &actor.definition;
        *vis = if u.dead {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        sprite.image = actor.body.clone();
        sprite.texture_atlas = Some(TextureAtlas {
            layout: actor.atlas.clone(),
            index: body_frame(character, u.animation, u.anim_tick, u.crouching),
        });
        sprite.flip_x = u.facing_left;
        sprite.color =
            Color::WHITE.with_alpha(original_ui::gameplay_ui::cloak_alpha(&game.world, body.0).0);
        let scale = u.size_scale() as f32;
        let px = (character.cell_width as f32 * 0.5 - character.pivot[0]) * scale;
        let py = (character.cell_height as f32 * 0.5 - character.pivot[1]) * scale;
        let angle = (u.rotation as f32).to_radians();
        let (sin, cos) = angle.sin_cos();
        let px = if u.facing_left { -px } else { px };
        *t = xy(
            u.pos.x as f32 - camera.x as f32 + px * cos - py * sin,
            u.pos.y as f32 - camera.y as f32 + px * sin + py * cos,
            actor_depth(body.0, 1),
        );
        t.rotation = Quat::from_rotation_z(-angle);
        t.scale = Vec3::new(scale, scale, 1.);
    }
    for (attachment, mut t, mut sprite, mut vis) in &mut weapons {
        let Some(u) = game.world.units.get(attachment.unit) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let weapon = content.weapon(u);
        let actor = content.actor(u);
        let character = &actor.definition;
        *vis = if u.dead {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        let index = body_frame(character, u.animation, u.anim_tick, u.crouching);
        let pose = &character.frames[index];
        let (part, anchor, z) = match attachment.kind {
            PartKind::Head => {
                sprite.image = if u.hero.name == "Wesley" && u.hero.color == 3 {
                    actor.head.clone()
                } else {
                    content
                        .heads
                        .get(&(u.hero.head_frame + u.hero.color.saturating_sub(1)))
                        .unwrap_or(&actor.head)
                        .clone()
                };
                sprite.texture_atlas = None;
                (&character.head, pose.head, 2)
            }
            PartKind::FrontArm => {
                *sprite = weapon.front.clone();
                (&weapon.definition.front_arm, pose.shoulder, 3)
            }
            PartKind::BackArm => {
                *sprite = weapon.back.clone();
                (&weapon.definition.back_arm, pose.shoulder, 0)
            }
        };
        let flip = if u.facing_left { -1. } else { 1. };
        sprite.color = Color::WHITE
            .with_alpha(original_ui::gameplay_ui::cloak_alpha(&game.world, attachment.unit).0);
        let body_angle = (u.rotation as f32).to_radians();
        let (sin, cos) = body_angle.sin_cos();
        let scale = u.size_scale() as f32;
        let local = Vec2::new(anchor[0] * flip, anchor[1]) * scale;
        let anchor = Vec2::new(
            u.pos.x as f32 + local.x * cos - local.y * sin,
            u.pos.y as f32 + local.x * sin + local.y * cos,
        );
        let aim = (u.aim.y as f32 - anchor.y).atan2(u.aim.x as f32 - anchor.x);
        let angle = if matches!(attachment.kind, PartKind::Head) {
            sprite.flip_x = u.facing_left;
            sprite.flip_y = false;
            head_rotation(aim, body_angle, u.facing_left)
        } else {
            sprite.flip_y = u.facing_left;
            sprite.flip_x = false;
            let clip_name = if u.reload_ticks > 0 {
                "reload"
            } else if u.fire_ticks > 0 {
                // Guns.setFrame: isDual shots alternate "<frame>_fire2".
                if u.fire_alt && weapon.definition.animations.contains_key("fire2") {
                    "fire2"
                } else {
                    "fire"
                }
            } else {
                "idle"
            };
            if let Some(clip) = weapon.definition.animations.get(clip_name) {
                let frame = if u.reload_ticks > 0 {
                    (clip.frames.len() as u32).saturating_sub(u.reload_ticks) as usize
                } else if u.fire_ticks > 0 {
                    (clip.frames.len() as u32).saturating_sub(u.fire_ticks) as usize
                } else {
                    0
                };
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = clip.frames[frame.min(clip.frames.len().saturating_sub(1))];
                }
            }
            aim
        };
        let offset = Vec2::new(
            (part.width as f32 * 0.5 - part.pivot[0]) * scale,
            (part.height as f32 * 0.5 - part.pivot[1]) * scale,
        );
        let (sin, cos) = angle.sin_cos();
        *t = xy(
            anchor.x + offset.x * cos - offset.y * sin - camera.x as f32,
            anchor.y + offset.x * sin + offset.y * cos - camera.y as f32,
            actor_depth(attachment.unit, z),
        );
        t.rotation = Quat::from_rotation_z(-angle);
        t.scale = Vec3::new(scale, scale, 1.);
    }
    for (bar, mut sprite, mut t, mut vis) in &mut health {
        let Some(u) = game.world.units.get(bar.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        *vis = if u.dead || game.screen != Screen::Game {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        sprite.color = if bar.0 == 0 {
            color(0.9, 1., 1.)
        } else if (game.world.config.mode.is_team()
            || game.world.config.mode == GameMode::OneManArmy)
            && u.team == game.world.units[0].team
        {
            color(0.1, 0.85, 0.95)
        } else {
            color(1., 0.3, 0.15)
        };
        let ratio = (u.hp / u.hp_max).clamp(0., 1.) as f32;
        sprite.custom_size = Some(Vec2::new(36. * ratio, 2.));
        *t = xy(
            u.pos.x as f32 - camera.x as f32 - 18. * (1. - ratio),
            u.pos.y as f32 - camera.y as f32 - 82.,
            30.,
        );
    }
    for (bar, mut t, mut vis) in &mut health_bg {
        let Some(u) = game.world.units.get(bar.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        *vis = if u.dead || game.screen != Screen::Game {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        *t = xy(
            u.pos.x as f32 - camera.x as f32,
            u.pos.y as f32 - camera.y as f32 - 82.,
            29.,
        );
    }
    // AI.as:300-312: lineDist is the chord the recoil cone spans at the
    // cursor distance; lines sit at +-lineDist and the circle spans 2x.
    let line_dist = {
        let u = &game.world.units[game.world.controlled_unit];
        let shoulder = u.shoulder();
        let mouse = Point::new(
            camera.x + game.pointer.x as f64,
            camera.y + game.pointer.y as f64,
        );
        let d2 = 2. * shoulder.distance(mouse).powi(2);
        (d2 - d2 * u.recoil_upper().to_radians().cos())
            .max(0.)
            .sqrt() as f32
    };
    let show = game.screen == Screen::Game
        && !game.paused
        && !game.world.units[game.world.controlled_unit].hero.no_aim;
    for (part, mut t, mut vis) in &mut cross {
        let (dx, dy, turn) = match part.0 {
            0 => (0., -line_dist, 0.),
            1 => (line_dist, 0., 90.),
            2 => (0., line_dist, 180.),
            3 => (-line_dist, 0., -90.),
            _ => (0., 0., 0.),
        };
        *t = xy(game.pointer.x + dx, game.pointer.y + dy, 90.);
        t.rotation = Quat::from_rotation_z(-(turn as f32).to_radians());
        if part.0 == 4 {
            // Natural circle art is 25.5px across.
            t.scale = Vec3::splat((line_dist * 2. / 25.5).max(0.05));
        }
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut vis in &mut overlays {
        // OriginalUi owns the source scoreboard and its backdrop.
        *vis = Visibility::Hidden;
    }
    for (label, mut text, mut vis, mut tint) in &mut texts {
        let playing = game.screen == Screen::Game && !game.paused;
        let in_menu = game.screen == Screen::Menu;
        let results = game.screen == Screen::Results;
        let p = &game.world.units[0];
        *vis = Visibility::Visible;
        tint.0 = Color::WHITE;
        match label.0 {
            LabelKind::Title => {
                text.0 = match game.screen {
                    Screen::Menu => "STRIKE FORCE".into(),
                    Screen::Results => {
                        if game.world.player_won() {
                            "VICTORY".into()
                        } else if game.world.winner.is_none() {
                            "DRAW".into()
                        } else {
                            "DEFEAT".into()
                        }
                    }
                    _ => "PAUSED".into(),
                };
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Subtitle => {
                text.0 = if in_menu {
                    "HEROES 3".into()
                } else {
                    menu.mode_name().into()
                };
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Action => {
                text.0 = if game.paused {
                    "ENTER / ESC TO RESUME".into()
                } else if results {
                    "ENTER TO PLAY AGAIN".into()
                } else if menu.campaign && !save.0.profile.mission_unlocked(menu.mission) {
                    "MISSION LOCKED".into()
                } else {
                    "ENTER / CLICK TO DEPLOY".into()
                };
                tint.0 = color(1., 0.74, 0.25);
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Hint => {
                text.0 = if in_menu {
                    if let Some(m) = menu.selected_mission() {
                        format!(
                            "{} / {} VS {} / TARGET {}",
                            m.map.to_uppercase(),
                            m.team1,
                            m.team2,
                            m.score
                        )
                    } else {
                        format!("{} MAPS / 7 MODES / [L] ARMORY", menu.maps.len())
                    }
                } else {
                    format!(
                        "{}  /  TARGET {}",
                        menu.map_id().to_uppercase(),
                        game.world.config.score_limit
                    )
                };
                tint.0 = color(0.53, 0.69, 0.73);
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Score => {
                let clock = game
                    .world
                    .remaining_ticks()
                    .map(|t| format!("     {:02}:{:02}", t / 30 / 60, t / 30 % 60))
                    .unwrap_or_default();
                text.0 = if game.world.config.mode.is_team() {
                    format!(
                        "BLUE {:02}   /   {:02} RED{clock}",
                        game.world.scores[0], game.world.scores[1],
                    )
                } else {
                    format!(
                        "SCORE {:02}  /  {}{clock}",
                        p.score, game.world.config.score_limit,
                    )
                };
                if !playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Ammo => {
                let p = &game.world.units[0];
                text.0 = if p.reload_ticks > 0 {
                    format!("RELOADING  {:.1}", p.reload_ticks as f32 / 30.)
                } else {
                    format!("{}  {:02} / {}", p.weapon_name, p.ammo, p.spare_ammo)
                };
                if !playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Status => {
                let p = &game.world.units[0];
                text.0 = if p.dead {
                    format!("RESPAWN  {:.1}", p.respawn_ticks as f32 / 30.)
                } else {
                    format!(
                        "HP {:03}  ARM {:03}",
                        p.hp.max(0.) as u32,
                        p.armor.max(0.) as u32
                    )
                };
                if !playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Help => {
                if !playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Profile => {
                text.0 = format!(
                    "LEVEL {:02}   XP {} / {}   CREDITS {}   WINS {}",
                    save.0.profile.level,
                    save.0.profile.xp,
                    save.0.profile.next_exp(),
                    save.0.profile.credits,
                    save.0.profile.wins
                );
                tint.0 = color(0.66, 0.79, 0.80);
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::MapChoice => {
                text.0 = if in_menu {
                    format!("<   {}   >", menu.map_title())
                } else {
                    format!(
                        "KILLS {:02}    DEATHS {:02}    SCORE {}",
                        p.kills, p.deaths, p.score
                    )
                };
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::ModeChoice => {
                text.0 = if in_menu {
                    format!("<   {}   >", menu.mode_name())
                } else if let Some(reward) = &game.reward {
                    format!("+{} XP    +{} CREDITS", reward.xp, reward.credits)
                } else {
                    format!(
                        "BLUE {}    /    RED {}",
                        game.world.scores[0], game.world.scores[1]
                    )
                };
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::ModeDescription => {
                text.0 = if in_menu {
                    if menu
                        .selected_mission()
                        .is_some_and(|m| !m.unsupported_scripted_features.is_empty())
                    {
                        "BASE RULES ONLY / SPECIAL MISSION EFFECTS PENDING".into()
                    } else {
                        menu.selected_mission()
                            .filter(|m| !m.description.is_empty())
                            .map(|m| m.description.chars().take(72).collect())
                            .unwrap_or_else(|| menu.description().into())
                    }
                } else if results {
                    if game.reward.is_some() {
                        "Progress saved automatically after the match.".into()
                    } else if game.match_id.is_empty() {
                        "Practice match / progression unchanged.".into()
                    } else {
                        "Progress could not be saved. See message below.".into()
                    }
                } else {
                    "Simulation paused. Your squad is waiting.".into()
                };
                tint.0 = color(0.56, 0.70, 0.73);
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Difficulty => {
                text.0 = if in_menu {
                    if let Some(m) = menu.selected_mission() {
                        format!(
                            "[F] {}         SQUADS {} VS {}",
                            DIFFICULTIES[menu.difficulty], m.team1, m.team2
                        )
                    } else {
                        format!(
                            "[F] {}         [B] SQUAD {}",
                            DIFFICULTIES[menu.difficulty], menu.team_size
                        )
                    }
                } else {
                    format!(
                        "MATCH TIME {:02}:{:02}",
                        game.world.tick / 30 / 60,
                        game.world.tick / 30 % 60
                    )
                };
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Campaign => {
                text.0 = if in_menu {
                    format!(
                        "[C] {}   /   CAMPAIGN {} / {}",
                        if menu.campaign {
                            "CAMPAIGN"
                        } else {
                            "CUSTOM BATTLE"
                        },
                        save.0.profile.completed_missions(),
                        menu.missions.len()
                    )
                } else {
                    "[H] RETURN TO OPERATIONS".into()
                };
                tint.0 = color(0.86, 0.65, 0.30);
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Notice => {
                text.0 = menu.notice.chars().take(88).collect();
                tint.0 = color(1., 0.67, 0.39);
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Navigation => {
                text.0 = if in_menu {
                    format!(
                        "ARROWS map / mode   [L] armory   [M] SOUND {}   ESC quit",
                        if game.muted { "OFF" } else { "ON" }
                    )
                } else {
                    "ENTER replay / resume    H operations    M sound".into()
                };
                tint.0 = color(0.48, 0.63, 0.66);
                if playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Objective => {
                text.0 = match game.world.config.mode {
                    GameMode::CaptureTheFlag => {
                        "CAPTURE THE ENEMY FLAG / RETURN TO YOUR BASE".into()
                    }
                    GameMode::Domination => "CAPTURE AND HOLD THE CONTROL ZONES".into(),
                    GameMode::OneManArmy => game
                        .world
                        .juggernaut
                        .map(|i| {
                            format!(
                                "ONE MAN ARMY: {}",
                                if i == 0 {
                                    "YOU".into()
                                } else {
                                    format!("SOLDIER {:02}", i)
                                }
                            )
                        })
                        .unwrap_or_default(),
                    _ => format!(
                        "{}   /   TARGET {}   /   TAB SCOREBOARD",
                        menu.mode_name(),
                        game.world.config.score_limit
                    ),
                };
                if !playing {
                    *vis = Visibility::Hidden;
                }
            }
            LabelKind::Scoreboard => {
                // OriginalUi::render owns Tab's source ScoreBar rows. Keeping
                // the legacy text visible draws a second table through them.
                text.0.clear();
                *vis = Visibility::Hidden;
            }
            LabelKind::Killfeed => {
                text.0 = game.killfeed.clone();
                tint.0 = color(1., 0.74, 0.25);
                if !playing || game.world.tick > game.killfeed_until {
                    *vis = Visibility::Hidden;
                }
            }
        }
        if in_menu && menu.armory {
            let id = profile::WEAPON_IDS[menu.weapon];
            let weapon = weapon_id(id);
            let owned = save.0.profile.owns_weapon(id);
            let equipped = save.0.profile.equipped_weapon == id;
            match label.0 {
                LabelKind::Hint => text.0 = "SQUAD ARMORY / ORIGINAL LEVEL 1 WEAPONS".into(),
                LabelKind::MapChoice => text.0 = format!("<   {}   >", weapon.name()),
                LabelKind::ModeChoice => {
                    text.0 = if equipped {
                        "EQUIPPED".into()
                    } else if owned {
                        "OWNED / READY TO EQUIP".into()
                    } else {
                        format!("REQUISITION: {} CREDITS", profile::WEAPON_PRICE)
                    }
                }
                LabelKind::ModeDescription => {
                    text.0 = "Equipment is saved and used in your next custom battle.".into()
                }
                LabelKind::Difficulty => {
                    text.0 = format!(
                        "{} / MAGAZINE {}",
                        if weapon.is_pistol() {
                            "PISTOL"
                        } else {
                            "RIFLE"
                        },
                        weapon.capacity()
                    )
                }
                LabelKind::Campaign => text.0 = "[L] RETURN TO OPERATIONS".into(),
                LabelKind::Action => {
                    text.0 = if equipped {
                        "EQUIPPED".into()
                    } else if owned {
                        "ENTER / CLICK TO EQUIP".into()
                    } else {
                        format!("BUY / {} CREDITS", profile::WEAPON_PRICE)
                    }
                }
                LabelKind::Navigation => {
                    text.0 = "LEFT / RIGHT weapon   ENTER buy / equip   L / ESC return".into()
                }
                _ => {}
            }
        }
    }
    for entity in &tracers {
        commands.entity(entity).despawn();
    }
    let final_tracers = effects
        .as_mut()
        .map(|fx| fx.take_final_tracers())
        .unwrap_or_default();
    if game.arena_visible() {
        // Preserve the killing shot across batched fixed ticks until rendered.
        let traces = if final_tracers.is_empty() {
            &game.world.tracers
        } else {
            &final_tracers
        };
        for tracer in traces {
            for layer in &tracer.layers {
                let rgba = Color::srgba(
                    ((layer.color >> 16) & 255) as f32 / 255.,
                    ((layer.color >> 8) & 255) as f32 / 255.,
                    (layer.color & 255) as f32 / 255.,
                    layer.alpha as f32,
                );
                for [from, to] in &tracer.segments {
                    let dx = (to.x - from.x) as f32;
                    let dy = (to.y - from.y) as f32;
                    let mut t = xy(
                        ((to.x + from.x) * 0.5 - camera.x) as f32,
                        ((to.y + from.y) * 0.5 - camera.y) as f32,
                        // Arena.midCont: under the front scenery (map_decor).
                        19.5,
                    );
                    t.rotation = Quat::from_rotation_z(-dy.atan2(dx));
                    commands.spawn((
                        Sprite::from_color(rgba, Vec2::new(dx.hypot(dy), layer.width as f32)),
                        t,
                        TracerArt,
                    ));
                }
            }
        }
    }
}

fn smoke_capture(
    mut commands: Commands,
    mut game: ResMut<Match>,
    content: Res<Content>,
    assets: Res<AssetServer>,
    actors: Res<gameplay_actor::GameplayActors>,
    options: Res<Options>,
    ragdolls: Query<(), With<ragdoll::Ragdoll>>,
    feed: Res<original_ui::gameplay_ui::killfeed::Feed>,
    effects: Res<effects::Effects>,
    mut shot_evidence: Local<(u64, u64, usize)>,
    mut capture_frame: Local<Option<u64>>,
) {
    if !assets.is_loaded_with_dependencies(content.map_image.id())
        || !assets.is_loaded_with_dependencies(content.body.id())
        || (game.screen == Screen::Game
            && game.world.tick == 0
            && !actors.ready_for_spawn(&game.world, &content.character, &assets))
    {
        return;
    }
    if game.world.tick != shot_evidence.0 {
        shot_evidence.0 = game.world.tick;
        shot_evidence.1 += game
            .world
            .events
            .iter()
            .filter(|event| matches!(event, Event::Shot { .. }))
            .count() as u64;
        let segments = game
            .world
            .tracers
            .iter()
            .map(|tracer| tracer.segments.len())
            .sum::<usize>();
        shot_evidence.2 = shot_evidence.2.max(segments);
    }
    game.frame += 1;
    let limit = options.frames.unwrap_or(u64::MAX);
    let capture_headshot = options.capture_event.as_deref() == Some("headshot")
        && effects.visible_headshot(game.camera);
    let capture_match_end = options.capture_event.as_deref() == Some("match_end")
        && game.screen == Screen::Results
        && (43..123).contains(&game.end_ticks);
    let capture_end_start = options.capture_event.as_deref() == Some("match_end_start")
        && game.screen == Screen::Results
        && game.end_ticks < 3;
    if (game.frame >= limit || capture_headshot || capture_match_end || capture_end_start)
        && !game.captured
    {
        game.captured = true;
        *capture_frame = Some(game.frame);
        println!(
            "SFH_FEEDBACK_CAPTURE headshot={} match_end={} end_ticks={} frame={}",
            capture_headshot, capture_match_end, game.end_ticks, game.frame
        );
        let combat = effects.combat_evidence();
        println!(
            "SFH_COMBAT_FX muzzle={} surface_impacts={} blood={} sparks={}",
            combat.muzzle_bursts, combat.surface_impacts, combat.blood_bursts, combat.spark_bursts
        );
        if let Some(path) = &options.capture {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path.clone()));
        }
        println!(
            "SFH_SMOKE ticks={} scores={:?} units={} screen={} ragdolls={} deaths={} feed_rows={} spawning={} tracer_segments={} projectiles={} shots_observed={} max_tracer_segments={}",
            game.world.tick,
            game.world.scores,
            game.world.units.len(),
            match game.screen {
                Screen::Menu => "menu",
                Screen::Game => "game",
                Screen::Results => "results",
            },
            ragdolls.iter().count(),
            game.world.units.iter().map(|unit| unit.deaths).sum::<u32>(),
            feed.active_rows(),
            game.world
                .units
                .iter()
                .filter(|unit| !unit.dead && unit.spawn_ticks > 0)
                .count(),
            game.world
                .tracers
                .iter()
                .map(|tracer| tracer.segments.len())
                .sum::<usize>(),
            game.world.projectiles.len(),
            shot_evidence.1,
            shot_evidence.2
        );
    }
    if game.frame >= capture_frame.unwrap_or(limit).saturating_add(45) {
        commands.write_message(AppExit::Success);
    }
}

#[cfg(test)]
mod match_preview_tests {
    use super::*;

    #[test]
    fn squad_preview_selects_source_readiness_and_global_respawn_without_advancing() {
        let (mut app, path) = crate::input_tests::fixture(Screen::Game);
        for state in ["alive", "dead", "spectate"] {
            let mut game = app.world_mut().resource_mut::<Match>();
            let value = format!("squad:{state}:red");
            apply_match_preview(&mut game, &value);
            assert_eq!(
                game.world
                    .units
                    .iter()
                    .map(|u| u.hero.status)
                    .collect::<Vec<_>>(),
                [100, 200, 300, 400]
            );
            assert_eq!(game.hero_ids.len(), 4);
            assert_eq!(game.world.units[0].dead, state != "alive");
            assert_eq!(game.spectate, (state == "spectate").then_some(2));
            let tick = game.world.tick;
            apply_match_preview(&mut game, &value);
            assert_eq!(game.world.tick, tick);
            assert_eq!(
                game.world.units[0].respawn_ticks,
                if state == "alive" { 0 } else { 75 }
            );
        }
        drop(app);
        crate::input_tests::cleanup(&path);
    }

    #[test]
    fn status_preview_applies_real_team_boosts_and_stays_repeatable() {
        let (mut app, path) = crate::input_tests::fixture(Screen::Game);
        let before_profile =
            serde_json::to_string(&app.world().resource::<SaveGame>().0.profile).unwrap();
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            for value in [
                "status:critboost",
                "status:rofboost",
                "status:heal",
                "status:armor",
                "status:fire",
                "status:acid",
                "status:ice",
                "status:zap",
                "status:crap",
                "status:rage",
                "status:jug",
                "status:inspire",
                "status:mixed",
                "mixed:zap",
            ] {
                apply_match_preview(&mut game, value);
                assert_eq!(game.world.units.len(), 3);
                assert!(!game.world.finished);
                assert!(matches!(
                    game.world.outcome,
                    sfh_core::MatchOutcome::InProgress
                ));
                assert!(
                    game.world
                        .units
                        .iter()
                        .all(|u| !u.dead && u.spawn_ticks == 0 && u.status_visual.is_none())
                );
                let tick = game.world.tick;
                let positions: Vec<_> = game.world.units.iter().map(|u| u.pos).collect();
                let states: Vec<_> = game.world.units.iter().map(|u| u.status.clone()).collect();
                apply_match_preview(&mut game, value);
                assert_eq!(game.world.tick, tick);
                assert_eq!(
                    game.world.units.iter().map(|u| u.pos).collect::<Vec<_>>(),
                    positions
                );
                assert_eq!(
                    game.world
                        .units
                        .iter()
                        .map(|u| u.status.clone())
                        .collect::<Vec<_>>(),
                    states
                );
                assert!(
                    game.world
                        .units
                        .windows(2)
                        .all(|u| u[0].team == u[1].team && u[0].animation == u[1].animation)
                );
            }
            apply_match_preview(&mut game, "status:critboost");
            assert!(game.world.units.iter().all(|u| u.status.crit_boost == 240));
            apply_match_preview(&mut game, "status:rofboost");
            assert!(game.world.units.iter().all(|u| u.status.aim_boost == 240));
            apply_match_preview(&mut game, "status:mixed");
            assert!(
                game.world
                    .units
                    .iter()
                    .all(|u| u.status.fire == 180 && u.status.regen_boost == 240 && u.armor > 0.)
            );
        }
        assert_eq!(
            serde_json::to_string(&app.world().resource::<SaveGame>().0.profile).unwrap(),
            before_profile
        );
        drop(app);
        crate::input_tests::cleanup(&path);
    }
}
