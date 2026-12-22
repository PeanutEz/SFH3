//! Original Flash screen plates and node positions, with native interactive state.
use super::*;
use crate::asset_reader::display_texture;
use serde::Deserialize;
#[path = "dialog_ui.rs"]
pub mod dialog;
#[path = "flow_ui.rs"]
mod flow_ui;
#[path = "gameplay_ui.rs"]
pub mod gameplay_ui;
#[path = "hero_ui.rs"]
mod hero_ui;
#[path = "inventory_ui.rs"]
mod inventory_ui;
#[path = "itembox_ui.rs"]
mod itembox_ui;
#[path = "menu_actor.rs"]
mod menu_actor;
#[path = "mission_ui.rs"]
mod mission_ui;
#[path = "on_demand_art.rs"]
pub mod on_demand;
#[path = "progression_ui.rs"]
mod progression_ui;
#[path = "results_ui.rs"]
mod results_ui;
#[path = "title_ui.rs"]
pub mod title_ui;
#[path = "ui_motion.rs"]
pub mod ui_motion;
#[path = "ui_theme.rs"]
pub mod ui_theme;
pub use progression_ui::animate as animate_progress;

#[derive(Deserialize)]
struct UiCatalog {
    #[serde(default)]
    hover_buttons: Vec<HoverButton>,
    #[serde(default)]
    campaign: serde_json::Value,
    screens: Vec<UiScreen>,
    #[serde(default)]
    icons: Vec<UiIcon>,
    #[serde(default)]
    bars: Vec<UiBar>,
    #[serde(default)]
    map_previews: Vec<UiMapPreview>,
}
#[derive(Deserialize)]
struct HoverButton {
    screen: String,
    #[serde(default)]
    name: String,
    hit_rect: [f32; 4],
    rect: [f32; 4],
    over: String,
    down: String,
}
#[derive(Deserialize)]
struct UiBar {
    id: String,
    image: String,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    #[serde(default)]
    fill_direction: String,
}
#[derive(Deserialize)]
struct ScoreFill {
    id: String,
    atlas: String,
    rect: [f32; 4],
    cell_width: u32,
    cell_height: u32,
    columns: u32,
    frames: u32,
}
#[derive(Deserialize)]
struct HudFeedbackCatalog {
    score_fills: Vec<ScoreFill>,
    start: HudStart,
}
#[derive(Deserialize)]
struct HudStart {
    text: HudStartPiece,
    bar: HudStartPiece,
    frames: Vec<HudStartFrame>,
    starts_at_frame: u32,
}
#[derive(Deserialize)]
struct HudStartPiece {
    texture: String,
    width: f32,
    height: f32,
    pivot: [f32; 2],
}
#[derive(Deserialize)]
struct HudStartFrame {
    source_frame: u32,
    #[serde(default)]
    text: Option<HudStartPlacement>,
    #[serde(default)]
    bar: Option<HudStartPlacement>,
}
#[derive(Deserialize)]
struct HudStartPlacement {
    matrix: [f32; 6],
    mult: [f32; 4],
    #[serde(default)]
    texture: Option<String>,
}
#[derive(Deserialize)]
struct UiMapPreview {
    id: String,
    image: String,
}
#[derive(Deserialize)]
struct UiIcon {
    id: String,
    image: String,
    width: f32,
    height: f32,
    #[serde(default)]
    density: f32,
    pivot: [f32; 2],
}
#[derive(Deserialize)]
struct IconCatalog {
    guns: Vec<GunIcon>,
}
#[derive(Deserialize)]
struct GunIcon {
    id: String,
    texture: String,
}
#[derive(Deserialize)]
struct Perk {
    id: String,
    #[serde(default, rename = "type")]
    kind: i8,
    name: String,
    description: String,
    #[serde(default)]
    armor_name: String,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    icon_width: f32,
    #[serde(default)]
    icon_height: f32,
    #[serde(default)]
    armor_icon: Option<String>,
}
#[derive(Deserialize)]
struct Perks {
    perks: Vec<Perk>,
}
#[derive(Deserialize)]
struct UiScreen {
    #[serde(default)]
    angles: Vec<f32>,
    #[serde(default)]
    width: f32,
    #[serde(default)]
    height: f32,
    #[serde(default)]
    pivot: [f32; 2],
    id: String,
    image: String,
    #[serde(default)]
    class_text: HashMap<String, serde_json::Value>,
    #[serde(default)]
    nodes: Vec<UiNode>,
    /// Frame sheets (title heroes): cell count and grid columns.
    #[serde(default)]
    frames: u32,
    #[serde(default)]
    columns: u32,
    #[serde(default)]
    cell_pixel_width: f32,
    #[serde(default)]
    cell_pixel_height: f32,
}
#[derive(Deserialize)]
struct UiNode {
    name: String,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    #[serde(default)]
    color: String,
    #[serde(default)]
    matrix: Vec<f32>,
    /// DefineEditText font id, size and alignment (text nodes only).
    #[serde(default)]
    font: Option<u32>,
    #[serde(default)]
    font_size: Option<f32>,
    #[serde(default)]
    align: Option<String>,
}
#[derive(Clone, Debug)]
enum Action {
    HeroRoster,
    /// Logo_Splash bt_play: S_Shot, flash, fade to black, then the menu.
    TitlePlay,
    /// Settings volume step: ("music" | "sound", -1 | 1).
    Volume(&'static str, i8),
    /// Menu.as box_right primary/secondary/gun/armor box -> heroesInv.
    OpenPicker(u8),
    PickerUnequip,
    /// GetItem "Yes" on a buy/sell/build prompt.
    Confirmed(Box<Action>),
    ConfirmNo,
    ClaimKnight,
    QuitPrompt(bool),
    Song(i32),
    RenameHero,
    ResultsSummary,
    DismissUnlock,
    RewardSell,
    RewardSellConfirm(bool),
    ResetPrompt,
    ResetConfirm,
    ResetCancel,
    Back,
    CampaignScroll(f32),
    CustomAdjust(&'static str, i32),
    SquadCodeMode(bool),
    PasteSquadCode,
    CopySquadCode,
    SpinSlots,
    ClaimSlotPrize(bool),
    SlotSellPrompt,
    SlotSellCancel,
    Page(&'static str),
    Hero(u64),
    Item(u64),
    Mission(usize),
    SelectClass(usize),
    ToggleSquad,
    Buy,
    Equip(bool),
    Sell,
    Upgrade,
    Build,
    Recruit,
    Perk(usize, usize),
    Daily,
    Category(Option<u8>),
    InventoryCategory(u8),
    Attachment(u64),
    BuyAttachment,
    EquipAttachment,
    SellAttachment,
    Unequip(bool),
    Dismiss,
    ItemPage(i32),
    MissionPage(i32),
    Blueprint(String),
    BlueprintPage(i32),
    CycleMap(i32),
    CycleMode(i32),
    Difficulty,
    SquadSize,
    CustomEnemies,
    CustomScore,
    CustomModifier,
    Deploy,
    Mute,
    Costume,
    Color(u8),
    RecruitPanel,
    DismissConfirm,
    CancelDismiss,
    SquadRemove(u64),
    SquadCaptain(u64),
    SquadPick(usize),
    Preference(&'static str),
    UnequipAttachment(bool),
    Exit,
    Resume,
    ReturnToMenu,
}
#[derive(Clone)]
struct Hit {
    rect: [f32; 4],
    action: Action,
}
fn hovered_hit(hits: &[Hit], pointer: Vec2, inside: bool) -> Option<usize> {
    inside
        .then(|| {
            hits.iter().rposition(|hit| {
                hit.rect[2] > 0.
                    && hit.rect[3] > 0.
                    && pointer.x >= hit.rect[0]
                    && pointer.x <= hit.rect[0] + hit.rect[2]
                    && pointer.y >= hit.rect[1]
                    && pointer.y <= hit.rect[1] + hit.rect[3]
            })
        })
        .flatten()
}

#[derive(Component)]
pub(super) struct NativeButtonVisual {
    hit: usize,
    base: Transform,
    tint: Color,
    progress: f32,
}
#[derive(Default)]
pub(super) struct HoverPresentation {
    entities: Vec<Entity>,
    source: Option<Entity>,
    alpha: f32,
    outline: ui_motion::OutlineFade,
    plate: Option<Entity>,
}

fn button_feedback(progress: f32, pressed: bool) -> (f32, f32) {
    (
        1. + progress * if pressed { -0.025 } else { 0.045 },
        progress,
    )
}

// Fallback for native controls not backed by an original SimpleButton. Source
// controls use their actual SWF over/down artwork, including source scaling.
fn hover_feedback(
    commands: &mut Commands,
    entities: &mut Vec<Entity>,
    rect: Option<[f32; 4]>,
    alpha: f32,
) {
    if entities.is_empty() {
        for _ in 0..4 {
            entities.push(
                commands
                    .spawn((Sprite::default(), Transform::default(), Visibility::Hidden))
                    .id(),
            );
        }
    }
    for (index, entity) in entities.iter().enumerate() {
        if let Some([x, y, w, h]) = rect {
            let line = match index {
                0 => [x, y, w, 1.5],
                1 => [x, y + h - 1.5, w, 1.5],
                2 => [x, y, 1.5, h],
                _ => [x + w - 1.5, y, 1.5, h],
            };
            commands.entity(*entity).insert((
                Sprite::from_color(
                    color(1., 0.8, 0.).with_alpha(alpha),
                    Vec2::new(line[2], line[3]),
                ),
                xy(line[0] + line[2] * 0.5, line[1] + line[3] * 0.5, 119.),
                Visibility::Inherited,
            ));
        } else {
            commands.entity(*entity).insert(Visibility::Hidden);
        }
    }
}
/// Sprite 2777 buttons (button 2338): bt_change over = white 30%, down =
/// black 80% on the whole plate; bt_remove tinted red 30% / 80%.
fn deploy_plate_hover(
    commands: &mut Commands,
    entity: &mut Option<Entity>,
    hit: Option<&Hit>,
    pressed: bool,
) {
    let id = *entity.get_or_insert_with(|| {
        commands
            .spawn((Sprite::default(), Transform::default(), Visibility::Hidden))
            .id()
    });
    let tint = match hit.map(|hit| &hit.action) {
        Some(Action::SquadPick(_)) if pressed => Some(Color::BLACK.with_alpha(0.8)),
        Some(Action::SquadPick(_)) => Some(Color::WHITE.with_alpha(0.3)),
        Some(Action::SquadRemove(_)) => {
            Some(color(1., 0., 0.).with_alpha(if pressed { 0.8 } else { 0.3 }))
        }
        _ => None,
    };
    match (hit, tint) {
        (Some(hit), Some(tint)) => {
            let [x, y, w, h] = hit.rect;
            commands.entity(id).insert((
                Sprite::from_color(tint, Vec2::new(w, h)),
                xy(x + w * 0.5, y + h * 0.5, 109.04),
                Visibility::Inherited,
            ));
        }
        _ => {
            commands.entity(id).insert(Visibility::Hidden);
        }
    }
}
fn source_hover_feedback(
    commands: &mut Commands,
    entity: &mut Option<Entity>,
    ui: &OriginalUi,
    screen: &str,
    rect: Option<[f32; 4]>,
    pointer: Vec2,
    pressed: bool,
) -> bool {
    let button = rect.and_then(|hit| {
        // A modal's full-screen dismiss target must not enable a disabled
        // source button that happens to lie underneath the pointer.
        if hit[2] >= 790. && hit[3] >= 590. {
            return None;
        }
        ui.hover_buttons.iter().find(|button| {
            let source_rect = if screen == "recruit_modal" {
                flow_ui::recruit_rect(button.hit_rect)
            } else {
                button.hit_rect
            };
            button.screen == screen
                && pointer.x >= source_rect[0]
                && pointer.x <= source_rect[0] + source_rect[2]
                && pointer.y >= source_rect[1]
                && pointer.y <= source_rect[1] + source_rect[3]
                && (hit
                    .iter()
                    .zip(source_rect)
                    .all(|(a, b)| (*a - b).abs() < 1.)
                    || (hit[0] <= source_rect[0]
                        && hit[1] <= source_rect[1]
                        && hit[0] + hit[2] >= source_rect[0] + source_rect[2]
                        && hit[1] + hit[3] >= source_rect[1] + source_rect[3]))
        })
    });
    let Some(button) = button else {
        if let Some(entity) = *entity {
            commands.entity(entity).insert(Visibility::Hidden);
        }
        return false;
    };
    let Some(image) = ui
        .images
        .get(if pressed { &button.down } else { &button.over })
    else {
        return false;
    };
    let target = *entity.get_or_insert_with(|| commands.spawn_empty().id());
    let [x, y, width, height] = if screen == "recruit_modal" {
        flow_ui::recruit_rect(button.rect)
    } else {
        button.rect
    };
    commands.entity(target).insert((
        Sprite {
            image: image.clone(),
            custom_size: Some(Vec2::new(width, height)),
            ..default()
        },
        xy(
            x + width * 0.5,
            y + height * 0.5,
            if screen.ends_with("_modal") {
                119.5
            } else if button.name == "bt_slots" {
                // The store keeper frame (z 101) covers the slot machine's
                // glow; its price/description text stays on top (z 112).
                101.5
            } else {
                100.5
            },
        ),
        Visibility::Inherited,
    ));
    true
}
#[derive(Resource)]
pub struct OriginalUi {
    pub cinematic_request: Option<cinematics::CinematicCompletion>,
    /// Heroes box_left.txt_name being edited (focused input text).
    rename: Option<String>,
    hero_roster_open: bool,
    results_summary: bool,
    reset_pending: bool,
    options_return: String,
    /// CLI preview of a GetItem popup; live popups come from profile.pending_rewards.
    preview_reward: Option<profile::RewardNotice>,
    reward_sell_confirm: bool,
    /// Set each input pass: a GetItem popup owns the Missions page.
    reward_open: bool,
    /// Hud.as:464-487 Quit -> Confirm/Cancel.
    quit_confirm: bool,
    pub dialog: Option<dialog::Open>,
    /// GetItem buy/sell/build prompt: (question, action on Yes).
    confirm: Option<(String, Action)>,
    /// Menu.tempSt for heroesInv: 0 primary, 1 secondary, 2 weaponMod, 3 armorMod.
    equip_slot: Option<u8>,
    /// PostGame showedChar: the hero that last levelled up.
    results_showcase: Option<u64>,
    /// Level-up pops still animating: (hero, seconds left).
    levelup_flash: Vec<(u64, f32)>,
    results_done: bool,
    /// PostGame.char.x easing from 800 to 600 when the showcased hero changes.
    showcase_x: f32,
    /// Source start tick and elapsed seconds for the PostGame level-up.
    levelup_clip: Option<(u32, f32)>,
    /// Workshop upgradedisplay: (success, seconds since gotoAndPlay).
    upgrade_clip: Option<(bool, f32)>,
    /// Menu.hover alpha (InfoBox tooltip fade).
    info_alpha: f32,
    info_current: Option<(u8, Vec2, String, String)>,
    /// heroesInv: gun currently in the picked slot, for ItemBox.compareGun.
    picker_compare: Option<profile::WeaponItem>,
    /// SH.playSound cues raised by menu actions, played by `play_ui_sounds`.
    sounds: Vec<&'static str>,
    campaign_scroll: f32,
    campaign_motion: mission_ui::Motion,
    campaign_art: serde_json::Value,
    hover_buttons: Vec<HoverButton>,
    screens: HashMap<String, UiScreen>,
    images: HashMap<String, Handle<Image>>,
    /// ItemBox.bg (symbol2189) painted rect per `item_bg_*` image, source units.
    /// Large animation groups held in `images` only while they are needed.
    on_demand: on_demand::OnDemandArt,
    item_backgrounds: HashMap<String, [f32; 4]>,
    font: Handle<Font>,
    font_book: Handle<Font>,
    font_light: Handle<Font>,
    font_black: Handle<Font>,
    font_medium: Handle<Font>,
    /// Font 2053 (Xoireqe): heroCont "Heroes" title and mc_status.
    font_title: Handle<Font>,
    icons: HashMap<String, Handle<Image>>,
    portraits: HashMap<String, Handle<Image>>,
    badges: HashMap<String, Handle<Image>>,
    badge_geometry: HashMap<String, ([f32; 2], [f32; 2])>,
    bars: HashMap<String, (UiBar, Handle<Image>)>,
    score_fills: HashMap<String, (ScoreFill, Handle<Image>)>,
    hud_start: HudStart,
    hud_start_text: Handle<Image>,
    hud_start_bar: Handle<Image>,
    hud_start_variants: HashMap<String, Handle<Image>>,
    map_previews: HashMap<String, Handle<Image>>,
    perks: HashMap<String, Perk>,
    perk_icons: HashMap<String, Handle<Image>>,
    pub page: String,
    pub deploy: bool,
    selected_item: Option<u64>,
    selected_class: usize,
    item_page: usize,
    blueprint_page: usize,
    mission_page: usize,
    category: Option<u8>,
    selected_attachment: Option<u64>,
    hits: Vec<Hit>,
    dirty: bool,
    signature: String,
    recruiting: bool,
    dismiss_pending: Option<u64>,
    pub(crate) menu_actors: Option<menu_actor::MenuActors>,
    animation_tick: u32,
    squad_picker: Option<usize>,
    /// Seconds since PLAY while Logo_Splash frames 14-70 play out.
    title_play: Option<f32>,
    /// (hero id, start tick) of the Menu.hiredHero "hire" timeline.
    hire_pose: Option<(u64, u32)>,
    /// ItemBox.heroLevel for the heroesInv picker (Can't Equip colouring).
    picker_level: Option<u32>,
    /// Menu.as SD.squad while Deploy is open: five slots, None = -1 (an
    /// empty plate). The profile keeps the compact list.
    deploy_slots: Option<[Option<u64>; 5]>,
    progress: progression_ui::Presentation,
    inventory_motion: inventory_ui::Motion,
    itembox_art: Option<std::sync::Arc<itembox_ui::Art>>,
    itembox_motion: itembox_ui::Motion,
    itembox_pointer: Option<Vec2>,
    slot_started: Option<(u64, f64)>,
    slot_elapsed_ticks: u32,
    slot_sell_pending: bool,
}
#[derive(Component)]
pub struct OriginalUiArt;
impl OriginalUi {
    pub(crate) fn results_finished(&self) -> bool {
        self.results_summary && self.results_done
    }
    #[cfg(test)]
    pub(crate) fn pause_state(&self) -> (bool, &[&'static str]) {
        (self.quit_confirm, &self.sounds)
    }
    /// Menu.as:503-505: SD.mapItem[0] is shown on the Missions page. A hire
    /// (GetItem bt_hire -> InitHiredHero) shows right where it happened.
    fn reward_notice<'a>(
        &'a self,
        profile: &'a profile::Profile,
    ) -> Option<&'a profile::RewardNotice> {
        self.preview_reward.as_ref().or_else(|| {
            let first = profile.pending_rewards.first();
            (self.page == "missions" || matches!(first, Some(profile::RewardNotice::Hired { .. })))
                .then_some(first)
                .flatten()
        })
    }
    pub fn preview_dismiss(&mut self, hero: u64) {
        self.page = "heroes".into();
        self.hero_roster_open = true;
        self.dismiss_pending = Some(hero);
    }
    pub fn preview_flow(&mut self, page: &str) {
        match page {
            "recruit" => {
                self.page = "heroes".into();
                self.recruiting = true;
            }
            "unlock" => {
                self.page = "missions".into();
                self.preview_reward = Some(profile::RewardNotice::Class {
                    class_id: "gun".into(),
                });
            }
            "postgame" => self.results_summary = true,
            _ => {}
        }
    }
    /// `--menu-page sellprompt`: the GetItem sell prompt for the first gun.
    pub fn preview_sell_prompt(&mut self, profile: &profile::Profile) {
        self.page = "inventory".into();
        self.selected_item = profile.inventory.first().map(|item| item.id);
        self.confirm = confirm_question(self, profile, &Action::Sell).map(|q| (q, Action::Sell));
        self.dirty = true;
    }
    pub fn preview_item(&mut self, id: u64, profile: &profile::Profile) {
        self.selected_item = Some(id);
        if self.page != "store" {
            self.category = profile
                .item(id)
                .and_then(|g| profile::weapon_definition(&g.weapon_id))
                .map(|g| g.weapon_type);
        }
        self.item_page = profile
            .inventory
            .iter()
            .position(|item| item.id == id)
            .unwrap_or(0)
            / inventory_ui::page_size(&self.page);
        self.dirty = true;
    }
    pub fn load(root: &std::path::Path, assets: &AssetServer) -> Self {
        let catalog: UiCatalog = read_json(root.join("derived/scripts/ui.json"));
        let feedback: HudFeedbackCatalog =
            read_json(root.join("derived/scripts/hud_feedback.json"));
        let hud_start_text = display_texture(assets, feedback.start.text.texture.clone());
        let hud_start_bar = display_texture(assets, feedback.start.bar.texture.clone());
        let hud_start_variants = feedback
            .start
            .frames
            .iter()
            .filter_map(|frame| frame.text.as_ref()?.texture.as_ref())
            .map(|path| (path.clone(), display_texture(assets, path.clone())))
            .collect();
        let score_fills = feedback
            .score_fills
            .into_iter()
            .map(|fill| {
                let image = display_texture(assets, fill.atlas.clone());
                (fill.id.clone(), (fill, image))
            })
            .collect();
        let mut screens = HashMap::new();
        let mut images = HashMap::new();
        let mut on_demand = on_demand::OnDemandArt::default();
        let mut item_backgrounds = HashMap::new();
        for screen in catalog.screens {
            on_demand.add(&mut images, assets, &screen.id, &screen.image);
            screens.insert(screen.id.clone(), screen);
        }
        // Workshop upgradedisplay (symbol2762) success 2-42 / fail 44-87.
        for frame in (2..=42).chain(44..=87) {
            let path = format!("derived/images/ui_upgrade_{frame}.png");
            if root.join(&path).exists() {
                on_demand.add(&mut images, assets, &format!("upgrade_{frame}"), &path);
            }
        }
        // PostGame.levelup (symbol2102): 30 stage-sized frames.
        for frame in 1..=30 {
            let path = format!("derived/images/ui_levelup_{frame}.png");
            if root.join(&path).exists() {
                on_demand.add(&mut images, assets, &format!("levelup_{frame}"), &path);
            }
        }
        // NewSkill (symbol2071) arrow for heroes with an unchosen perk.
        if root.join("derived/images/ui_newskill.png").exists() {
            images.insert(
                "newskill".into(),
                display_texture(assets, "derived/images/ui_newskill.png"),
            );
        }
        // Medal card frames and Stats_Achievements icon frames (symbol2849).
        for frame in [1, 2] {
            let path = format!("derived/images/ui_medal_card_{frame}.png");
            if root.join(&path).exists() {
                images.insert(format!("medal_card_{frame}"), display_texture(assets, path));
            }
        }
        for medal in profile::achievement_catalog() {
            let path = format!("derived/images/ui_medal_icon_{}.png", medal.id);
            if root.join(&path).exists() {
                images.insert(
                    format!("medal_icon_{}", medal.id),
                    display_texture(assets, path),
                );
            }
        }
        // Hud.bloodyscreen (symbol3574): frame 1 blood, frame 2 vignette.
        for frame in [1, 2] {
            let path = format!("derived/images/ui_hud_bloodyscreen_{frame}.png");
            if root.join(&path).exists() {
                images.insert(
                    format!("hud_bloodyscreen_{frame}"),
                    display_texture(assets, path),
                );
            }
        }
        for button in &catalog.hover_buttons {
            for image in [&button.over, &button.down] {
                images.insert(image.clone(), display_texture(assets, image.clone()));
            }
        }
        #[derive(Deserialize)]
        struct SlotCatalog {
            screens: Vec<UiScreen>,
        }
        for screen in read_json::<SlotCatalog>(root.join("derived/scripts/slots.json")).screens {
            on_demand.add(&mut images, assets, &screen.id, &screen.image);
            screens.insert(screen.id.clone(), screen);
        }
        // tools/prepare_ui_panels.py: Heroes box_left/box_right, ItemBox
        // idle pieces and GetItem prompt frames (optional for old asset trees).
        let panels = root.join("derived/scripts/ui_panels.json");
        if panels.exists() {
            for screen in read_json::<SlotCatalog>(panels).screens {
                on_demand.add(&mut images, assets, &screen.id, &screen.image);
                screens.insert(screen.id.clone(), screen);
            }
        }
        let badge_geometry = catalog
            .icons
            .iter()
            .map(|i| {
                let density = i.density.max(1.);
                (
                    i.id.clone(),
                    (
                        [i.width / density, i.height / density],
                        [i.pivot[0] / density, i.pivot[1] / density],
                    ),
                )
            })
            .collect();
        let badges = catalog
            .icons
            .into_iter()
            .map(|i| (i.id, display_texture(assets, i.image)))
            .collect();
        let bars = catalog
            .bars
            .into_iter()
            .map(|b| {
                let image = display_texture(assets, b.image.clone());
                (b.id.clone(), (b, image))
            })
            .collect();
        let map_previews = catalog
            .map_previews
            .into_iter()
            .map(|m| (m.id, display_texture(assets, m.image)))
            .collect();
        let mut icons: HashMap<String, Handle<Image>> =
            read_json::<IconCatalog>(root.join("derived/scripts/guns.json"))
                .guns
                .into_iter()
                .map(|g| (g.id, assets.load(g.texture)))
                .collect();
        if root.join("derived/scripts/weapon_variants.json").exists() {
            let variants: serde_json::Value =
                read_json(root.join("derived/scripts/weapon_variants.json"));
            if let Some(records) = variants.get("variants").and_then(|value| value.as_array()) {
                for record in records {
                    if let Some(path) = record
                        .get("icon")
                        .and_then(|value| value.get("texture"))
                        .or_else(|| record.get("texture"))
                        .and_then(|v| v.as_str())
                    {
                        icons.insert(path.into(), assets.load(path.to_string()));
                    }
                    // Dual weapons also carry a one-gun picture for blueprint frames.
                    if let Some(path) = record
                        .get("single_icon")
                        .and_then(|value| value.get("texture"))
                        .and_then(|v| v.as_str())
                    {
                        icons.insert(path.into(), assets.load(path.to_string()));
                    }
                }
            }
            for (list, prefix, key) in [
                ("backgrounds", "item_bg_", "rarity"),
                ("type_backgrounds", "item_bg_f", "frame"),
                ("stars", "item_stars_", "count"),
            ] {
                if let Some(records) = variants.get(list).and_then(|v| v.as_array()) {
                    for record in records {
                        if let (Some(index), Some(path)) = (
                            record.get(key).and_then(|v| v.as_u64()),
                            record.get("texture").and_then(|v| v.as_str()),
                        ) {
                            let id = format!("{prefix}{index}");
                            if let Some(content) = record
                                .get("content")
                                .and_then(|v| serde_json::from_value::<[f32; 4]>(v.clone()).ok())
                            {
                                item_backgrounds.insert(id.clone(), content);
                            }
                            images
                                .entry(id)
                                .or_insert_with(|| assets.load(path.to_string()));
                        }
                    }
                }
            }
        }
        let chars: serde_json::Value = read_json(root.join("derived/scripts/characters.json"));
        let portraits = chars["characters"]
            .as_array()
            .expect("characters catalog")
            .iter()
            .map(|c| {
                (
                    c["id"].as_str().unwrap().to_string(),
                    assets.load(c["portrait"].as_str().unwrap().to_string()),
                )
            })
            .collect();
        let perks: HashMap<String, Perk> =
            read_json::<Perks>(root.join("derived/scripts/perks.json"))
                .perks
                .into_iter()
                .map(|p| (p.id.clone(), p))
                .collect();
        // Armor boxes (ItemBox.as armorPerk) show perk frame "_"+sprite, keyed "_<id>".
        let perk_icons = perks
            .values()
            .flat_map(|p| {
                let skill = p.icon.as_ref().map(|path| (p.id.clone(), path));
                let armor = p
                    .armor_icon
                    .as_ref()
                    .map(|path| (format!("_{}", p.id), path));
                skill.into_iter().chain(armor)
            })
            .map(|(key, path)| (key, assets.load(path.clone())))
            .collect();
        let font = |name: &str| {
            assets.load(if root.join(format!("derived/fonts/{name}.ttf")).exists() {
                format!("derived/fonts/{name}.ttf")
            } else {
                "derived/fonts/QTypeSquare-Bold.ttf".into()
            })
        };
        Self {
            cinematic_request: None,
            hero_roster_open: false,
            rename: None,
            results_summary: false,
            reset_pending: false,
            options_return: "missions".into(),
            preview_reward: None,
            reward_sell_confirm: false,
            reward_open: false,
            quit_confirm: false,
            dialog: None,
            confirm: None,
            equip_slot: None,
            sounds: Vec::new(),
            picker_compare: None,
            info_alpha: -1.3,
            info_current: None,
            results_showcase: None,
            levelup_flash: Vec::new(),
            results_done: false,
            showcase_x: 600.,
            levelup_clip: None,
            upgrade_clip: None,
            campaign_scroll: 0.,
            campaign_motion: mission_ui::Motion::default(),
            campaign_art: catalog.campaign,
            hover_buttons: catalog.hover_buttons,
            score_fills,
            hud_start: feedback.start,
            hud_start_text,
            hud_start_bar,
            hud_start_variants,
            screens,
            images,
            on_demand,
            item_backgrounds,
            icons,
            portraits,
            badges,
            badge_geometry,
            bars,
            map_previews,
            perks,
            perk_icons,
            font: assets.load("derived/fonts/QTypeSquare-Bold.ttf"),
            font_book: font("QTypeSquare-Book"),
            font_light: font("QTypeSquare-Light"),
            font_black: font("QTypeSquare-BlackMajuscles"),
            font_medium: font("QTypeSquare-Medium"),
            font_title: font("Xoireqe"),
            page: "title".into(),
            deploy: false,
            selected_item: None,
            selected_class: 0,
            item_page: 0,
            blueprint_page: 0,
            mission_page: 0,
            category: Some(0),
            selected_attachment: None,
            hits: Vec::new(),
            dirty: true,
            signature: String::new(),
            recruiting: false,
            dismiss_pending: None,
            menu_actors: menu_actor::MenuActors::load(root, assets),
            animation_tick: 0,
            squad_picker: None,
            title_play: None,
            hire_pose: None,
            picker_level: None,
            deploy_slots: None,
            progress: progression_ui::Presentation::default(),
            inventory_motion: inventory_ui::Motion::default(),
            itembox_art: itembox_ui::Art::load(root),
            itembox_motion: default(),
            itembox_pointer: None,
            slot_started: None,
            slot_elapsed_ticks: 0,
            slot_sell_pending: false,
        }
    }
    /// True while the PLAY outro is still running.
    #[cfg(test)]
    pub(crate) fn title_playing(&self) -> bool {
        self.title_play.is_some()
    }
    /// Deploy slots, seeded from the saved squad when the page opens.
    fn deploy_slots(&mut self, profile: &profile::Profile) -> [Option<u64>; 5] {
        let mut slots = *self.deploy_slots.get_or_insert_with(|| {
            let mut slots = [None; 5];
            for (slot, id) in slots.iter_mut().zip(&profile.squad) {
                *slot = Some(*id);
            }
            slots
        });
        for slot in &mut slots {
            if slot.is_some_and(|id| profile.hero(id).is_none()) {
                *slot = None;
            }
        }
        slots
    }
    fn go(&mut self, page: &str) {
        self.page = page.into();
        self.item_page = 0;
        self.selected_item = None;
        self.selected_attachment = None;
        if self.category.is_none() {
            self.category = Some(0);
        }
        if page == "workshopInv" && self.category.is_some_and(|kind| kind > 10) {
            self.category = Some(0);
        }
        self.dirty = true;
        self.recruiting = false;
        self.dismiss_pending = None;
    }
    fn perk_name(&self, id: &str) -> String {
        self.perks
            .get(id)
            .map(|p| p.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| id.into())
    }
    fn weapon_icon(&self, id: &str, rarity: u8) -> Option<&Handle<Image>> {
        let stem = id
            .to_lowercase()
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>();
        self.icons
            .get(&format!(
                "derived/images/weapon_variants_{stem}_r{rarity}_icon.png"
            ))
            .or_else(|| self.icons.get(id))
    }
    fn image(&self, commands: &mut Commands, image: &Handle<Image>, rect: [f32; 4], z: f32) {
        commands.spawn((
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::new(rect[2], rect[3])),
                ..default()
            },
            xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
            OriginalUiArt,
        ));
    }
    fn typed_text(
        &self,
        commands: &mut Commands,
        text: impl Into<String>,
        rect: [f32; 4],
        font: &Handle<Font>,
        size: f32,
        tint: Color,
        align: i8,
        z: f32,
    ) -> Entity {
        let anchor = if align < 0 {
            bevy::sprite::Anchor::CENTER_LEFT
        } else if align > 0 {
            bevy::sprite::Anchor::CENTER_RIGHT
        } else {
            bevy::sprite::Anchor::CENTER
        };
        let x = if align < 0 {
            rect[0]
        } else if align > 0 {
            rect[0] + rect[2]
        } else {
            rect[0] + rect[2] * 0.5
        };
        commands
            .spawn((
                Text2d::new(text),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(size),
                    ..default()
                },
                TextColor(tint),
                TextLayout::justify(if align < 0 {
                    Justify::Left
                } else if align > 0 {
                    Justify::Right
                } else {
                    Justify::Center
                }),
                anchor,
                xy(x, rect[1] + rect[3] * 0.5, z),
                OriginalUiArt,
            ))
            .id()
    }
    /// Source font ids from `SFH3_datas/fonts/<id>_<name>.ttf`.
    fn source_font(&self, id: Option<u32>) -> &Handle<Font> {
        match id {
            Some(23) => &self.font_black,
            Some(2053) => &self.font_title,
            Some(16) => &self.font_medium,
            Some(20 | 2103) => &self.font_book,
            Some(11 | 2350) => &self.font_light,
            _ => &self.font,
        }
    }
    /// A dynamic TextField drawn with its DefineEditText font, size, colour
    /// and alignment at its exported bounds (`screen`/`name` in ui.json),
    /// shifted by `offset`. Flash insets field text by a 2 px gutter.
    pub(super) fn source_field(
        &self,
        commands: &mut Commands,
        screen: &str,
        name: &str,
        text: impl Into<String>,
        offset: [f32; 2],
        z: f32,
    ) -> Option<Entity> {
        let node = self
            .screens
            .get(screen)?
            .nodes
            .iter()
            .find(|n| n.name == name)?;
        let size = node.font_size.unwrap_or(12.);
        let tint = source_color(&node.color).unwrap_or(Color::WHITE);
        let align = match node.align.as_deref() {
            Some("center") => 0,
            Some("right") => 1,
            _ => -1,
        };
        let text = text.into();
        // Lines run down from the field's top gutter.
        let lines = text.lines().count().max(1) as f32;
        let line = if lines > 1. {
            size * 1.2
        } else {
            (size * 1.2).min(node.height - 2.).max(size)
        };
        let rect = [
            node.x + offset[0] + 2.,
            node.y + offset[1] + 2.,
            node.width - 4.,
            line * lines,
        ];
        let font = self.source_font(node.font);
        if screen.starts_with("score_row_") && screen != "score_row_top" && !text.is_empty() {
            // Approximate ScoreBar's black outer glow on dynamic Flash text.
            for (dx, dy) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let outline = [rect[0] + dx, rect[1] + dy, rect[2], rect[3]];
                self.typed_text(
                    commands,
                    &text,
                    outline,
                    font,
                    size,
                    Color::BLACK,
                    align,
                    z - 0.1,
                );
            }
        }
        Some(self.typed_text(commands, text, rect, font, size, tint, align, z))
    }
    fn rect(&self, name: &str, fallback: [f32; 4]) -> [f32; 4] {
        self.screens
            .get(&self.page)
            .and_then(|s| s.nodes.iter().find(|n| n.name == name))
            .filter(|n| {
                n.width > 5.
                    && n.width < 790.
                    && n.height > 5.
                    && n.x >= 0.
                    && n.x < 800.
                    && n.y >= 0.
                    && n.y < 600.
            })
            .map(|n| [n.x, n.y, n.width, n.height])
            .unwrap_or(fallback)
    }
    fn text(
        &self,
        commands: &mut Commands,
        text: impl Into<String>,
        x: f32,
        y: f32,
        size: f32,
        tint: Color,
    ) {
        commands.spawn((
            Text2d::new(text),
            TextFont {
                font: self.font.clone().into(),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(tint),
            TextLayout::justify(Justify::Center),
            xy(x, y, 112.),
            OriginalUiArt,
        ));
    }
    fn plate(&self, commands: &mut Commands, rect: [f32; 4], tint: Color) {
        self.plate_at(commands, rect, tint, 108.);
    }
    fn plate_at(&self, commands: &mut Commands, rect: [f32; 4], tint: Color, z: f32) {
        commands.spawn((
            Sprite::from_color(tint, Vec2::new(rect[2], rect[3])),
            xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
            OriginalUiArt,
        ));
    }
    fn button(
        &mut self,
        commands: &mut Commands,
        rect: [f32; 4],
        title: impl Into<String>,
        action: Action,
        selected: bool,
    ) {
        let title = title.into();
        let size = (rect[2] / title.lines().map(|l| l.chars().count()).max().unwrap_or(1) as f32
            * 1.5)
            .clamp(ui_theme::size::SMALL, 13.);
        let kind = if selected {
            flow_ui::Kind::Selected
        } else {
            flow_ui::Kind::Normal
        };
        flow_ui::button(self, commands, rect, &title, action, kind, size, 108.);
    }
    fn field(
        &self,
        commands: &mut Commands,
        name: &str,
        fallback: [f32; 4],
        value: impl Into<String>,
        size: f32,
        tint: Color,
    ) {
        let r = self.rect(name, fallback);
        self.text(
            commands,
            value,
            r[0] + r[2] * 0.5,
            r[1] + r[3] * 0.5,
            size,
            tint,
        );
    }
    fn source_hit(&mut self, name: &str, fallback: [f32; 4], action: Action) {
        let rect = self.rect(name, fallback);
        self.hits.push(Hit { rect, action });
    }
    fn portrait(&self, commands: &mut Commands, id: &str, rect: [f32; 4]) {
        if let Some(image) = self.portraits.get(id) {
            commands.spawn((
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(rect[2], rect[3])),
                    ..default()
                },
                xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, 109.),
                OriginalUiArt,
            ));
        }
    }
    fn hero_portrait(&self, commands: &mut Commands, hero: &profile::HeroRecord, rect: [f32; 4]) {
        let key = format!(
            "{}_{}",
            hero.class_id,
            hero.body + (hero.color as u16).saturating_sub(1)
        );
        self.portrait(
            commands,
            if self.portraits.contains_key(&key) {
                &key
            } else {
                &hero.class_id
            },
            rect,
        );
    }
    fn hero_actor(
        &self,
        commands: &mut Commands,
        content: &Content,
        images: &Assets<Image>,
        profile: &profile::Profile,
        hero: &profile::HeroRecord,
        rect: [f32; 4],
    ) {
        let unit = preview_unit(profile, hero);
        let actor = content.actor(&unit);
        if !images.contains(&actor.body) {
            self.hero_portrait(commands, hero, rect);
            return;
        }
        let character = &actor.definition;
        let frame = body_frame(character, "idle", 0, false);
        let pose = &character.frames[frame];
        let weapon = content.weapon(&unit);
        let scale = rect[3] / 100.;
        let foot = [rect[0] + rect[2] * 0.43, rect[1] + rect[3]];
        let sprite = Sprite::from_atlas_image(
            actor.body.clone(),
            TextureAtlas {
                layout: actor.atlas.clone(),
                index: frame,
            },
        );
        let mut transform = xy(
            foot[0] + (character.cell_width as f32 * 0.5 - character.pivot[0]) * scale,
            foot[1] + (character.cell_height as f32 * 0.5 - character.pivot[1]) * scale,
            109.,
        );
        transform.scale = Vec3::splat(scale);
        commands.spawn((sprite, transform, OriginalUiArt));
        for (kind, part, anchor, z) in [
            (
                PartKind::BackArm,
                &weapon.definition.back_arm,
                pose.shoulder,
                108.5,
            ),
            (PartKind::Head, &character.head, pose.head, 109.5),
            (
                PartKind::FrontArm,
                &weapon.definition.front_arm,
                pose.shoulder,
                110.,
            ),
        ] {
            let mut sprite = match kind {
                PartKind::BackArm => weapon.back.clone(),
                PartKind::FrontArm => weapon.front.clone(),
                PartKind::Head => Sprite::from_image(if hero.name == "Wesley" && hero.color == 3 {
                    actor.head.clone()
                } else {
                    content
                        .heads
                        .get(&(hero.head as u32 + hero.color.saturating_sub(1) as u32))
                        .unwrap_or(&actor.head)
                        .clone()
                }),
            };
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = weapon
                    .definition
                    .animations
                    .get("idle")
                    .and_then(|clip| clip.frames.first())
                    .copied()
                    .unwrap_or(0);
            }
            let mut transform = xy(
                foot[0] + (anchor[0] + part.width as f32 * 0.5 - part.pivot[0]) * scale,
                foot[1] + (anchor[1] + part.height as f32 * 0.5 - part.pivot[1]) * scale,
                z,
            );
            transform.scale = Vec3::splat(scale);
            commands.spawn((sprite, transform, OriginalUiArt));
        }
    }
    fn hud_bar(&self, commands: &mut Commands, images: &Assets<Image>, id: &str, ratio: f32) {
        if let Some((fill, image)) = self.score_fills.get(id) {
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
                xy(x + width * 0.5, y + height * 0.5, 90.),
                OriginalHudArt,
            ));
            return;
        }
        let Some((bar, image)) = self.bars.get(id) else {
            return;
        };
        let Some(texture) = images.get(image) else {
            return;
        };
        let score_field = if id.starts_with("scorebar1_") {
            Some("scorebar.scoretxt1")
        } else if id.starts_with("scorebar2_") {
            Some("scorebar.scoretxt2")
        } else {
            None
        }
        .and_then(|name| {
            self.screens
                .get("hud")?
                .nodes
                .iter()
                .find(|n| n.name == name)
        });
        let (start, span) = hud_progress_span(bar, score_field);
        let ratio = ratio.clamp(0., 1.);
        if ratio > 0. {
            let width = texture.width() as f32;
            let height = texture.height() as f32;
            let right = bar.fill_direction == "right_to_left";
            let x = start + if right { span * (1. - ratio) } else { 0. };
            let min = if right { width * (1. - ratio) } else { 0. };
            commands.spawn((
                Sprite {
                    image: image.clone(),
                    rect: Some(Rect::new(min, 0., min + width * ratio, height)),
                    custom_size: Some(Vec2::new(span * ratio, bar.height)),
                    ..default()
                },
                xy(x + span * ratio * 0.5, bar.y + bar.height * 0.5, 90.),
                OriginalHudArt,
            ));
        }
        if let Some((cap, image)) = self.bars.get(&format!("{id}_cap")) {
            commands.spawn((
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(cap.width, cap.height)),
                    ..default()
                },
                xy(
                    cap.x + (start - bar.x) + span * ratio + cap.width * 0.5,
                    cap.y + cap.height * 0.5,
                    91.,
                ),
                OriginalHudArt,
            ));
        }
    }
    fn source_button(
        &mut self,
        commands: &mut Commands,
        name: &str,
        fallback: [f32; 4],
        title: &str,
        action: Action,
    ) {
        let rect = self.rect(name, fallback);
        self.button(commands, rect, title, action, false);
    }
}

/// Keyboard focus for the hero name field. Returns true while it owns input.
pub fn rename_input(
    ui: &mut OriginalUi,
    menu: &mut Frontend,
    store: &mut profile::ProfileStore,
    game: &Match,
    mouse: &ButtonInput<MouseButton>,
    typed: &mut MessageReader<KeyboardInput>,
) -> bool {
    let name_rect = ui
        .hits
        .iter()
        .find(|hit| matches!(hit.action, Action::RenameHero))
        .map(|hit| hit.rect)
        .unwrap_or(hero_ui::NAME_RECT);
    let Some(buffer) = ui.rename.as_mut() else {
        typed.clear();
        return false;
    };
    let mut commit = mouse.just_pressed(MouseButton::Left)
        && !(game.pointer_inside && contains(name_rect, game.pointer));
    for event in typed.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        match &event.logical_key {
            Key::Enter => commit = true,
            Key::Escape => {
                ui.rename = None;
                return true;
            }
            Key::Backspace => {
                buffer.pop();
            }
            _ => {
                for c in event.text.iter().flat_map(|t| t.chars()) {
                    if (c.is_ascii_alphanumeric() || c == ' ')
                        && buffer.chars().count() < profile::HERO_NAME_MAX
                    {
                        buffer.push(c);
                    }
                }
            }
        }
    }
    ui.dirty = true;
    if commit {
        let name = ui.rename.take().unwrap_or_default();
        if let Err(e) = store.rename_hero(store.profile.selected_hero, &name) {
            menu.notice = e.to_string();
        }
    }
    true
}
/// `#rrggbb` from a ui.json text node.
fn source_color(value: &str) -> Option<Color> {
    let hex = value.strip_prefix('#')?;
    let rgb = u32::from_str_radix(hex, 16)
        .ok()
        .filter(|_| hex.len() == 6)?;
    Some(menu_actor::rgb(rgb))
}
fn contains(rect: [f32; 4], point: Vec2) -> bool {
    point.x >= rect[0]
        && point.x <= rect[0] + rect[2]
        && point.y >= rect[1]
        && point.y <= rect[1] + rect[3]
}

pub fn input(
    ui: &mut OriginalUi,
    menu: &mut Frontend,
    store: &mut profile::ProfileStore,
    game: &mut Match,
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    commands: &mut Commands,
) {
    if ui.page != "deploy" {
        ui.deploy_slots = None;
        ui.squad_picker = None;
    }
    // The splash outro owns input until it hands over to the menu.
    if ui.title_play.is_some() {
        return;
    }
    // A confirmation owns keyboard focus, including shortcuts that would
    // otherwise mutate the mission selection before changing menu pages.
    if ui.page == "store"
        && (store.profile.slot_spin.is_some() || store.profile.slot_prize.is_some())
        && keys.get_just_pressed().next().is_some()
    {
        return;
    }
    if ui.dismiss_pending.is_some() && keys.get_just_pressed().next().is_some() {
        if keys.just_pressed(KeyCode::Escape) {
            ui.dismiss_pending = None;
            ui.dirty = true;
        }
        return;
    }
    ui.reward_open = game.screen == Screen::Menu && ui.reward_notice(&store.profile).is_some();
    mission_ui::drag_input(ui, game, mouse);
    let mut action = None;
    if game.screen == Screen::Menu
        && ui.page == "custom"
        && menu.custom.use_squad_code
        && (keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight))
        && keys.just_pressed(KeyCode::KeyV)
    {
        action = Some(Action::PasteSquadCode);
    }
    if mouse.just_pressed(MouseButton::Left)
        && game.pointer_inside
        && !(game.screen == Screen::Results && !ui.results_summary)
    {
        action = hovered_hit(&ui.hits, game.pointer, game.pointer_inside)
            .map(|index| ui.hits[index].action.clone());
    }
    // Hud frame251 EndGame: the end screen advances by itself.
    if game.screen == Screen::Results
        && !ui.results_summary
        && game.end_ticks >= END_SCREEN_TICKS
        && action.is_none()
    {
        action = Some(if game.world.player_won() {
            Action::ResultsSummary
        } else {
            Action::ReturnToMenu
        });
    }
    if game.paused || (game.screen == Screen::Results && ui.results_summary && ui.results_done) {
        if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Escape) {
            action = Some(if game.paused {
                Action::Resume
            } else {
                if ui.results_summary || !game.world.player_won() {
                    Action::ReturnToMenu
                } else {
                    Action::ResultsSummary
                }
            });
        }
    } else if game.screen == Screen::Menu && keys.just_pressed(KeyCode::Escape) {
        action = Some(if ui.page == "title" {
            Action::Exit
        } else {
            Action::Page("title")
        });
    }
    if game.screen == Screen::Menu && keys.just_pressed(KeyCode::KeyH) {
        action = Some(Action::Page("heroes"));
    }
    if game.screen == Screen::Menu && keys.just_pressed(KeyCode::KeyI) {
        action = Some(Action::Page("inventory"));
    }
    if game.screen == Screen::Menu && keys.just_pressed(KeyCode::KeyS) {
        action = Some(Action::Page("store"));
    }
    if game.screen == Screen::Menu && keys.just_pressed(KeyCode::KeyW) {
        action = Some(Action::Page("workshop"));
    }
    if game.screen == Screen::Menu && keys.just_pressed(KeyCode::KeyC) {
        menu.campaign = false;
        action = Some(Action::Page("custom"));
    }
    if keys.just_pressed(KeyCode::KeyM) {
        action = None;
    }
    if game.screen == Screen::Menu && matches!(ui.page.as_str(), "missions" | "custom" | "deploy") {
        if keys.just_pressed(KeyCode::ArrowLeft) {
            action = Some(Action::CycleMap(-1));
        }
        if keys.just_pressed(KeyCode::ArrowRight) {
            action = Some(Action::CycleMap(1));
        }
        if keys.just_pressed(KeyCode::ArrowUp) {
            action = Some(Action::CycleMode(-1));
        }
        if keys.just_pressed(KeyCode::ArrowDown) {
            action = Some(Action::CycleMode(1));
        }
        if keys.just_pressed(KeyCode::KeyF) {
            action = Some(Action::Difficulty);
        }
        if keys.just_pressed(KeyCode::Enter) {
            action = Some(Action::Deploy);
        }
    } else if game.screen == Screen::Menu && keys.just_pressed(KeyCode::Enter) && ui.page == "title"
    {
        action = Some(Action::TitlePlay);
    }
    if ui.recruiting {
        if keys.just_pressed(KeyCode::Escape) {
            action = Some(Action::RecruitPanel);
        } else if keys.just_pressed(KeyCode::Enter) {
            action = Some(Action::Recruit);
        } else if keys.get_just_pressed().next().is_some() {
            action = None;
        }
    } else if ui.reset_pending {
        if keys.just_pressed(KeyCode::Escape) {
            action = Some(Action::ResetCancel);
        } else if keys.get_just_pressed().next().is_some() {
            action = None;
        }
    } else if let Some((_, pending)) = ui.confirm.clone() {
        if keys.just_pressed(KeyCode::Enter) {
            action = Some(Action::Confirmed(Box::new(pending)));
        } else if keys.just_pressed(KeyCode::Escape) {
            action = Some(Action::ConfirmNo);
        } else if keys.get_just_pressed().next().is_some() {
            action = None;
        }
    } else if ui.reward_open {
        if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Enter) {
            action = Some(if ui.reward_sell_confirm {
                Action::RewardSellConfirm(keys.just_pressed(KeyCode::Enter))
            } else {
                Action::DismissUnlock
            });
        } else if keys.get_just_pressed().next().is_some() {
            action = None;
        }
    } else if ui.page == "options" && keys.just_pressed(KeyCode::Escape) {
        action = Some(Action::Back);
    }
    let Some(action) = action else {
        return;
    };
    ui.dirty = true;
    let hero = store.profile.selected_hero;
    let page_before = ui.page.clone();
    // Hud.as:418-500: the pause buttons (Resume/Quit/Confirm/Cancel, options,
    // song arrows) never call SH.playSound.
    let hud_pause = game.paused;
    let cue_action = action.clone();
    // Menu.as:2387-2462: buying, selling and building first open GetItem
    // with "Buy/Sell/Build X for $Y?" and only act on Yes.
    let action = match box_prompt(&ui.page, &action) {
        Some((prompt, item, attachment)) => {
            ui.selected_item = item;
            ui.selected_attachment = attachment;
            prompt
        }
        None => action,
    };
    let action = match action {
        Action::Confirmed(inner) => {
            ui.confirm = None;
            *inner
        }
        Action::ConfirmNo => {
            ui.confirm = None;
            if matches!(ui.page.as_str(), "store" | "inventory") {
                ui.selected_item = None;
                ui.selected_attachment = None;
            }
            // GetItem bt_no / bt_cancel: SH.playSound(S_Click).
            ui.sounds.push("S_Click");
            return;
        }
        other => {
            if let Some(question) = confirm_question(ui, &store.profile, &other) {
                ui.confirm = Some((question, other));
                // Menu.as:2393/2417/2460: the item or blueprint click that
                // opens the GetItem prompt plays S_Click.
                ui.sounds.push("S_Click");
                return;
            }
            other
        }
    };
    let result: std::io::Result<()> = match action {
        Action::SpinSlots => store.start_slot_spin().map(|_| {
            ui.slot_started = None;
        }),
        Action::ClaimSlotPrize(sell) => store.claim_slot_prize(sell).map(|notice| {
            menu.notice = notice;
            ui.slot_sell_pending = false;
        }),
        Action::SlotSellPrompt => {
            ui.slot_sell_pending = true;
            Ok(())
        }
        Action::SlotSellCancel => {
            ui.slot_sell_pending = false;
            Ok(())
        }
        Action::SquadCodeMode(enabled) => {
            menu.custom.use_squad_code = enabled;
            menu.notice.clear();
            Ok(())
        }
        Action::PasteSquadCode => clipboard::read().and_then(|code| {
            squad_code::decode(&code)?;
            menu.custom.squad_code = code.trim().into();
            menu.notice = "Opponent squad imported".into();
            Ok(())
        }),
        Action::CopySquadCode => squad_code::encode(&store.profile)
            .and_then(|code| clipboard::write(&code))
            .map(|()| {
                menu.notice = "Squad code copied".into();
            }),
        Action::HeroRoster => {
            ui.hero_roster_open = !ui.hero_roster_open;
            Ok(())
        }
        Action::ResultsSummary => {
            ui.results_summary = true;
            if menu.campaign
                && menu.mission == profile::MISSION_COUNT - 1
                && game.world.player_won()
            {
                ui.cinematic_request = Some(cinematics::CinematicCompletion::Ending);
            }
            Ok(())
        }
        Action::RenameHero => {
            ui.rename = store
                .profile
                .hero(store.profile.selected_hero)
                .map(|h| h.name.clone());
            Ok(())
        }
        // Unwrapped before dispatch; nested confirmations are not produced.
        Action::Confirmed(_) | Action::ConfirmNo => Ok(()),
        Action::OpenPicker(slot) => {
            let held = store.profile.hero(hero).and_then(|h| match slot {
                0 => h.primary_item,
                1 => h.secondary_item,
                _ => None,
            });
            let class = store
                .profile
                .hero(hero)
                .map(|h| h.class_id.clone())
                .unwrap_or_default();
            ui.go("heroesInv");
            ui.category = Some(match slot {
                2 => 11,
                3 => 12,
                _ => held
                    .and_then(|id| store.profile.item(id))
                    .and_then(|w| profile::weapon_definition(&w.weapon_id))
                    .map(|d| d.weapon_type)
                    .or_else(|| {
                        profile::class_weapon_types(&class, slot == 1)
                            .first()
                            .copied()
                    })
                    .unwrap_or(0),
            });
            ui.equip_slot = Some(slot);
            ui.selected_item = None;
            ui.selected_attachment = None;
            ui.item_page = 0;
            Ok(())
        }
        Action::PickerUnequip => {
            let slot = ui.equip_slot.unwrap_or(0);
            let result = match slot {
                0 | 1 => store.unequip_item(hero, slot == 1),
                _ => store.unequip_attachment(hero, slot == 3),
            };
            if result.is_ok() {
                ui.go("heroes");
            }
            result
        }
        Action::ClaimKnight => store.claim_knight(),
        Action::QuitPrompt(open) => {
            ui.quit_confirm = open;
            Ok(())
        }
        Action::Song(step) => {
            game.song_step += step;
            Ok(())
        }
        Action::DismissUnlock => {
            ui.reward_sell_confirm = false;
            // GetItem bt_okay on a hire -> Menu.hiredHero(): the new hero jumps.
            if let Some(profile::RewardNotice::Hired { hero_id, .. }) =
                store.profile.pending_rewards.first()
            {
                ui.hire_pose = Some((*hero_id, ui.animation_tick));
                ui.dirty = true;
            }
            if ui.preview_reward.take().is_some() {
                Ok(())
            } else {
                store.dismiss_reward(false)
            }
        }
        Action::RewardSell => {
            ui.reward_sell_confirm = true;
            Ok(())
        }
        Action::RewardSellConfirm(sell) => {
            ui.reward_sell_confirm = false;
            if sell {
                store.dismiss_reward(true)
            } else {
                Ok(())
            }
        }
        Action::ResetPrompt => {
            ui.reset_pending = true;
            Ok(())
        }
        Action::ResetCancel => {
            ui.reset_pending = false;
            Ok(())
        }
        Action::ResetConfirm => store.reset_progress().map(|()| {
            ui.reset_pending = false;
            ui.preview_reward = None;
            menu.mission = 0;
            menu.campaign = true;
            // Menu.as:2530-2537: SD.newGame then main.startClass(Logo_Splash).
            ui.go("title");
        }),
        Action::Back => {
            let page = ui.options_return.clone();
            ui.go(&page);
            Ok(())
        }

        Action::CampaignScroll(amount) => {
            ui.campaign_scroll += amount;
            Ok(())
        }
        Action::CustomAdjust(control, direction) => {
            match control {
                "mode" => menu.cycle_mode(direction),
                "map" => menu.cycle_map(direction),
                "score" => menu.cycle_custom_score(direction),
                "enemy" => menu.cycle_custom_enemies(direction),
                "mod" => menu.cycle_custom_modifier(direction, &store.profile),
                "diff" => {
                    if menu.campaign || menu.daily.is_some() {
                        menu.difficulty =
                            (menu.difficulty as i32 + direction).rem_euclid(3) as usize;
                    } else {
                        menu.cycle_custom_difficulty(direction);
                    }
                }
                _ => {}
            }
            Ok(())
        }
        Action::Resume => {
            ui.quit_confirm = false;
            game.paused = false;
            game.input = Input::default();
            game.queued_fire = false;
            // The click that pressed Resume is still held on the first live
            // frame; swallow it instead of firing.
            game.suppress_fire = true;
            Ok(())
        }
        Action::ReturnToMenu => {
            if game.screen == Screen::Game && !game.match_id.is_empty() {
                if let Err(e) = store.record_quit_counters(&game.match_id, &game.achievements) {
                    menu.notice = format!("Save failed: {e}");
                }
            }
            ui.quit_confirm = false;
            game.screen = Screen::Menu;
            game.paused = false;
            game.input = Input::default();
            game.queued_fire = false;
            menu.campaign = true;
            menu.daily = None;
            ui.results_summary = false;
            ui.go("missions");
            Ok(())
        }
        Action::TitlePlay => {
            ui.title_play.get_or_insert(0.);
            Ok(())
        }
        Action::Volume(key, step) => {
            let mut settings = store.profile.settings.clone();
            let level = if key == "music" {
                &mut settings.music_volume
            } else {
                &mut settings.sound_volume
            };
            *level = (*level as i8 + step).clamp(0, 10) as u8;
            store.set_settings(settings)
        }
        Action::Page(page) => {
            if page == "options" {
                ui.options_return = ui.page.clone();
            }
            ui.squad_picker = None;
            if page == "missions" {
                menu.campaign = true;
                menu.daily = None;
            }
            if page == "custom" {
                menu.campaign = false;
                menu.daily = None;
            }
            ui.go(page);
            Ok(())
        }
        Action::Daily => profile::daily_descriptor(&local_date()).map(|daily| {
            menu.daily = Some(daily);
            menu.campaign = false;
            menu.score_override = None;
            ui.go("missions");
        }),
        Action::InventoryCategory(category) => {
            ui.go("inventory");
            ui.category = Some(category);
            Ok(())
        }
        Action::Category(category) => {
            ui.category = category;
            ui.item_page = 0;
            ui.selected_attachment = None;
            ui.selected_item = None;
            Ok(())
        }
        Action::Attachment(id) if ui.page == "heroesInv" => {
            store.equip_attachment(hero, id).map(|()| ui.go("heroes"))
        }
        Action::Attachment(id) => {
            ui.selected_attachment = Some(id);
            ui.selected_item = None;
            Ok(())
        }
        Action::BuyAttachment => ui
            .selected_attachment
            .ok_or_else(|| std::io::Error::other("Select an attachment first"))
            .and_then(|id| {
                let armor = store
                    .profile
                    .attachment_shop
                    .iter()
                    .find(|item| item.id == id)
                    .is_some_and(|item| item.is_armor());
                store.buy_attachment(id).map(|new_id| {
                    // GetItem.MouseDown -> Menu.Init(true), keeping Store.
                    let _ = (new_id, armor);
                    ui.selected_item = None;
                    ui.selected_attachment = None;
                })
            }),
        Action::EquipAttachment => ui
            .selected_attachment
            .ok_or_else(|| std::io::Error::other("Select an attachment first"))
            .and_then(|id| store.equip_attachment(hero, id)),
        Action::SellAttachment => ui
            .selected_attachment
            .ok_or_else(|| std::io::Error::other("Select an attachment first"))
            .and_then(|id| {
                store.sell_attachment(id).map(|_| {
                    ui.selected_attachment = None;
                })
            }),
        Action::Unequip(secondary) => store.unequip_item(hero, secondary),
        Action::Costume => {
            let record = store.profile.hero(hero).unwrap();
            let available = record
                .available_costumes()
                .into_iter()
                .filter(|frame| {
                    *frame == profile::class_costumes(&record.class_id)[0]
                        || ui
                            .portraits
                            .contains_key(&format!("{}_{}", record.class_id, frame))
                })
                .collect::<Vec<_>>();
            let current = available
                .iter()
                .position(|f| *f == record.body)
                .unwrap_or(0);
            let mut appearance = record.appearance();
            appearance.body = available[(current + 1) % available.len()];
            appearance.head = appearance.body;
            store.set_appearance(hero, appearance)
        }
        Action::Dismiss => {
            ui.dismiss_pending = Some(hero);
            Ok(())
        }
        Action::DismissConfirm => ui
            .dismiss_pending
            .take()
            .map(|id| store.dismiss_hero(id))
            .unwrap_or(Ok(())),
        Action::CancelDismiss => {
            ui.dismiss_pending = None;
            Ok(())
        }
        Action::RecruitPanel => {
            ui.recruiting = !ui.recruiting;
            Ok(())
        }
        Action::Color(color) => {
            let mut appearance = store.profile.hero(hero).unwrap().appearance();
            appearance.color = color;
            store.set_appearance(hero, appearance)
        }
        // Menu.as:2218-2223: bt_remove sets SD.squad[i] = -1, the captain too.
        Action::SquadRemove(id) => {
            let mut slots = ui.deploy_slots(&store.profile);
            for slot in &mut slots {
                if *slot == Some(id) {
                    *slot = None;
                }
            }
            store_deploy_slots(ui, store, slots)
        }
        Action::SquadCaptain(id) => {
            let mut slots = ui.deploy_slots(&store.profile);
            if let Some(index) = slots.iter().position(|slot| *slot == Some(id)) {
                slots.swap(0, index);
            }
            store_deploy_slots(ui, store, slots)
        }
        Action::UnequipAttachment(armor) => store.unequip_attachment(hero, armor),
        Action::Preference(key) => {
            let mut settings = store.profile.settings.clone();
            match key {
                "quality" => settings.graph_quality = (settings.graph_quality + 1) % 3,
                "particles" => settings.graph_particles = (settings.graph_particles + 1) % 3,
                // Hud/Menu "glow" buttons only toggle SD.graphLights.
                "lights" => settings.graph_lights = !settings.graph_lights,
                "gore" => settings.blood = (settings.blood + 1) % 3,
                "music" => settings.music = !settings.music,
                "sound" => settings.sound = !settings.sound,
                "voices" => settings.voices = !settings.voices,
                "right" => settings.right_click = (settings.right_click + 1) % 3,
                "shake" => settings.screen_shake = !settings.screen_shake,
                "blood" => settings.screen_blood = !settings.screen_blood,
                _ => {}
            };
            store.set_settings(settings)
        }
        Action::Hero(id) => {
            if let Some(slot) = ui.squad_picker.take() {
                // Menu.as:2240-2249: the tile fills the slot and closes the
                // picker, so bt_start eases back in.
                let mut slots = ui.deploy_slots(&store.profile);
                for other in &mut slots {
                    if *other == Some(id) {
                        *other = None;
                    }
                }
                slots[slot.min(4)] = Some(id);
                store_deploy_slots(ui, store, slots).map(|()| ui.go("deploy"))
            } else {
                ui.hero_roster_open = false;
                store.select_hero(id)
            }
        }
        // Menu.as:2224-2235: bt_change toggles the picker for that slot.
        Action::SquadPick(slot) => {
            ui.squad_picker = (ui.squad_picker != Some(slot)).then_some(slot);
            Ok(())
        }
        Action::Item(id) if ui.page == "heroesInv" => {
            // Menu.as heroesInv: clicking a box equips it (S_Error if cantEquip).
            let slot = ui.equip_slot.unwrap_or(0);
            let level = store.profile.hero(hero).map_or(0, |h| h.level);
            match store.profile.item(id) {
                Some(item) if item.required_level() > level => Err(std::io::Error::other(format!(
                    "Can't Equip: requires Lv {}",
                    item.required_level()
                ))),
                _ => store
                    .equip_item(hero, id, slot == 1)
                    .map(|()| ui.go("heroes")),
            }
        }
        Action::Item(id) => {
            ui.selected_item = Some(id);
            ui.selected_attachment = None;
            if ui.page == "workshopInv" {
                ui.page = "workshop".into();
            }
            Ok(())
        }
        Action::Mission(index) => {
            ui.campaign_scroll = 0.;
            menu.daily = None;
            menu.mission = index;
            menu.campaign = true;
            ui.go("missions");
            Ok(())
        }
        Action::ItemPage(direction) => {
            let count = if ui.page == "store" {
                store.profile.shop.len() + store.profile.attachment_shop.len()
            } else if matches!(ui.category, Some(11 | 12)) {
                let items = if ui.page == "store" {
                    &store.profile.attachment_shop
                } else {
                    &store.profile.attachments
                };
                items
                    .iter()
                    .filter(|item| item.is_armor() == (ui.category == Some(12)))
                    .count()
            } else {
                let items = if ui.page == "store" {
                    &store.profile.shop
                } else {
                    &store.profile.inventory
                };
                items
                    .iter()
                    .filter(|item| {
                        ui.category.is_none_or(|kind| {
                            profile::weapon_definition(&item.weapon_id)
                                .is_some_and(|w| w.weapon_type == kind)
                        })
                    })
                    .count()
            };
            let pages = count.div_ceil(inventory_ui::page_size(&ui.page)).max(1);
            ui.item_page = (ui.item_page as i32 + direction).rem_euclid(pages as i32) as usize;
            Ok(())
        }
        Action::BlueprintPage(direction) => {
            ui.blueprint_page = (ui.blueprint_page as i32 + direction)
                .rem_euclid(profile::weapon_catalog().len().div_ceil(5).max(1) as i32)
                as usize;
            Ok(())
        }
        Action::MissionPage(direction) => {
            ui.mission_page = (ui.mission_page as i32 + direction)
                .rem_euclid(menu.missions.len().div_ceil(20) as i32)
                as usize;
            Ok(())
        }
        Action::Blueprint(id) => store.build_blueprint(&id).map(|_| ()),
        Action::SelectClass(index) => {
            ui.selected_class = index;
            Ok(())
        }
        Action::ToggleSquad => {
            let mut squad = store.profile.squad.clone();
            if squad.contains(&hero) {
                squad.retain(|id| *id != hero);
            } else {
                squad.push(hero);
            }
            store.set_squad(squad)
        }
        Action::Buy => ui
            .selected_item
            .ok_or_else(|| std::io::Error::other("Select an item first"))
            .and_then(|id| {
                store.buy_shop_item(id).map(|newid| {
                    let _ = newid;
                    ui.selected_item = None;
                    ui.selected_attachment = None;
                })
            }),
        Action::Equip(secondary) => ui
            .selected_item
            .ok_or_else(|| std::io::Error::other("Select an inventory item first"))
            .and_then(|id| store.equip_item(hero, id, secondary)),
        Action::Sell => ui
            .selected_item
            .ok_or_else(|| std::io::Error::other("Select an inventory item first"))
            .and_then(|id| {
                store.sell_item(id).map(|_| {
                    ui.selected_item = None;
                })
            }),
        Action::Upgrade => ui
            .selected_item
            .ok_or_else(|| std::io::Error::other("Select a weapon first"))
            .and_then(|id| {
                store.upgrade_item(id).map(|success| {
                    // Menu.as:2444-2450: upgradedisplay "success" / "fail".
                    ui.upgrade_clip = Some((success, 0.));
                    menu.notice = if success {
                        "UPGRADE SUCCESSFUL".into()
                    } else {
                        "UPGRADE FAILED / ITEM RETAINED".into()
                    };
                })
            }),
        Action::Build => ui
            .selected_item
            .and_then(|id| store.profile.item(id))
            .map(|item| item.weapon_id.clone())
            .ok_or_else(|| std::io::Error::other("Select a blueprint weapon first"))
            .and_then(|id| store.build_blueprint(&id).map(|_| ())),
        Action::Recruit => store.hire_random_hero().map(|_| {
            ui.recruiting = false;
        }),
        Action::Perk(tier, choice) => store.select_perk(hero, tier, choice + 1),
        Action::CycleMap(direction) => {
            menu.cycle_map(direction);
            Ok(())
        }
        Action::CycleMode(direction) => {
            menu.cycle_mode(direction);
            Ok(())
        }
        Action::Difficulty => {
            if !menu.campaign && menu.daily.is_none() {
                menu.cycle_custom_difficulty(1);
            } else {
                menu.difficulty = (menu.difficulty + 1) % 3;
            }
            Ok(())
        }
        Action::CustomEnemies => {
            menu.cycle_custom_enemies(1);
            Ok(())
        }
        Action::CustomScore => {
            menu.cycle_custom_score(1);
            Ok(())
        }
        Action::CustomModifier => {
            menu.cycle_custom_modifier(1, &store.profile);
            Ok(())
        }
        Action::SquadSize => {
            menu.team_size = menu.team_size % 5 + 1;
            Ok(())
        }
        Action::Deploy => {
            if !menu.campaign
                && menu.daily.is_none()
                && menu.custom.use_squad_code
                && squad_code::decode(&menu.custom.squad_code).is_err()
            {
                menu.notice = "Invalid squad code. Paste a complete SFH3[...] code first.".into();
                return;
            }
            if menu.campaign && !store.profile.mission_unlocked(menu.mission) {
                Err(std::io::Error::other(
                    "MISSION LOCKED / Complete the previous mission first",
                ))
            } else if ui.page == "deploy" && ui.deploy_slots(&store.profile)[0].is_none() {
                // Menu.as:1638: bt_start is hidden while SD.squad[0] == -1.
                Err(std::io::Error::other("A CAPTAIN IS REQUIRED"))
            } else {
                let limit = menu
                    .daily
                    .as_ref()
                    .map(|daily| daily.team1)
                    .or_else(|| menu.selected_mission().map(|mission| mission.team1))
                    .unwrap_or_else(|| {
                        if GameMode::from_id(menu.mode_id()).is_some_and(GameMode::is_team) {
                            5
                        } else {
                            1
                        }
                    })
                    .clamp(1, 5);
                let saved = if store.profile.squad.len() > limit {
                    store.set_squad(store.profile.squad.iter().take(limit).copied().collect())
                } else {
                    Ok(())
                };
                saved.map(|()| {
                    if ui.page != "deploy" {
                        ui.go("deploy");
                    } else {
                        ui.deploy = true;
                    }
                })
            }
        }
        Action::Mute => {
            game.muted = !game.muted;
            store.set_muted(game.muted)
        }
        Action::Exit => {
            ui.dialog = Some(dialog::Open::new(dialog::Dialog::Quit));
            Ok(())
        }
    };
    let cue = (!hud_pause)
        .then(|| menu_cue(&cue_action, &page_before, result.is_ok()))
        .flatten();
    ui.sounds.extend(cue);
    if let Err(error) = result {
        menu.notice = error.to_string();
    }
}

/// Keep the Deploy slots and save their compact order once a captain is set
/// (an empty captain slot only lives on the page, as the save needs one).
fn store_deploy_slots(
    ui: &mut OriginalUi,
    store: &mut profile::ProfileStore,
    slots: [Option<u64>; 5],
) -> std::io::Result<()> {
    ui.deploy_slots = Some(slots);
    let squad: Vec<u64> = slots.iter().flatten().copied().collect();
    if slots[0].is_some() && squad != store.profile.squad {
        store.set_squad(squad)
    } else {
        Ok(())
    }
}

/// SH.playSound calls in Menu.as / GetItem.as for each menu action.
fn menu_cue(action: &Action, page: &str, ok: bool) -> Option<&'static str> {
    if !ok {
        return Some("S_Error");
    }
    Some(match action {
        // GetItem buy/sell Yes: S_Buy; Take/equip: S_Equip.
        Action::Confirmed(inner) => match inner.as_ref() {
            Action::Buy | Action::BuyAttachment | Action::Sell | Action::SellAttachment => "S_Buy",
            Action::Blueprint(_) => "S_Win2",
            _ => "S_Click",
        },
        Action::RewardSellConfirm(true) => "S_Buy",
        Action::DismissUnlock
        | Action::Equip(_)
        | Action::EquipAttachment
        | Action::PickerUnequip
        | Action::Unequip(_)
        | Action::UnequipAttachment(_) => "S_Equip",
        Action::Item(_) | Action::Attachment(_) if page == "heroesInv" => "S_Equip",
        Action::Upgrade => "S_Skill",
        Action::Recruit => "S_Win3",
        // GetItem fire: S_Error then S_Die1; Menu reset save: S_Die1.
        Action::DismissConfirm | Action::ResetConfirm => "S_Die1",
        Action::SquadRemove(_) => "S_Die6",
        // Menu.as:1881,2257: Play on Missions (S_Ammo), Start on Deploy (S_Shot).
        Action::Deploy if page == "deploy" => "S_Shot",
        Action::Deploy => "S_Ammo",
        Action::TitlePlay => "S_Shot",
        Action::CampaignScroll(_) | Action::Song(_) | Action::Mute | Action::Exit => return None,
        // Menu.as:1761-1766 mainButtons, 2114/2246 heroCont tiles and the
        // hire "+", 2207 deploy bt_back: S_Empty.
        Action::Page(_) | Action::Hero(_) | Action::RecruitPanel => "S_Empty",
        _ => "S_Click",
    })
}

/// Hud end frames 101-251, split around barCont/txt_win in source depth order.
pub fn end_fade(
    mut commands: Commands,
    game: Res<Match>,
    ui: Res<OriginalUi>,
    mut layers: Local<Option<[Entity; 2]>>,
    mut sprites: Query<(&mut Sprite, &mut Visibility)>,
) {
    let [backdrop, blackout] = *layers.get_or_insert_with(|| {
        let mut layer = |z: f32| {
            commands
                .spawn((
                    Sprite::from_color(Color::BLACK.with_alpha(0.), Vec2::new(800., 600.)),
                    xy(400., 300., z),
                    Visibility::Hidden,
                ))
                .id()
        };
        [layer(100.), layer(150.)]
    });
    let ending = game.screen == Screen::Results && !ui.results_summary && !game.paused;
    let frame = 101 + game.end_ticks.min(150);
    for (entity, layer) in [(backdrop, "under"), (blackout, "over")] {
        if let Ok((mut sprite, mut visibility)) = sprites.get_mut(entity) {
            let image = ui.images.get(&format!("match_end_{frame}_{layer}"));
            if let Some(image) = image {
                sprite.image = image.clone();
                sprite.color = Color::WHITE;
            }
            *visibility = if ending && image.is_some() {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
}

/// Logo_Splash after bt_play: frame 14 flashes shape 230 (#ffffcc 30%),
/// frames 15-69 fade morph 231 to black, frame 70 calls done() -> menu.
fn title_play_overlay(seconds: f32) -> Option<(Color, f32)> {
    let frame = 14. + seconds * 30.;
    if frame < 15. {
        Some((Color::srgb(1., 1., 0.8), 0.298))
    } else if frame < 70. {
        Some((Color::BLACK, ((frame - 15.) / 54.).min(1.)))
    } else {
        None
    }
}
/// Runs the PLAY outro and opens Missions when it ends.
pub fn title_play_fade(
    mut commands: Commands,
    time: Res<Time>,
    mut ui: ResMut<OriginalUi>,
    mut menu: ResMut<Frontend>,
    mut layer: Local<Option<Entity>>,
    mut sprites: Query<(&mut Sprite, &mut Visibility)>,
) {
    let entity = *layer.get_or_insert_with(|| {
        commands
            .spawn((
                Sprite::from_color(Color::NONE, Vec2::new(800., 600.)),
                xy(400., 300., 160.),
                Visibility::Hidden,
            ))
            .id()
    });
    let Some(seconds) = ui.title_play.as_mut() else {
        if let Ok((_, mut visibility)) = sprites.get_mut(entity) {
            *visibility = Visibility::Hidden;
        }
        return;
    };
    *seconds += time.delta_secs();
    match title_play_overlay(*seconds) {
        Some((tint, alpha)) => {
            if let Ok((mut sprite, mut visibility)) = sprites.get_mut(entity) {
                // Flash/fade alpha in sRGB terms, as Flash blends.
                sprite.color = tint.with_alpha(1. - (1. - alpha).powf(2.2));
                *visibility = Visibility::Visible;
            }
        }
        None => finish_title_play(&mut ui, &mut menu),
    }
}
pub(crate) fn finish_title_play(ui: &mut OriginalUi, menu: &mut Frontend) {
    ui.title_play = None;
    menu.campaign = true;
    menu.daily = None;
    ui.go("missions");
}

/// Seconds a menu notice banner stays up; save failures stay until replaced.
const NOTICE_SECONDS: f64 = 3.5;

/// Hides transient menu notices ("Can't Equip...", "Squad code copied").
pub fn expire_menu_notice(
    time: Res<Time>,
    mut menu: ResMut<Frontend>,
    mut shown: Local<(String, f64)>,
) {
    let now = time.elapsed_secs_f64();
    if menu.notice != shown.0 {
        *shown = (menu.notice.clone(), now);
        return;
    }
    let lasting = ["Save", "SAVE", "Unable to save", "Slot save"]
        .iter()
        .any(|prefix| menu.notice.starts_with(prefix));
    if !menu.notice.is_empty() && !lasting && now - shown.1 >= NOTICE_SECONDS {
        menu.notice.clear();
        shown.0.clear();
    }
}

/// Plays queued menu cues and the GetItem popup jingles (S_Win1/S_Win2).
pub fn play_ui_sounds(
    mut commands: Commands,
    mut ui: ResMut<OriginalUi>,
    save: Res<SaveGame>,
    game: Res<Match>,
    assets: Res<AssetServer>,
    mut shown: Local<Option<profile::RewardNotice>>,
) {
    let front = (game.screen == Screen::Menu)
        .then(|| ui.reward_notice(&save.0.profile).cloned())
        .flatten();
    if front != *shown {
        if let Some(notice) = &front {
            use profile::RewardNotice as N;
            // GetItem.InitHiredHero plays S_Win3, already cued by Action::Recruit.
            if !matches!(notice, N::Hired { .. }) {
                ui.sounds.push(match notice {
                    N::Gold { .. } | N::Features => "S_Win1",
                    _ => "S_Win2",
                });
            }
        }
        *shown = front;
    }
    let cues = std::mem::take(&mut ui.sounds);
    if game.muted || !save.0.profile.settings.sound {
        return;
    }
    for cue in cues {
        music::spawn_source_sound(&mut commands, &assets, cue);
    }
}

#[derive(Component)]
pub struct SlotSpinningAudio;
pub fn advance_slots(
    mut ui: ResMut<OriginalUi>,
    mut save: ResMut<SaveGame>,
    mut menu: ResMut<Frontend>,
    time: Res<Time>,
    mut failed: Local<Option<u64>>,
    mut audio_tick: Local<Option<(u64, u32)>>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    game: Res<Match>,
    spinning_audio: Query<Entity, With<SlotSpinningAudio>>,
) {
    let Some(spin) = save.0.profile.slot_spin.clone() else {
        ui.slot_started = None;
        *failed = None;
        *audio_tick = None;
        for entity in &spinning_audio {
            commands.entity(entity).despawn();
        }
        return;
    };
    if *failed == Some(spin.id) {
        return;
    }
    let now = time.elapsed_secs_f64();
    let (id, start) = *ui.slot_started.get_or_insert((spin.id, now));
    if id != spin.id {
        ui.slot_started = Some((spin.id, now));
        ui.slot_elapsed_ticks = 0;
    } else {
        ui.slot_elapsed_ticks = ((now - start).max(0.) * 30.) as u32;
    }
    let previous = audio_tick
        .filter(|(id, _)| *id == spin.id)
        .map(|(_, tick)| tick);
    let sound_enabled = !game.muted && save.0.profile.settings.sound;
    if sound_enabled {
        for cue in spin.sound_cues_between(previous, ui.slot_elapsed_ticks) {
            if cue == "S_SlotSpin" && ui.slot_elapsed_ticks >= 40 {
                continue;
            }
            if let Some(entity) = music::spawn_source_sound(&mut commands, &assets, cue) {
                if cue == "S_SlotSpin" {
                    commands.entity(entity).insert(SlotSpinningAudio);
                }
            }
        }
    }
    *audio_tick = Some((spin.id, ui.slot_elapsed_ticks));
    if ui.slot_elapsed_ticks >= 40 || !sound_enabled {
        for entity in &spinning_audio {
            commands.entity(entity).despawn();
        }
    }
    if ui.page == "store" {
        ui.dirty = true;
    }
    if ui.slot_elapsed_ticks >= spin.end_tick() {
        match save.0.finish_slot_spin(spin.id, ui.slot_elapsed_ticks) {
            Ok(_) => {
                ui.dirty = true;
            }
            Err(error) => {
                *failed = Some(spin.id);
                menu.notice = format!("Slot save failed: {error}");
            }
        }
    }
}

pub fn render(
    mut commands: Commands,
    mut ui: ResMut<OriginalUi>,
    game: Res<Match>,
    menu: Res<Frontend>,
    save: Res<SaveGame>,
    content: Res<Content>,
    images: Res<Assets<Image>>,
    time: Res<Time>,
    entities: Query<Entity, With<OriginalUiArt>>,
    mut labels: Query<&mut Visibility, With<Label>>,
    mut old_panels: Query<&mut Visibility, (With<MenuDecoration>, Without<Label>)>,
    mut actors: Query<
        (
            &menu_actor::MenuActorAnimation,
            &mut Sprite,
            &mut Transform,
            &mut Visibility,
        ),
        (
            Without<Label>,
            Without<MenuDecoration>,
            Without<NativeButtonVisual>,
        ),
    >,
    mut native_buttons: Query<
        (
            &mut NativeButtonVisual,
            &mut Transform,
            Option<&mut Sprite>,
            Option<&mut TextColor>,
        ),
        Without<menu_actor::MenuActorAnimation>,
    >,
    mut hover: Local<HoverPresentation>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Option<Res<ui_motion::UiMotion>>,
) {
    ui.animation_tick = (time.elapsed_secs_f64() * 30.) as u32;
    menu_actor::animate(ui.animation_tick, &mut actors);
    mission_ui::animate(&mut commands, &mut ui, &menu, &game, &time);
    let hero_pointer = motion
        .as_ref()
        .map_or(game.pointer, |m| m.hero_pointer(game.pointer));
    let hovered = hovered_hit(&ui.hits, game.pointer, game.pointer_inside);
    let visible = game.screen == Screen::Menu || game.paused || game.screen == Screen::Results;
    let hover_rect = visible.then(|| hovered.map(|i| ui.hits[i].rect)).flatten();
    let pressed = mouse.pressed(MouseButton::Left);
    // Frame-rate independent version of ItemBox.EnterFrame's .5 easing at 30Hz.
    let ease = 1. - 0.5_f32.powf(time.delta_secs() * 30.);
    for (mut visual, mut transform, sprite, text) in &mut native_buttons {
        let active = visible && hovered == Some(visual.hit);
        visual.progress += (if active { 1. } else { 0. } - visual.progress) * ease;
        let (_, amount) = button_feedback(visual.progress, pressed && active);
        // Themed hover: the fill lightens (darkens slightly while pressed);
        // geometry stays put so borders and labels remain aligned.
        *transform = visual.base;
        let base = visual.tint.to_srgba();
        let lift = if pressed && active { -0.06 } else { 0.14 } * amount;
        let shade = |v: f32| (v + (if lift >= 0. { 1. - v } else { v }) * lift).clamp(0., 1.);
        if let Some(mut sprite) = sprite {
            sprite.color = Color::srgba(
                shade(base.red),
                shade(base.green),
                shade(base.blue),
                base.alpha,
            );
        }
        if let Some(mut text) = text {
            text.0 = visual.tint;
        }
    }
    let screen = if game.screen == Screen::Menu
        && (ui.reward_notice(&save.0.profile).is_some() || ui.confirm.is_some())
    {
        "new_class_modal".to_string()
    } else if ui.recruiting && game.screen == Screen::Menu {
        "recruit_modal".to_string()
    } else if ui.dismiss_pending.is_some() && game.screen == Screen::Menu {
        "dismiss_modal".to_string()
    } else if game.paused {
        "pause".to_string()
    } else if game.screen == Screen::Results {
        if ui.results_summary {
            "postgame"
        } else {
            "end"
        }
        .to_string()
    } else if save.0.profile.completed_missions() < 3
        && ui.images.contains_key(&format!("early_{}", ui.page))
    {
        format!("early_{}", ui.page)
    } else if ui.page == "custom" && menu.custom.use_squad_code {
        "custom_code".to_string()
    } else {
        ui.page.clone()
    };
    // Restyled screens hide their baked SimpleButton over-art under native
    // panels; those use the themed hover instead.
    let source_rect = hover_rect.filter(|rect| !flow_ui::restyled(&screen, *rect));
    let source_feedback = source_hover_feedback(
        &mut commands,
        &mut hover.source,
        &ui,
        &screen,
        source_rect,
        game.pointer,
        pressed,
    );
    let target_alpha = if mouse.pressed(MouseButton::Left) {
        0.95
    } else {
        0.55
    };
    hover.alpha += (target_alpha - hover.alpha) * (time.delta_secs() * 18.).min(1.);
    let alpha = hover.alpha;
    // Teal outline eases in/out (ui_motion) instead of popping.
    // Item boxes and campaign map nodes draw their own hover state, so the
    // square fallback outline would only frame them twice.
    let own_hover = visible
        && hovered.is_some_and(|i| {
            matches!(
                ui.hits[i].action,
                Action::Item(_)
                    | Action::Attachment(_)
                    | Action::OpenPicker(_)
                    | Action::Perk(_, _)
                    | Action::Category(_)
                    | Action::Mission(_)
                    | Action::SquadPick(_)
                    | Action::SquadRemove(_)
                    | Action::SquadCaptain(_)
                    | Action::CancelDismiss
            )
        });
    deploy_plate_hover(
        &mut commands,
        &mut hover.plate,
        visible.then(|| hovered.map(|i| &ui.hits[i])).flatten(),
        pressed,
    );
    let (hover_rect, alpha) = hover.outline.step(
        if source_feedback || own_hover {
            None
        } else {
            hover_rect
        },
        alpha,
        time.delta_secs(),
        ui_motion::enabled(&save.0.profile),
    );
    hover_feedback(&mut commands, &mut hover.entities, hover_rect, alpha);
    if game.screen == Screen::Game && !game.paused {
        let signature = format!(
            "scoreboard:{}:{}:{:?}:{:?}",
            menu.scoreboard,
            game.world.controlled_unit,
            game.world.scores,
            game.world
                .units
                .iter()
                .map(|u| (&u.hero.name, u.team, u.score, u.kills, u.deaths, u.dead))
                .collect::<Vec<_>>()
        );
        if ui.signature == signature {
            return;
        }
        ui.signature = signature;
        for entity in &entities {
            commands.entity(entity).despawn();
        }
        if menu.scoreboard {
            results_ui::draw_scoreboard(&mut ui, &mut commands, &game, false);
        }
        ui.dirty = true;
        return;
    }
    for mut v in &mut labels {
        *v = Visibility::Hidden;
    }
    for mut v in &mut old_panels {
        *v = Visibility::Hidden;
    }
    if game.paused || game.screen == Screen::Results {
        let standings: Vec<_> = game
            .world
            .units
            .iter()
            .map(|unit| {
                (
                    &unit.hero.name,
                    unit.team,
                    unit.kills,
                    unit.deaths,
                    unit.score,
                )
            })
            .collect();
        let signature = format!(
            "overlay:{}:{}:{:?}:{:?}:{:?}:{}:{}",
            game.paused,
            ui.results_summary,
            standings,
            save.0.profile,
            game.world.scores,
            menu.notice,
            images.len()
        );
        if !ui.dirty && ui.signature == signature {
            return;
        }
        ui.signature = signature;
        for entity in &entities {
            commands.entity(entity).despawn();
        }
        ui.hits.clear();
        ui.inventory_motion.clear_hits();
        render_overlay(&mut commands, &mut ui, &game, &save.0.profile, &menu.notice);
        ui.dirty = false;
        return;
    }
    let signature = format!(
        "{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}",
        ui.page,
        save.0.profile.credits,
        save.0.profile.selected_hero,
        save.0.profile.heroes.len(),
        save.0.profile.inventory.len(),
        save.0.profile.squad.len(),
        menu.map,
        menu.mode,
        menu.mission,
        menu.difficulty,
        menu.notice
    );
    let signature = format!(
        "{signature}:{:?}:{}:{}:{}:{}:{}",
        (
            hovered_info(&ui, game.pointer, game.pointer_inside),
            (ui.page == "heroes" && game.pointer_inside).then(|| (
                hero_ui::hover_box(hero_pointer),
                hero_ui::hover_key(hero_pointer)
            )),
        ),
        (ui.info_alpha * 10.) as i32,
        inventory_ui::hover_signature(&ui, &save.0.profile, game.pointer, game.pointer_inside),
        content.characters.len(),
        content.class_arms.len(),
        images.len()
    );
    // ItemBox timelines run at the source 30 Hz, including closing frames.
    let signature = if ui.page == "heroes" || inventory_ui::has_item_motion(&ui.page) {
        format!("{signature}:{}", (ui.inventory_motion.now() * 30.) as u64)
    } else {
        signature
    };
    if !ui.dirty && ui.signature == signature {
        return;
    }
    ui.signature = signature;
    ui.dirty = false;
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    ui.hits.clear();
    ui.inventory_motion.clear_hits();
    let page = ui.page.clone();
    ui.itembox_pointer = (game.pointer_inside
        && !ui.recruiting
        && ui.confirm.is_none()
        && !ui.reward_open
        && ui.dismiss_pending.is_none())
    .then_some(if page == "heroes" {
        hero_pointer
    } else {
        game.pointer
    });
    let early_key = format!("early_{page}");
    let plate_page = if page == "custom" && menu.custom.use_squad_code {
        "custom_code"
    } else {
        &page
    };
    let image = ui
        .images
        .get(
            if save.0.profile.completed_missions() < 3 && ui.images.contains_key(&early_key) {
                early_key.as_str()
            } else {
                plate_page
            },
        )
        .or_else(|| ui.images.get("heroes"))
        .cloned()
        .expect("Original Menu screen missing");
    commands.spawn((
        Sprite {
            image,
            custom_size: Some(Vec2::new(800., 600.)),
            ..default()
        },
        xy(400., 300., 100.),
        OriginalUiArt,
    ));
    // The early plate hides every later tab; at stage 3 bt_workshop shows.
    if save.0.profile.completed_missions() == 2 && ui.images.contains_key(&early_key) {
        if let Some(full) = ui.images.get(plate_page).cloned() {
            let r = [626.25, 30., 182.9, 21.9];
            commands.spawn((
                Sprite {
                    image: full,
                    rect: Some(Rect::new(
                        r[0] * 2.,
                        r[1] * 2.,
                        (r[0] + r[2]).min(800.) * 2.,
                        (r[1] + r[3]) * 2.,
                    )),
                    custom_size: Some(Vec2::new((r[0] + r[2]).min(800.) - r[0], r[3])),
                    ..default()
                },
                xy(
                    (r[0] + (r[0] + r[2]).min(800.)) * 0.5,
                    r[1] + r[3] * 0.5,
                    100.5,
                ),
                OriginalUiArt,
            ));
        }
    }
    if page == "title" {
        title_ui::draw(&mut ui, &mut commands);
        dialog::draw(&mut ui, &mut commands);
        return;
    }
    for (name, destination) in [
        ("bt_heroes", "heroes"),
        ("bt_inventory", "inventory"),
        ("bt_missions", "missions"),
        ("bt_store", "store"),
        ("bt_workshop", "workshop"),
    ] {
        // Menu.as:475-485: stages 2 show Missions/Heroes, stage 3 adds Workshop.
        let done = save.0.profile.completed_missions();
        if done >= 3
            || matches!(destination, "missions" | "heroes")
            || (done == 2 && destination == "workshop")
        {
            ui.source_hit(name, [0., 0., 0., 0.], Action::Page(destination));
        }
    }
    ui.source_hit("bt_options", [22., 573., 30., 24.], Action::Page("options"));
    // Menu.as:466-473: bt_medals, bt_tips and bt_credits are hidden while stages <= 3.
    if save.0.profile.completed_missions() >= 3 {
        ui.source_hit("bt_medals", [53., 573., 29., 24.], Action::Page("medals"));
        ui.source_hit("bt_tips", [87., 573., 29., 24.], Action::Page("tips"));
        ui.source_hit(
            "bt_credits",
            [122., 573., 29., 24.],
            Action::Page("credits"),
        );
    }
    // DAY / FUNDS are drawn by the shared status bar in `flow_ui::chrome`.
    if !menu.notice.is_empty() {
        let rect = [160., 546., 480., 22.];
        ui_theme::rect_sprite(&mut commands, rect, flow_ui::SOLID, 113.);
        ui_theme::outline(&mut commands, rect, ui_theme::palette::BORDER, 1., 113.01);
        ui_theme::rect_sprite(
            &mut commands,
            [rect[0], rect[1], 3., rect[3]],
            ui_theme::palette::ACCENT,
            113.02,
        );
        ui_theme::label(
            &mut commands,
            &ui.font_medium,
            menu.notice.chars().take(75).collect::<String>(),
            rect,
            ui_theme::size::BODY,
            ui_theme::palette::TEXT,
            ui_theme::Align::Center,
            113.03,
        );
    }
    match page.as_str() {
        "heroes" | "deploy" => hero_ui::draw(
            &mut ui,
            &mut commands,
            &save.0.profile,
            &menu,
            &content,
            &images,
        ),
        "inventory" | "store" | "workshop" | "workshopInv" | "heroesInv" => inventory_ui::draw(
            &mut ui,
            &mut commands,
            &save.0.profile,
            &menu,
            game.pointer,
            game.pointer_inside,
        ),
        "missions" | "custom" => draw_missions(&mut ui, &mut commands, &save.0.profile, &menu),
        "medals" => draw_medals(&mut ui, &mut commands, &save.0.profile),
        "options" => flow_ui::options(&mut ui, &mut commands, &save.0.profile),
        _ => {}
    }
    let early_banner = page == "missions"
        && save.0.profile.completed_missions() < 3
        && ui.images.contains_key(&early_key);
    flow_ui::chrome(&mut ui, &mut commands, &save.0.profile, &page, early_banner);
    if game.screen == Screen::Menu {
        info_tooltip(
            &mut ui,
            &mut commands,
            &save.0.profile,
            if page == "heroes" {
                hero_pointer
            } else {
                game.pointer
            },
            game.pointer_inside,
        );
    }
    flow_ui::overlays(&mut ui, &mut commands, &save.0.profile, &menu);
    dialog::draw(&mut ui, &mut commands);
}

fn attachment_name(item: &profile::AttachmentItem) -> String {
    item.definition()
        .map(|d| d.name.clone())
        .unwrap_or_else(|| item.perk_id.clone())
}
/// Stats_Info.Init row: (id, hover frame, x/y anchor fractions, title, desc).
type StatsInfo = (&'static str, u8, f32, f32, &'static str, &'static str);
const STATS_INFO: &[StatsInfo] = &[
    (
        "health",
        1,
        0.7,
        0.5,
        "Health",
        "When your health reaches 0, you die.",
    ),
    (
        "critical",
        1,
        0.7,
        0.5,
        "Critical",
        "Chance to do a critical hit for extra damage.",
    ),
    (
        "aim",
        1,
        0.7,
        0.5,
        "AI Aim",
        "How well the AI can aim at enemies.",
    ),
    (
        "mobility",
        1,
        0.7,
        0.5,
        "AI Mobility",
        "How often the AI moves around the map.",
    ),
    (
        "aggro",
        1,
        0.7,
        0.5,
        "AI Aggresion",
        "How often the AI fires their weapon.",
    ),
    ("$class", 1, 0.7, 0.5, "", ""),
    ("$status", 3, 0.5, 1., "", ""),
    (
        "weap0",
        1,
        0.7,
        0.5,
        "Pistols",
        "Can NOT be used by Juggernauts or Mercenaries",
    ),
    (
        "weap1",
        1,
        0.7,
        0.5,
        "SMGs",
        "Can NOT be used by Snipers or Ninjas",
    ),
    (
        "weap2",
        1,
        0.7,
        0.5,
        "Blades",
        "Can NOT be used by Medics or Gunslingers",
    ),
    (
        "weap3",
        1,
        0.7,
        0.5,
        "Rifles",
        "Can be used by Engineers and Medics",
    ),
    (
        "weap4",
        1,
        0.7,
        0.5,
        "Duals",
        "Can be used by Gunslingers and Ninjas",
    ),
    (
        "weap5",
        1,
        0.7,
        0.5,
        "Snipers",
        "Can be used by Snipers and Gunslingers",
    ),
    (
        "weap6",
        1,
        0.7,
        0.5,
        "Shotguns",
        "Can be used by Ninjas and Juggernauts",
    ),
    (
        "weap7",
        1,
        0.7,
        0.5,
        "Machine Guns",
        "Can be used by Medics and Mercenaries",
    ),
    (
        "weap8",
        1,
        0.7,
        0.5,
        "Explosives",
        "Can be used by Mercenaries and Engineers",
    ),
    (
        "weap9",
        1,
        0.7,
        0.5,
        "Elementals",
        "Can be used by Juggernauts and Elites",
    ),
    (
        "weap10",
        1,
        0.7,
        0.5,
        "Experimentals",
        "Can be used by Elites and Snipers",
    ),
    (
        "weap11",
        1,
        0.7,
        0.5,
        "Attachments",
        "Add extra modifications to your weapon.",
    ),
    (
        "weap12",
        1,
        0.7,
        0.5,
        "Equipment",
        "Add extra perks to your Hero.",
    ),
    ("missions", 3, 0.6, 1., "", "Select a mission to play."),
    (
        "heroes",
        3,
        0.5,
        1.,
        "",
        "Manage your heroes' skills and equipment.",
    ),
    (
        "inventory",
        3,
        0.5,
        1.,
        "",
        "Manage all the inventory you own.",
    ),
    (
        "store",
        3,
        0.5,
        1.,
        "",
        "Purchase equipment or use the slot machine.",
    ),
    (
        "workshop",
        3,
        0.5,
        1.,
        "",
        "Build blueprints or upgrade equipment.",
    ),
];

/// `Menu.EnterFrame` InfoBox hit (Menu.as:1486-1526). The `weapN` category
/// rows are skipped: the port's `inventory_ui::sidebar` already draws a themed
/// tooltip with the storage count for the same row, so the source InfoBox
/// would show a second, overlapping tooltip on the pages that use that sidebar
/// (inventory, heroesInv, workshopInv; the source store screen has no `weapN`).
fn info_hover(
    ui: &OriginalUi,
    pointer: Vec2,
    inside: bool,
) -> Option<(&'static StatsInfo, [f32; 4])> {
    if !inside {
        return None;
    }
    let screen = ui.screens.get(&ui.page)?;
    screen.nodes.iter().find_map(|node| {
        let entry = STATS_INFO.iter().find(|e| e.0 == node.name)?;
        (pointer.x >= node.x
            && pointer.x <= node.x + node.width
            && pointer.y >= node.y
            && pointer.y <= node.y + node.height)
            .then_some((entry, [node.x, node.y, node.width, node.height]))
    })
}

fn hovered_info(ui: &OriginalUi, pointer: Vec2, inside: bool) -> Option<&'static str> {
    info_hover(ui, pointer, inside).map(|(entry, _)| entry.0)
}

/// Menu.EnterFrame InfoBox hover: Stats_Info text at the box anchor, fading
/// in by .1 and out by .3 per frame; `$class`/`$status` read the hero.
fn info_tooltip(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    profile: &profile::Profile,
    pointer: Vec2,
    inside: bool,
) {
    let found = info_hover(ui, pointer, inside);
    let Some((&(id, frame, fx, fy, title, desc), rect)) = found else {
        ui.info_alpha = (ui.info_alpha - 0.3).max(-1.3);
        if ui.info_alpha > 0. {
            draw_info_box(ui, commands);
        }
        return;
    };
    ui.info_alpha = (ui.info_alpha + 0.1).min(1.);
    let hero = profile.hero(profile.selected_hero);
    let (title, desc) = match id {
        "$class" => {
            let class = hero.map(|h| h.class_id.clone()).unwrap_or_default();
            let text = ui
                .screens
                .get("new_class_modal")
                .and_then(|s| s.class_text.get(&class))
                .and_then(|v| v.get("description"))
                .and_then(|v| v.as_str())
                .map(|d| d.split_once("! ").map_or(d, |(_, rest)| rest).to_string())
                .unwrap_or_default();
            (
                ClassId::from_id(&class)
                    .map(|c| c.name())
                    .unwrap_or("")
                    .to_string(),
                text,
            )
        }
        "$status" => {
            let status = hero.map_or(400, |h| h.status);
            let text = match status {
                301.. => "This hero is ready for battle!",
                201..=300 => "This hero is tired and may become injured in battle.",
                _ => "This hero is injured and cannot fight until fully recovered.",
            };
            (String::new(), text.to_string())
        }
        _ => (title.to_string(), desc.to_string()),
    };
    let anchor = Vec2::new(rect[0] + rect[2] * fx, rect[1] + rect[3] * fy);
    ui.info_current = Some((frame, anchor, title, desc));
    if ui.info_alpha > 0. {
        draw_info_box(ui, commands);
    }
}

fn draw_info_box(ui: &OriginalUi, c: &mut Commands) {
    let Some((frame, anchor, title, desc)) = ui.info_current.as_ref() else {
        return;
    };
    let id = format!("source_info_{frame}");
    let (Some(screen), Some(image)) = (ui.screens.get(&id), ui.images.get(&id)) else {
        return;
    };
    let alpha = ui.info_alpha.clamp(0., 1.);
    let body = ui
        .itembox_art
        .as_ref()
        .map(|art| art.wrap_info(desc, 180.))
        .unwrap_or_else(|| ui_theme::wrap(desc, 24));
    let lines = body.lines().count().max(1);
    let z = 160.;
    c.spawn((
        Sprite {
            image: image.clone(),
            custom_size: Some(Vec2::new(screen.width, screen.height)),
            color: Color::WHITE.with_alpha(alpha),
            ..default()
        },
        xy(
            anchor.x - screen.pivot[0] + screen.width / 2.,
            anchor.y - screen.pivot[1] + screen.height / 2.,
            z,
        ),
        OriginalUiArt,
    ));
    if let Some(node) = screen.nodes.iter().find(|n| n.name == "box") {
        if let Some(image) = ui.images.get("source_info_box") {
            let height = lines as f32 * 17. + 6.;
            c.spawn((
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(node.width, height)),
                    color: Color::WHITE.with_alpha(alpha),
                    ..default()
                },
                xy(
                    anchor.x + node.x + node.width / 2.,
                    anchor.y + node.y + height / 2.,
                    z + 0.01,
                ),
                OriginalUiArt,
            ));
        }
    }
    for (name, value) in [("txt_title", title.as_str()), ("txt_desc", body.as_str())] {
        if value.is_empty() {
            continue;
        }
        if let Some(node) = screen.nodes.iter().find(|n| n.name == name) {
            let height = node.font_size.unwrap_or(12.) * 1.2 * value.lines().count().max(1) as f32;
            ui.typed_text(
                c,
                value,
                [
                    anchor.x + node.x + 2.,
                    anchor.y + node.y + 2.,
                    node.width - 4.,
                    height,
                ],
                ui.source_font(node.font),
                node.font_size.unwrap_or(12.),
                Color::WHITE.with_alpha(alpha),
                if node.align.as_deref() == Some("center") {
                    0
                } else {
                    -1
                },
                z + 0.02,
            );
        }
    }
}

/// Menu.as:2387-2425: a click on a store box opens GetItem "buy" and on an
/// inventory box GetItem "sell". Returns the prompt action and the selection
/// it applies to (gun, attachment).
fn box_prompt(page: &str, action: &Action) -> Option<(Action, Option<u64>, Option<u64>)> {
    match (page, action) {
        ("store", Action::Item(id)) => Some((Action::Buy, Some(*id), None)),
        ("store", Action::Attachment(id)) => Some((Action::BuyAttachment, None, Some(*id))),
        ("inventory", Action::Item(id)) => Some((Action::Sell, Some(*id), None)),
        ("inventory", Action::Attachment(id)) => Some((Action::SellAttachment, None, Some(*id))),
        _ => None,
    }
}

/// GetItem.setBuy/setSell/InitBuild titles; None for actions without a prompt.
fn confirm_question(
    ui: &OriginalUi,
    profile: &profile::Profile,
    action: &Action,
) -> Option<String> {
    let gun = |id: Option<u64>, shop: bool| {
        let list = if shop {
            &profile.shop
        } else {
            &profile.inventory
        };
        id.and_then(|id| list.iter().find(|w| w.id == id))
    };
    let attachment = |id: Option<u64>, shop: bool| {
        let list = if shop {
            &profile.attachment_shop
        } else {
            &profile.attachments
        };
        id.and_then(|id| list.iter().find(|a| a.id == id))
    };
    // GetItem.setBuy/setSell name the gun type ("Buy Pistol for $140?").
    let gun_type = |w: &profile::WeaponItem| {
        profile::weapon_definition(&w.weapon_id)
            .and_then(|d| profile::GUN_TYPE_NAMES.get(d.weapon_type as usize))
            .copied()
            .unwrap_or("Weapon")
    };
    let mod_type = |a: &profile::AttachmentItem| {
        if a.is_armor() {
            "Equipment"
        } else {
            "Attachment"
        }
    };
    match action {
        Action::Buy => {
            gun(ui.selected_item, true).map(|w| format!("Buy {} for ${}?", gun_type(w), w.price()))
        }
        Action::Sell => gun(ui.selected_item, false)
            .map(|w| format!("Sell {} for ${}?", gun_type(w), w.sell_price())),
        Action::BuyAttachment => attachment(ui.selected_attachment, true)
            .map(|a| format!("Buy {} for ${}?", mod_type(a), a.price())),
        Action::SellAttachment => attachment(ui.selected_attachment, false)
            .map(|a| format!("Sell {} for ${}?", mod_type(a), a.sell_price())),
        Action::Blueprint(id) => profile.blueprint_price(id).map(|price| {
            let kind = profile::weapon_definition(id)
                .and_then(|w| profile::GUN_TYPE_NAMES.get(w.weapon_type as usize))
                .copied()
                .unwrap_or("Weapon");
            format!("Build {kind} for ${price}?")
        }),
        _ => None,
    }
}

/// Menu.as:1435-1473: ach0..ach20 cards (frame 1 earned, 2 locked), icon
/// frame by achievement id, Secret Medal text and the progress bar.
fn draw_medals(ui: &mut OriginalUi, commands: &mut Commands, profile: &profile::Profile) {
    for (i, medal) in profile::achievement_catalog().iter().enumerate() {
        let Some(node) = ui
            .screens
            .get("medals")
            .and_then(|s| s.nodes.iter().find(|n| n.name == format!("ach{i}")))
        else {
            continue;
        };
        let Some((tx, ty)) = node
            .matrix
            .get(4)
            .zip(node.matrix.get(5))
            .map(|(x, y)| (*x, *y))
        else {
            continue;
        };
        let earned = profile.achievements.contains(&medal.id);
        // Exported card canvases cover local x -28..234 and y -50..60.
        let canvas = [tx - 28., ty - 50., 262., 110.];
        if let Some(image) = ui.images.get(if earned {
            "medal_card_1"
        } else {
            "medal_card_2"
        }) {
            ui.image(commands, &image.clone(), canvas, 104.);
        }
        if let Some(image) = ui.images.get(&format!("medal_icon_{}", medal.id)).cloned() {
            commands.spawn((
                Sprite {
                    image,
                    color: Color::WHITE.with_alpha(if earned { 1. } else { 0.45 }),
                    custom_size: Some(Vec2::new(canvas[2], canvas[3])),
                    ..default()
                },
                xy(
                    canvas[0] + canvas[2] * 0.5,
                    canvas[1] + canvas[3] * 0.5,
                    105.,
                ),
                OriginalUiArt,
            ));
        }
        let field = |name: &str| format!("ach{i}.{name}");
        // Text sits above the bar plates (z 108), like txt_unlock over mc_bar.
        let left =
            |ui: &OriginalUi, commands: &mut Commands, name: &str, fallback, text: String, size| {
                let rect = ui.rect(&field(name), fallback);
                ui.typed_text(commands, text, rect, &ui.font, size, Color::WHITE, -1, 109.);
            };
        left(
            ui,
            commands,
            "txt_name",
            [tx + 60., ty - 2., 161., 19.],
            medal.name.clone(),
            13.,
        );
        let description = if !earned && medal.unlock.is_some() {
            "Secret Medal".to_string()
        } else {
            medal.description.clone()
        };
        let desc_rect = ui.rect(&field("txt_desc"), [tx + 60., ty + 13., 165., 30.]);
        let (desc, desc_size) = fit_lines(&description, desc_rect[2], 2, 9.);
        left(ui, commands, "txt_desc", desc_rect, desc, desc_size);
        let progress =
            (!medal.progress.is_empty()).then(|| profile.achievement_progress(&medal.id));
        let unlock = match (progress, &medal.unlock) {
            (Some(value), _) => medal.progress.replace('@', &commas(value)),
            (None, Some(name)) => format!("Unlocks {name} mod"),
            (None, None) => String::new(),
        };
        if let (Some(value), Some(target)) = (progress, medal.target) {
            let back = ui.rect(&field("mc_backbar"), [tx + 60.75, ty + 43.75, 151.6, 12.2]);
            ui.plate(commands, back, Color::BLACK);
            let width = (value as f32 / target.max(1) as f32 * 150.).min(150.);
            let bar = ui.rect(&field("mc_bar"), [tx + 61.5, ty + 44.15, 150., 11.1]);
            ui.plate(
                commands,
                [bar[0], bar[1], width, bar[3]],
                menu_actor::rgb(0xffcc00),
            );
        }
        left(
            ui,
            commands,
            "txt_unlock",
            [tx + 61., ty + 41.5, 151., 17.],
            unlock,
            10.,
        );
    }
}

/// Wraps `text` to `width` stage px (QTypeSquare-Bold advances about 0.6 em)
/// and steps the size down until it fits in `lines`, so long medal
/// descriptions stay inside the card instead of running past its edge.
fn fit_lines(text: &str, width: f32, lines: usize, size: f32) -> (String, f32) {
    let mut size = size;
    loop {
        let chars = (width / (size * 0.6)).floor().max(8.) as usize;
        let wrapped = inventory_ui::wrap(text, chars);
        if wrapped.len() <= lines || size <= 6.5 {
            return (
                wrapped.join(
                    "
",
                ),
                size,
            );
        }
        size -= 0.5;
    }
}

/// UT.addNumCommas
fn commas(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn preference_values(settings: &profile::Settings) -> [(&'static str, String, &'static str); 9] {
    [
        (
            "qual",
            ["Low", "Medium", "High"][settings.graph_quality.min(2) as usize].into(),
            "quality",
        ),
        (
            "eff",
            ["Low", "Medium", "High"][settings.graph_particles.min(2) as usize].into(),
            "particles",
        ),
        (
            "glow",
            if settings.graph_lights { "On" } else { "Off" }.into(),
            "lights",
        ),
        (
            "music",
            if settings.music { "On" } else { "Off" }.into(),
            "music",
        ),
        (
            "sound",
            if settings.sound { "On" } else { "Off" }.into(),
            "sound",
        ),
        (
            "shake",
            if settings.screen_shake { "On" } else { "Off" }.into(),
            "shake",
        ),
        (
            "bloody",
            if settings.screen_blood { "On" } else { "Off" }.into(),
            "blood",
        ),
        (
            "gore",
            ["Low", "Medium", "High"][settings.blood.min(2) as usize].into(),
            "gore",
        ),
        (
            "right",
            ["Reload", "Killstreak", "Swap Gun"][settings.right_click.min(2) as usize].into(),
            "right",
        ),
    ]
}

fn render_overlay(
    commands: &mut Commands,
    ui: &mut OriginalUi,
    game: &Match,
    profile: &profile::Profile,
    notice: &str,
) {
    if !game.paused {
        results_ui::draw(ui, commands, game, profile, notice);
        return;
    }
    let previous_page = std::mem::replace(&mut ui.page, "pause".into());
    // Hud frame 8 already contains the original panel, headings and buttons.
    if let Some(image) = ui.images.get("pause") {
        ui.image(commands, image, [0., 0., 800., 600.], 100.);
    }
    results_ui::draw_rows(ui, commands, game, [132.3, 135.35]);
    for (name, value, key) in preference_values(&profile.settings) {
        ui.source_field(
            commands,
            "pause",
            &format!("txt_{name}"),
            value,
            [0., 0.],
            112.,
        );
        ui.source_hit(
            &format!("bt_{name}"),
            [604.45, 153.6, 52.76, 12.93],
            Action::Preference(key),
        );
    }
    // Hud.InitPause hides the song arrows for a forced mission song.
    if let Some(title) = &game.song_title {
        ui.source_field(commands, "pause", "txt_song", title, [0., 0.], 112.);
        ui.source_hit("prevSong", [450.1, 430.4, 21.5, 15.7], Action::Song(-1));
        ui.source_hit("nextSong", [634.95, 430.4, 21.5, 15.7], Action::Song(1));
    }
    let (resume_text, quit_text, resume_action, quit_action) = if ui.quit_confirm {
        (
            "Confirm",
            "Cancel",
            Action::ReturnToMenu,
            Action::QuitPrompt(false),
        )
    } else {
        ("Resume", "Quit", Action::Resume, Action::QuitPrompt(true))
    };
    ui.source_field(commands, "pause", "txt_resume", resume_text, [0., 0.], 112.);
    ui.source_field(commands, "pause", "txt_quit", quit_text, [0., 0.], 112.);
    ui.source_hit("bt_resume", [132.96, 454.95, 114.16, 34.3], resume_action);
    ui.source_hit("bt_quit", [548.01, 454.95, 114.16, 34.3], quit_action);
    results_ui::notice_bar(ui, commands, notice);
    ui.page = previous_page;
}

pub fn preview_unit(profile: &profile::Profile, hero: &profile::HeroRecord) -> sfh_core::Unit {
    let mut unit = sfh_core::Unit::new(Point::default(), 0);
    let mut config =
        HeroConfig::for_class(ClassId::from_id(&hero.class_id).unwrap_or(ClassId::Engineer));
    config.name = hero.name.clone();
    config.level = hero.level;
    config.body_frame = hero.body as u32;
    config.head_frame = hero.head as u32;
    config.color = hero.color as u32;
    config.face = hero.face as u32;
    config.skin = hero.skin as u32;
    config.hair = hero.hair as u32;
    config.primary = weapon_id(
        hero.primary_item
            .and_then(|id| profile.item(id))
            .map(|item| item.weapon_id.as_str())
            .unwrap_or(profile::default_weapon_id(&hero.class_id, false)),
    );
    unit.configure_hero(config);
    unit
}
pub fn preview_units(ui: &OriginalUi, profile: &profile::Profile) -> Vec<sfh_core::Unit> {
    if ui.page == "deploy" {
        profile
            .squad
            .iter()
            .filter_map(|id| profile.hero(*id))
            .map(|hero| preview_unit(profile, hero))
            .collect()
    } else if ui.page == "heroes" {
        profile
            .hero(profile.selected_hero)
            .map(|hero| vec![preview_unit(profile, hero)])
            .unwrap_or_default()
    } else {
        Vec::new()
    }
}
/// Gregorian civil date from UTC plus the project's Asia/Saigon offset.
pub fn local_date() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let z = ((seconds + 7 * 3600) / 86400) as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    format!("{year:04}{month:02}{day:02}")
}
fn draw_missions(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    profile: &profile::Profile,
    menu: &Frontend,
) {
    mission_ui::draw(ui, commands, profile, menu);
    // Promotional Knight banner/link removed with the offline advertising UI.
}

#[derive(Component)]
pub struct OriginalHudArt;

fn objective_indicator_states(game: &Match) -> [(Option<u32>, String); 3] {
    let mut states = std::array::from_fn(|_| (None, String::new()));
    match game.world.config.mode {
        GameMode::Domination => {
            for (index, state) in states.iter_mut().enumerate() {
                // Source curTeam: 0 neutral, 1 blue, 2 orange; native teams: 0/1.
                let owner = game
                    .world
                    .holdpoints
                    .get(index)
                    .and_then(|point| point.owner);
                *state = (
                    Some(owner.map_or(1, |team| team as u32 + 2)),
                    ["A", "B", "C"][index].into(),
                );
            }
        }
        GameMode::CaptureTheFlag => {
            for (index, flag) in game.world.flags.iter().take(2).enumerate() {
                let carried = flag.carrier.is_some();
                states[index * 2] = (
                    Some((flag.team as u32 + 1) * 5 + u32::from(carried)),
                    if carried {
                        if flag.team == 0 { "?" } else { "!" }
                    } else {
                        ""
                    }
                    .into(),
                );
            }
        }
        _ => {}
    }
    states
}

fn draw_objective_indicators(
    commands: &mut Commands,
    ui: &OriginalUi,
    game: &Match,
    entities: &mut Vec<(Entity, Entity, u32, String)>,
) {
    if entities.is_empty() {
        for _ in 0..3 {
            let sprite = commands
                .spawn((Sprite::default(), Transform::default(), Visibility::Hidden))
                .id();
            let text = commands
                .spawn((
                    Text2d::default(),
                    TextFont {
                        font: ui.font.clone().into(),
                        font_size: FontSize::Px(10.),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    TextLayout::justify(Justify::Center),
                    Transform::default(),
                    Visibility::Hidden,
                ))
                .id();
            entities.push((sprite, text, 0, String::new()));
        }
    }
    for (index, ((frame, letter), (sprite, text, previous_frame, previous_letter))) in
        objective_indicator_states(game)
            .into_iter()
            .zip(entities.iter_mut())
            .enumerate()
    {
        let Some(frame) = frame else {
            commands.entity(*sprite).insert(Visibility::Hidden);
            commands.entity(*text).insert(Visibility::Hidden);
            continue;
        };
        let id = format!("hud_flag_{frame}");
        let (Some(image), Some(source)) = (ui.images.get(&id), ui.screens.get(&id)) else {
            continue;
        };
        let [x, y] = [25. + index as f32 * 33., 80.];
        commands.entity(*sprite).insert(Visibility::Inherited);
        commands.entity(*text).insert(Visibility::Inherited);
        if *previous_frame != frame {
            commands.entity(*sprite).insert((
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(source.width, source.height)),
                    ..default()
                },
                xy(
                    x + source.width * 0.5 - source.pivot[0],
                    y + source.height * 0.5 - source.pivot[1],
                    94.,
                ),
            ));
            if let Some(node) = source.nodes.iter().find(|node| node.name == "txt_letter") {
                commands.entity(*text).insert(xy(
                    x + node.x + node.width * 0.5,
                    y + node.y + node.height * 0.5,
                    96.,
                ));
            }
            *previous_frame = frame;
        }
        if *previous_letter != letter {
            commands.entity(*text).insert(Text2d::new(letter.clone()));
            *previous_letter = letter;
        }
    }
}

pub fn hud(
    mut commands: Commands,
    ui: Res<OriginalUi>,
    game: Res<Match>,
    save: Res<SaveGame>,
    content: Res<Content>,
    actors: Option<Res<gameplay_actor::GameplayActors>>,
    menu: Res<Frontend>,
    portraits: Option<Res<crate::hud_portraits::HudPortraitState>>,
    entities: Query<Entity, With<OriginalHudArt>>,
    mut labels: Query<(&Label, &mut Visibility)>,
    mut texts: Local<gameplay_ui::hud_kit::HudTexts>,
    mut objectives: Local<Vec<(Entity, Entity, u32, String)>>,
) {
    use gameplay_ui::hud_kit as kit;
    use ui_theme::{Align, palette, size};
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    if !matches!(game.screen, Screen::Game | Screen::Results) || game.paused || ui.results_summary {
        texts.clear(&mut commands);
        for (sprite, text, ..) in objectives.drain(..) {
            commands.entity(sprite).despawn();
            commands.entity(text).despawn();
        }
        return;
    }
    draw_objective_indicators(&mut commands, &ui, &game, &mut objectives);
    texts.hide_all(&mut commands);
    let texts = &mut *texts;
    // The source HUD and source scoreboard own every gameplay label.
    // In particular, never exempt the legacy SOLDIER/BOT scoreboard on Tab.
    for (_, mut v) in &mut labels {
        *v = Visibility::Hidden;
    }
    if !game.world.started() && game.screen == Screen::Game {
        kit::match_start(&mut commands, &ui, texts, game.world.config.mode);
    }
    if game.screen == Screen::Game {
        draw_hud_start(
            &mut commands,
            &ui,
            game.world.tick,
            game.world.config.start_delay_ticks,
        );
    }
    draw_bloody_screen(
        &mut commands,
        &ui,
        &game,
        save.0.profile.settings.screen_blood,
    );
    if let Some(speech) = &game.speech {
        kit::speech(
            &mut commands,
            &ui,
            texts,
            &game.world.units[speech.unit],
            &speech.text,
        );
    }
    let p = &game.world.units[game.world.controlled_unit];
    kit::score_panel(&mut commands, &ui, texts, &game);
    kit::hero_card(&mut commands, &ui, texts, p);
    kit::weapon_card(&mut commands, &ui, texts, p, game.world.tick);
    // AI.as:249-253: "Respawn in N" only during the last three seconds.
    if game.screen == Screen::Game && p.dead && (1..90).contains(&p.respawn_ticks) {
        // Bare countdown; a dark drop copy keeps it readable on any map.
        texts.put(
            &mut commands,
            "hud.respawn_shadow",
            format!("RESPAWN IN {}", p.respawn_ticks.div_ceil(30)),
            &ui.font_black,
            size::HERO,
            Color::BLACK.with_alpha(0.75),
            [302., 202., 200., 40.],
            Align::Center,
            95.9,
        );
        texts.put(
            &mut commands,
            "hud.respawn",
            format!("RESPAWN IN {}", p.respawn_ticks.div_ceil(30)),
            &ui.font_black,
            size::HERO,
            palette::TEXT,
            [300., 200., 200., 40.],
            Align::Center,
            96.,
        );
    }
    if p.dead || game.spectate.is_some() {
        kit::squad(
            &mut commands,
            &ui,
            &content,
            actors.as_deref(),
            texts,
            &game,
            portraits.as_ref().is_some_and(|state| state.ready)
                && crate::hud_portraits::active(&game, &menu),
        );
    }
}

/// Hud.as frame70 calls Game.startGame, then symbol3715 plays the START text
/// and its sweeping dark bar through frame99. The gameplay clock stops while
/// paused, so the HUD animation follows the same fixed 30 Hz tick as the match.
fn hud_start_source_frame(tick: u64, start_delay: u64, first_frame: u32) -> Option<u32> {
    let elapsed = u32::try_from(tick.checked_sub(start_delay)?).ok()?;
    first_frame.checked_add(elapsed)
}

fn draw_hud_start(commands: &mut Commands, ui: &OriginalUi, tick: u64, start_delay: u64) {
    let Some(source_frame) =
        hud_start_source_frame(tick, start_delay, ui.hud_start.starts_at_frame)
    else {
        return;
    };
    let Some(frame) = ui
        .hud_start
        .frames
        .iter()
        .find(|frame| frame.source_frame == source_frame)
    else {
        return;
    };
    if let Some(placement) = &frame.bar {
        draw_hud_start_piece(
            commands,
            &ui.hud_start.bar,
            &ui.hud_start_bar,
            placement,
            97.,
        );
    }
    if let Some(placement) = &frame.text {
        let image = placement
            .texture
            .as_ref()
            .and_then(|path| ui.hud_start_variants.get(path))
            .unwrap_or(&ui.hud_start_text);
        draw_hud_start_piece(commands, &ui.hud_start.text, image, placement, 98.);
    }
}

fn draw_hud_start_piece(
    commands: &mut Commands,
    piece: &HudStartPiece,
    image: &Handle<Image>,
    placement: &HudStartPlacement,
    z: f32,
) {
    let [sx, _, _, sy, tx, ty] = placement.matrix;
    let x = tx + (piece.width * 0.5 - piece.pivot[0]) * sx;
    let y = ty + (piece.height * 0.5 - piece.pivot[1]) * sy;
    let mut transform = xy(x, y, z);
    transform.scale = Vec3::new(sx, sy, 1.);
    commands.spawn((
        Sprite {
            image: image.clone(),
            color: Color::WHITE.with_alpha(placement.mult[3]),
            custom_size: Some(Vec2::new(piece.width, piece.height)),
            ..default()
        },
        transform,
        OriginalHudArt,
    ));
}

/// Status.EnterFrame: bloodyscreen.alpha = 1 - hp% * 1.8 below half health,
/// 1 when dead; SD.screenBlood picks frame 1 (blood) or 2 (vignette), and
/// Status.reset flips it randomly on each life.
fn draw_bloody_screen(commands: &mut Commands, ui: &OriginalUi, game: &Match, blood: bool) {
    if game.screen != Screen::Game {
        return;
    }
    let unit = &game.world.units[game.world.controlled_unit];
    let alpha = if unit.dead {
        1.
    } else {
        let hp = (unit.hp / unit.hp_max.max(1.)) as f32;
        if hp > 0.5 { 0. } else { 1. - hp * 1.8 }
    };
    let Some(image) = ui.images.get(if blood {
        "hud_bloodyscreen_1"
    } else {
        "hud_bloodyscreen_2"
    }) else {
        return;
    };
    if alpha <= 0. {
        return;
    }
    let flip = |bit: u32| if unit.deaths >> bit & 1 == 0 { 1. } else { -1. };
    // Beneath the HUD plate (z 85), above the world.
    let mut transform = xy(400., 300., 84.);
    transform.scale = Vec3::new(flip(0), flip(1), 1.);
    commands.spawn((
        Sprite {
            image: image.clone(),
            color: Color::WHITE.with_alpha(alpha.min(1.)),
            custom_size: Some(Vec2::new(800., 600.)),
            ..default()
        },
        transform,
        OriginalHudArt,
    ));
}

#[cfg_attr(not(test), allow(dead_code))]
fn hud_progress_span(bar: &UiBar, score_field: Option<&UiNode>) -> (f32, f32) {
    // Keep the source score cell on its grey backing. A moving white cap
    // otherwise crosses the white digits at low scores (notably 3 / 15).
    // The remaining track still reaches the original endpoint at 100%.
    let Some(node) = score_field else {
        return (bar.x, bar.width);
    };
    let end = bar.x + bar.width;
    let start = (node.x + node.width + 2.).clamp(bar.x, end);
    (start, end - start)
}

#[cfg_attr(not(test), allow(dead_code))]
fn hud_text_style(name: &str) -> (i8, u8, f32) {
    match name {
        "txt_curgun" => (1, 0, 12.),
        "txt_spare" => (-1, 1, 15.),
        "txt_hp" => (-1, 1, 15.),
        "txt_ar" => (-1, 0, 13.),
        "txt_ammo" => (1, 0, 13.),
        "txt_classname" => (-1, 1, 10.),
        "txt_level" => (-1, 1, 12.),
        "txt_streakready" => (1, 1, 10.),
        "txt_feed" => (1, 0, 12.),
        "scorebar.modetxt" => (-1, 1, 12.),
        "scorebar.scoretxt1" | "scorebar.scoretxt2" => (1, 1, 12.),
        "txt_respawn" => (0, 2, 25.),
        _ => (0, 0, 10.),
    }
}
fn hud_ammo_text(unit: &sfh_core::Unit) -> (String, String) {
    let gun = unit.gun_stats();
    if unit.loadout[unit.weapon_slot].is_melee() {
        return ("-".into(), "---".into());
    }
    (
        unit.ammo.to_string(),
        if gun.no_clip || gun.infinite_spare {
            "---".into()
        } else {
            format!("{:03}", unit.spare_ammo)
        },
    )
}
#[cfg(test)]
mod hud_start_tests {
    use super::*;

    #[test]
    fn start_sprite_uses_authored_frames_when_gameplay_unfreezes() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/derived/scripts/hud_feedback.json");
        let feedback: HudFeedbackCatalog = read_json(path);
        let start = feedback.start;
        assert_eq!(start.starts_at_frame, 70);
        assert_eq!(hud_start_source_frame(60, 61, start.starts_at_frame), None);
        assert_eq!(
            hud_start_source_frame(61, 61, start.starts_at_frame),
            Some(70)
        );
        assert_eq!(
            hud_start_source_frame(90, 61, start.starts_at_frame),
            Some(99)
        );
        let at = |source_frame| {
            start
                .frames
                .iter()
                .find(|frame| frame.source_frame == source_frame)
        };
        assert!(at(70).unwrap().text.is_some());
        assert!(at(74).unwrap().text.as_ref().unwrap().texture.is_some());
        assert!(at(76).unwrap().text.is_some());
        assert!(at(99).unwrap().text.is_some());
        assert!(at(100).unwrap().text.is_none());
        assert!(at(100).unwrap().bar.is_none());
    }
}
#[cfg(test)]
mod box_prompt_tests {
    use super::{Action, box_prompt};

    #[test]
    fn store_and_inventory_boxes_open_source_buy_and_sell_prompts() {
        assert!(matches!(
            box_prompt("store", &Action::Item(7)),
            Some((Action::Buy, Some(7), None))
        ));
        assert!(matches!(
            box_prompt("store", &Action::Attachment(3)),
            Some((Action::BuyAttachment, None, Some(3)))
        ));
        assert!(matches!(
            box_prompt("inventory", &Action::Item(9)),
            Some((Action::Sell, Some(9), None))
        ));
        assert!(matches!(
            box_prompt("inventory", &Action::Attachment(2)),
            Some((Action::SellAttachment, None, Some(2)))
        ));
        // heroesInv equips on click and workshopInv picks a gun; no prompt.
        assert!(box_prompt("heroesInv", &Action::Item(9)).is_none());
        assert!(box_prompt("workshopInv", &Action::Item(9)).is_none());
    }
}

#[cfg(test)]
mod info_tooltip_tests {
    use super::*;

    /// Menu.as:1486-1526 raises the same source InfoBox for sidebar rows
    /// and the navigation tabs. No second themed tooltip is overlaid.
    #[test]
    fn sidebar_category_rows_raise_the_source_infobox() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        for page in ["inventory", "heroesInv", "workshopInv"] {
            app.world_mut().resource_mut::<OriginalUi>().page = page.to_string();
            let (rows, tab) = {
                let ui = app.world().resource::<OriginalUi>();
                let screen = ui.screens.get(page).expect(page);
                let rows: Vec<(String, Vec2)> = screen
                    .nodes
                    .iter()
                    .filter(|node| {
                        STATS_INFO
                            .iter()
                            .any(|entry| entry.0 == node.name && entry.0.starts_with("weap"))
                    })
                    .map(|node| {
                        (
                            node.name.clone(),
                            Vec2::new(node.x + node.width * 0.5, node.y + node.height * 0.5),
                        )
                    })
                    .collect();
                let tab = screen
                    .nodes
                    .iter()
                    .find(|node| node.name == "missions")
                    .unwrap();
                (
                    rows,
                    Vec2::new(tab.x + tab.width * 0.5, tab.y + tab.height * 0.5),
                )
            };
            assert_eq!(rows.len(), 13, "{page} should expose 13 category rows");
            let ui = app.world().resource::<OriginalUi>();
            for (name, pointer) in rows {
                assert_eq!(
                    hovered_info(ui, pointer, true),
                    Some(name.as_str()),
                    "{page} at {pointer:?}"
                );
            }
            // Top tabs keep their source InfoBox; only the category rows double.
            assert_eq!(hovered_info(ui, tab, true), Some("missions"), "{page}");
        }
        // The suppression is limited to `weapN`: other InfoBoxes still hover.
        app.world_mut().resource_mut::<OriginalUi>().page = "heroes".into();
        let ui = app.world().resource::<OriginalUi>();
        let health = ui.screens["heroes"]
            .nodes
            .iter()
            .find(|node| node.name == "health")
            .unwrap();
        let pointer = Vec2::new(
            health.x + health.width * 0.5,
            health.y + health.height * 0.5,
        );
        assert_eq!(hovered_info(ui, pointer, true), Some("health"));
        assert_eq!(hovered_info(ui, pointer, false), None);
    }
}

#[cfg(test)]
mod hud_tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn objective_hud_uses_source_ownership_and_carrier_frames() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let mut game = app.world_mut().resource_mut::<Match>();
        game.world.config.mode = GameMode::Domination;
        game.world.holdpoints = [None, Some(0), Some(1)]
            .map(|owner| sfh_core::HoldPoint {
                pos: Point::default(),
                owner,
                flag_position: -10.,
                captured_by: None,
            })
            .into();
        assert_eq!(
            objective_indicator_states(&game),
            [
                (Some(1), "A".into()),
                (Some(2), "B".into()),
                (Some(3), "C".into())
            ]
        );
        game.world.config.mode = GameMode::CaptureTheFlag;
        game.world.flags = (0..2)
            .map(|team| sfh_core::Flag {
                team,
                home: Point::default(),
                carrier: None,
            })
            .collect();
        assert_eq!(
            objective_indicator_states(&game),
            [
                (Some(5), "".into()),
                (None, "".into()),
                (Some(10), "".into())
            ]
        );
        game.world.flags[0].carrier = Some(1);
        game.world.flags[1].carrier = Some(0);
        assert_eq!(
            objective_indicator_states(&game),
            [
                (Some(6), "?".into()),
                (None, "".into()),
                (Some(11), "!".into())
            ]
        );
    }

    #[test]
    fn objective_hud_keeps_flag_entities_when_ownership_changes() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        app.world_mut().resource_mut::<Match>().world.config.mode = GameMode::Domination;
        let hud = app.world_mut().register_system(super::hud);
        app.world_mut().run_system(hud).unwrap();
        let mut query = app
            .world_mut()
            .query_filtered::<(Entity, &Sprite), Without<OriginalHudArt>>();
        let before: BTreeSet<_> = query.iter(app.world()).map(|(e, _)| e).collect();
        assert_eq!(before.len(), 3);
        app.world_mut().resource_mut::<Match>().world.holdpoints = vec![sfh_core::HoldPoint {
            pos: Point::default(),
            owner: Some(0),
            flag_position: -65.,
            captured_by: Some(0),
        }];
        app.world_mut().run_system(hud).unwrap();
        assert_eq!(before, query.iter(app.world()).map(|(e, _)| e).collect());
        let expected = app.world().resource::<OriginalUi>().images["hud_flag_2"].clone();
        assert!(
            query
                .iter(app.world())
                .any(|(_, sprite)| sprite.image == expected)
        );
    }

    fn art_entities(world: &mut bevy::ecs::world::World) -> BTreeSet<Entity> {
        let mut query = world.query_filtered::<Entity, With<OriginalUiArt>>();
        query.iter(world).collect()
    }

    #[test]
    fn title_keeps_source_play_geometry_and_over_down_art() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        let render = app.world_mut().register_system(super::render);
        app.world_mut().run_system(render).unwrap();
        let (over, down) = {
            let ui = app.world().resource::<OriginalUi>();
            let button = ui
                .hover_buttons
                .iter()
                .find(|b| b.screen == "title")
                .unwrap();
            let hit = ui
                .hits
                .iter()
                .find(|h| matches!(h.action, Action::TitlePlay))
                .unwrap();
            assert_eq!(hit.rect, button.hit_rect);
            (
                ui.images[&button.over].clone(),
                ui.images[&button.down].clone(),
            )
        };
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.pointer = Vec2::new(395., 530.);
            game.pointer_inside = true;
        }
        let source_visible = |app: &mut App, image: &Handle<Image>| {
            let mut sprites = app.world_mut().query::<(&Sprite, &Visibility)>();
            sprites
                .iter(app.world())
                .any(|(s, v)| s.image == *image && *v != Visibility::Hidden)
        };
        app.world_mut().run_system(render).unwrap();
        assert!(source_visible(&mut app, &over));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.world_mut().run_system(render).unwrap();
        assert!(source_visible(&mut app, &down));
    }

    #[test]
    fn picker_marks_guns_above_the_hero_level_like_itembox() {
        assert_eq!(
            inventory_ui::level_tint(Some(3), 4),
            menu_actor::rgb(0xff6600)
        );
        assert_eq!(
            inventory_ui::level_tint(Some(4), 4),
            menu_actor::rgb(0xffcc00)
        );
        assert_eq!(
            inventory_ui::level_tint(None, 30),
            menu_actor::rgb(0xffcc00)
        );
    }

    #[test]
    fn play_flashes_then_fades_to_black_over_the_splash_outro() {
        assert_eq!(title_play_overlay(0.).map(|o| o.1), Some(0.298));
        let early = title_play_overlay(0.2).unwrap().1;
        let late = title_play_overlay(1.6).unwrap().1;
        assert!(early < late && late <= 1.);
        // Frame 70 (56 frames after PLAY) hands over to the menu.
        assert!(title_play_overlay(56. / 30. + 0.01).is_none());
        assert_eq!(menu_cue(&Action::TitlePlay, "title", true), Some("S_Shot"));
        assert_eq!(profile::Settings::gain(10), 1.);
        assert_eq!(profile::Settings::gain(0), 0.);
    }

    #[test]
    fn match_end_uses_every_source_frame_and_layers_around_the_scoreboard() {
        let (mut app, path) = crate::input_tests::fixture(Screen::Results);
        let system = app.world_mut().register_system(end_fade);
        // First run creates the two persistent entities.
        app.world_mut().run_system(system).unwrap();
        for ticks in [0, 20, 43, 123, 135, 147, 150] {
            app.world_mut().resource_mut::<Match>().end_ticks = ticks;
            app.world_mut().run_system(system).unwrap();
            for (layer, z) in [("under", 100.), ("over", 150.)] {
                let image = app.world().resource::<OriginalUi>().images
                    [&format!("match_end_{}_{layer}", 101 + ticks)]
                    .clone();
                let mut query = app
                    .world_mut()
                    .query::<(&Sprite, &Transform, &Visibility)>();
                assert!(
                    query
                        .iter(app.world())
                        .any(|(sprite, transform, visible)| sprite.image == image
                            && transform.translation.z == z
                            && *visible == Visibility::Visible)
                );
            }
        }
        assert_eq!(END_SCREEN_TICKS, 150);
        drop(app);
        crate::input_tests::cleanup(&path);
    }

    #[test]
    fn medal_descriptions_fit_two_lines_of_the_card() {
        for text in [
            "Kill 250 status afflicted enemies as an Elite.",
            "Take 100,000 damage as a Juggernaut.",
            "Get 175 headshot kills as a Sniper.",
        ] {
            let (wrapped, size) = fit_lines(text, 165., 2, 9.);
            let lines: Vec<_> = wrapped.lines().collect();
            assert!(lines.len() <= 2, "{text}");
            assert!(
                lines
                    .iter()
                    .all(|l| l.chars().count() as f32 * size * 0.6 <= 165.),
                "{text}"
            );
        }
    }

    #[test]
    fn main_buttons_and_roster_tiles_use_source_empty_click() {
        for action in [
            Action::Page("heroes"),
            Action::Page("options"),
            Action::Hero(1),
            Action::RecruitPanel,
        ] {
            assert_eq!(menu_cue(&action, "missions", true), Some("S_Empty"));
        }
        assert_eq!(
            menu_cue(&Action::Difficulty, "missions", true),
            Some("S_Click")
        );
        assert_eq!(
            menu_cue(&Action::Page("heroes"), "missions", false),
            Some("S_Error")
        );
    }

    #[test]
    fn recruit_hover_uses_modal_depth_and_respects_disabled_hire() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        {
            let mut ui = app.world_mut().resource_mut::<OriginalUi>();
            ui.page = "heroes".into();
            ui.recruiting = true;
        }
        app.world_mut().resource_mut::<SaveGame>().0.profile.credits = 100_000;
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.pointer = Vec2::new(330., 466.);
            game.pointer_inside = true;
        }
        let render = app.world_mut().register_system(super::render);
        app.world_mut().run_system(render).unwrap();
        app.world_mut().run_system(render).unwrap();
        let over = {
            let ui = app.world().resource::<OriginalUi>();
            let button = ui
                .hover_buttons
                .iter()
                .find(|b| b.screen == "recruit_modal" && (b.hit_rect[0] - 285.6).abs() < 1.)
                .unwrap();
            ui.images[&button.over].clone()
        };
        let mut sprites = app
            .world_mut()
            .query::<(Entity, &Sprite, &Visibility, &Transform)>();
        let (entity, _, _, transform) = sprites
            .iter(app.world())
            .find(|(_, s, v, _)| s.image == over && **v != Visibility::Hidden)
            .unwrap();
        assert_eq!(transform.translation.z, 119.5);
        {
            let mut save = app.world_mut().resource_mut::<SaveGame>();
            save.0.profile.last_hire_day = Some(save.0.profile.day);
        }
        app.world_mut().resource_mut::<OriginalUi>().dirty = true;
        app.world_mut().run_system(render).unwrap();
        app.world_mut().run_system(render).unwrap();
        assert_eq!(
            *app.world().get::<Visibility>(entity).unwrap(),
            Visibility::Hidden
        );
    }

    #[test]
    fn pointer_motion_inside_same_target_retains_menu_entities() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        let render = app.world_mut().register_system(super::render);
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.pointer = Vec2::new(350., 530.);
            game.pointer_inside = true;
        }
        app.world_mut().run_system(render).unwrap();
        app.world_mut().run_system(render).unwrap();
        let before = art_entities(app.world_mut());
        assert!(!before.is_empty());
        app.world_mut().resource_mut::<Match>().pointer.x += 20.;
        app.world_mut().run_system(render).unwrap();
        assert_eq!(before, art_entities(app.world_mut()));
    }

    #[test]
    fn crossing_hover_targets_retains_static_menu_entities() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        let render = app.world_mut().register_system(super::render);
        app.world_mut().run_system(render).unwrap();
        let before = art_entities(app.world_mut());
        {
            let mut game = app.world_mut().resource_mut::<Match>();
            game.pointer = Vec2::new(350., 530.);
            game.pointer_inside = true;
        }
        app.world_mut().run_system(render).unwrap();
        assert_eq!(before, art_entities(app.world_mut()));
        app.world_mut().resource_mut::<Match>().pointer_inside = false;
        app.world_mut().run_system(render).unwrap();
        assert_eq!(before, art_entities(app.world_mut()));
    }

    #[test]
    fn source_actor_animation_advances_without_recreating_static_menu() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        app.world_mut().resource_mut::<OriginalUi>().page = "heroes".into();
        let render = app.world_mut().register_system(super::render);
        app.world_mut().run_system(render).unwrap();
        // The first draw can populate the lazy image cache; establish the
        // stable entity set after its signature has caught up.
        app.world_mut().run_system(render).unwrap();
        let before = art_entities(app.world_mut());
        let mut query = app
            .world_mut()
            .query_filtered::<(Entity, &Transform), With<menu_actor::MenuActorAnimation>>();
        let transforms: HashMap<_, _> = query.iter(app.world()).map(|(e, t)| (e, *t)).collect();
        assert!(!transforms.is_empty());
        let mut moved = false;
        for _ in 0..10 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(34));
            app.world_mut().run_system(render).unwrap();
            moved |= query
                .iter(app.world())
                .any(|(e, t)| transforms.get(&e) != Some(t));
        }
        assert!(moved, "original actor timeline should continue playing");
        assert_eq!(before, art_entities(app.world_mut()));
    }

    #[test]
    fn hud_updates_values_on_existing_text_entities_and_cleans_up() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Game);
        let hud = app.world_mut().register_system(super::hud);
        app.world_mut().run_system(hud).unwrap();
        let mut query = app.world_mut().query::<(Entity, &Text2d)>();
        let before: BTreeSet<_> = query.iter(app.world()).map(|(e, _)| e).collect();
        assert!(!before.is_empty());
        let controlled = app.world().resource::<Match>().world.controlled_unit;
        app.world_mut().resource_mut::<Match>().world.units[controlled].hp = 42.;
        app.world_mut().run_system(hud).unwrap();
        assert_eq!(before, query.iter(app.world()).map(|(e, _)| e).collect());
        assert!(query.iter(app.world()).any(|(_, text)| text.0 == "42"));
        app.world_mut().resource_mut::<Match>().screen = Screen::Menu;
        app.world_mut().run_system(hud).unwrap();
        assert_eq!(query.iter(app.world()).count(), 0);
    }

    #[test]
    fn hover_ignores_hidden_zero_sized_and_outside_targets() {
        let hits = vec![
            Hit {
                rect: [10., 10., 20., 20.],
                action: Action::Buy,
            },
            Hit {
                rect: [10., 10., 0., 0.],
                action: Action::Sell,
            },
        ];
        assert_eq!(hovered_hit(&hits, Vec2::new(10., 10.), true), Some(0));
        assert_eq!(hovered_hit(&hits, Vec2::new(10., 10.), false), None);
    }
    #[test]
    fn source_ammo_fields_keep_clip_and_three_digit_spares_during_reload() {
        let mut unit = sfh_core::Unit::new(Point::default(), 0);
        unit.configure_hero(HeroConfig::for_class(ClassId::Engineer));
        unit.ammo = 7;
        unit.spare_ammo = 6;
        unit.reload_ticks = 20;
        assert_eq!(hud_ammo_text(&unit), ("7".into(), "006".into()));
        unit.loadout[0] = WeaponId::Knife;
        assert_eq!(hud_ammo_text(&unit), ("-".into(), "---".into()));
        unit.loadout[0] = WeaponId::FlameThrower;
        assert_eq!(hud_ammo_text(&unit).1, "---");
    }
    #[test]
    fn every_store_armor_has_its_own_underscore_art_distinct_from_the_skill_icon() {
        // ItemBox.as:391-395: armorPerk boxes with an armorname show perk.gotoAndStop("_"+sprite).
        let source = include_str!("../../../SFH3_datas/scripts/ItemBox.as");
        assert!(source.contains("this.cont.item.perk.gotoAndStop(\"_\" + this.perkInfo.sprite);"));
        let perks: Perks =
            serde_json::from_str(include_str!("../../../assets/derived/scripts/perks.json"))
                .unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let armors: Vec<_> = profile::attachment_catalog()
            .iter()
            .filter(|a| a.armor)
            .collect();
        assert_eq!(armors.len(), 15);
        for armor in armors {
            let perk = perks.perks.iter().find(|p| p.id == armor.id).unwrap();
            let art = perk
                .armor_icon
                .as_deref()
                .unwrap_or_else(|| panic!("{} has no armor art", armor.id));
            let skill = perk.icon.as_deref().unwrap();
            assert_ne!(
                std::fs::read(root.join(art)).unwrap(),
                std::fs::read(root.join(skill)).unwrap(),
                "{}: armor art must not reuse the hero skill icon",
                armor.id
            );
        }
        assert!(
            perks
                .perks
                .iter()
                .filter(|p| p.armor_icon.is_some())
                .all(|p| {
                    profile::attachment_catalog()
                        .iter()
                        .any(|a| a.armor && a.id == p.id)
                })
        );
    }
    #[test]
    fn score_progress_and_caps_leave_numeric_cells_clear_at_every_score() {
        let catalog: UiCatalog =
            serde_json::from_str(include_str!("../../../assets/derived/scripts/ui.json")).unwrap();
        let hud = catalog.screens.iter().find(|s| s.id == "hud").unwrap();
        for number in [1, 2] {
            let field = hud
                .nodes
                .iter()
                .find(|n| n.name == format!("scorebar.scoretxt{number}"))
                .unwrap();
            for team in [0, 1, 2] {
                let id = format!("scorebar{number}_{team}");
                let bar = catalog.bars.iter().find(|b| b.id == id).unwrap();
                let cap = catalog
                    .bars
                    .iter()
                    .find(|b| b.id == format!("{id}_cap"))
                    .unwrap();
                let (start, span) = hud_progress_span(bar, Some(field));
                assert!(span > 0.);
                assert!((start + span - bar.x - bar.width).abs() < 0.001);
                for score in 0..=15 {
                    let cap_left = cap.x + start - bar.x + span * score as f32 / 15.;
                    assert!(cap_left > field.x + field.width);
                }
            }
        }
        let hp = catalog.bars.iter().find(|b| b.id == "hp").unwrap();
        assert_eq!(hud_progress_span(hp, None), (hp.x, hp.width));
    }
    #[test]
    fn source_hud_metadata_retains_alignment_and_major_font_sizes() {
        let catalog: UiCatalog =
            serde_json::from_str(include_str!("../../../assets/derived/scripts/ui.json")).unwrap();
        let hud = catalog
            .screens
            .iter()
            .find(|screen| screen.id == "hud")
            .unwrap();
        assert!(
            hud.nodes
                .iter()
                .any(|node| node.name == "txt_ammo" && node.x > 590.)
        );
        assert_eq!(hud_text_style("txt_ammo"), (1, 0, 13.));
        assert_eq!(hud_text_style("txt_hp"), (-1, 1, 15.));
        let source = include_str!("../../../SFH3_datas/scripts/Hud.as");
        assert!(source.contains("this.txt_spare.text = \"00\" + _curGun.spareAmmo"));
    }
}

#[derive(Component)]
pub struct MedalArt;

/// Stats_Achievements.setAchievement: an always-on-top `ach` clip
/// (symbol2855) with icon, name, desc and "X mod unlocked!", plus S_Medal.
#[derive(Default)]
pub struct MedalState {
    known: Option<std::collections::BTreeSet<String>>,
    queue: std::collections::VecDeque<String>,
    showing: Option<(String, f32)>,
}

const MEDAL_SECONDS: f32 = 4.;

#[allow(clippy::too_many_arguments)]
pub fn medal_popup(
    mut commands: Commands,
    mut state: Local<MedalState>,
    time: Res<Time>,
    ui: Res<OriginalUi>,
    save: Res<SaveGame>,
    game: Res<Match>,
    assets: Res<AssetServer>,
    art: Query<Entity, With<MedalArt>>,
) {
    let earned = &save.0.profile.achievements;
    match &state.known {
        None => state.known = Some(earned.clone()),
        Some(known) if known != earned => {
            let fresh: Vec<_> = earned.difference(known).cloned().collect();
            state.queue.extend(fresh);
            state.known = Some(earned.clone());
        }
        _ => {}
    }
    if let Some((_, left)) = state.showing.as_mut() {
        *left -= time.delta_secs();
        if *left <= 0. {
            state.showing = None;
        }
    }
    if state.showing.is_none() {
        if let Some(id) = state.queue.pop_front() {
            if !game.muted && save.0.profile.settings.sound {
                music::spawn_source_sound(&mut commands, &assets, "S_Medal");
            }
            state.showing = Some((id, MEDAL_SECONDS));
        }
    }
    for entity in &art {
        commands.entity(entity).despawn();
    }
    let Some((id, left)) = &state.showing else {
        return;
    };
    let Some(medal) = profile::achievement_catalog().iter().find(|a| &a.id == id) else {
        return;
    };
    // Slide in from the top over the first and last quarter second.
    let shown = (MEDAL_SECONDS - left).min(*left).min(0.25) / 0.25;
    let y = -70. + shown * 80.;
    let [x, w, h] = [225., 350., 66.];
    commands.spawn((
        Sprite::from_color(Color::BLACK.with_alpha(0.85), Vec2::new(w, h)),
        xy(x + w * 0.5, y + h * 0.5, 300.),
        MedalArt,
    ));
    let unlock = medal
        .unlock
        .as_ref()
        .map(|m| format!("{m} mod unlocked!"))
        .unwrap_or_default();
    for (text, font, size, ty, tint) in [
        (
            medal.name.as_str(),
            &ui.font_black,
            16.,
            y + 14.,
            color(1., 0.85, 0.25),
        ),
        (
            medal.description.as_str(),
            &ui.font,
            11.,
            y + 34.,
            Color::WHITE,
        ),
        (unlock.as_str(), &ui.font, 11., y + 52., color(0.5, 1., 0.6)),
    ] {
        commands.spawn((
            Text2d::new(text),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(tint),
            xy(x + w * 0.5, ty, 301.),
            MedalArt,
        ));
    }
}

#[cfg(test)]
mod source_purchase_flow_tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    #[test]
    fn buying_guns_and_mods_keeps_store_open_and_removes_the_offer() {
        for attachment in [false, true] {
            let (mut app, path) = crate::input_tests::fixture(Screen::Menu);
            app.world_mut().resource_mut::<SaveGame>().0.profile.credits = 25000;
            let before = {
                let save = app.world().resource::<SaveGame>();
                if attachment {
                    (
                        save.0.profile.attachment_shop[0].id,
                        save.0.profile.attachment_shop[0].price(),
                    )
                } else {
                    (save.0.profile.shop[0].id, save.0.profile.shop[0].price())
                }
            };
            app.world_mut()
                .run_system_once(
                    move |mut ui: ResMut<OriginalUi>,
                          mut game: ResMut<Match>,
                          mut save: ResMut<SaveGame>,
                          mut menu: ResMut<Frontend>,
                          mut commands: Commands| {
                        ui.page = "store".into();
                        ui.category = Some(3);
                        if attachment {
                            ui.selected_attachment = Some(before.0)
                        } else {
                            ui.selected_item = Some(before.0)
                        }
                        ui.confirm = Some((
                            String::new(),
                            if attachment {
                                Action::BuyAttachment
                            } else {
                                Action::Buy
                            },
                        ));
                        ui.hits = vec![Hit {
                            rect: [0., 0., 20., 20.],
                            action: Action::Confirmed(Box::new(if attachment {
                                Action::BuyAttachment
                            } else {
                                Action::Buy
                            })),
                        }];
                        game.pointer = Vec2::new(10., 10.);
                        game.pointer_inside = true;
                        let mut mouse = ButtonInput::<MouseButton>::default();
                        mouse.press(MouseButton::Left);
                        input(
                            &mut ui,
                            &mut menu,
                            &mut save.0,
                            &mut game,
                            &ButtonInput::<KeyCode>::default(),
                            &mouse,
                            &mut commands,
                        );
                    },
                )
                .unwrap();
            let ui = app.world().resource::<OriginalUi>();
            assert_eq!(ui.page, "store");
            assert_eq!(ui.category, Some(3));
            assert!(ui.confirm.is_none());
            assert!(ui.selected_item.is_none() && ui.selected_attachment.is_none());
            let save = app.world().resource::<SaveGame>();
            assert_eq!(save.0.profile.credits, 25000 - before.1);
            if attachment {
                assert!(
                    !save
                        .0
                        .profile
                        .attachment_shop
                        .iter()
                        .any(|a| a.id == before.0)
                );
            } else {
                assert!(!save.0.profile.shop.iter().any(|a| a.id == before.0));
            }
            drop(app);
            crate::input_tests::cleanup(&path);
        }
    }
}
