//! Original compact ItemBox grid and its expanded gun/perk card.
//! Positions follow Menu's hitboxes; values come from ItemBox.InitGun.
//! Active cards are rendered from ItemBox2380 by `itembox_ui`.
use super::ui_theme::{self, Align, palette, size as ts};
use super::*;
use bevy::sprite::Anchor;
#[path = "commerce_ui.rs"]
mod source;

const GOLD: u32 = 0xffcc00;
const GRID_COLUMNS: usize = 4;
/// Opaque slate used under panels that must hide the baked plate art.
const COVER: Color = Color::srgb(0.16, 0.16, 0.16);
const CARD: Color = Color::srgb(0.22, 0.22, 0.22);

#[derive(Clone, Default)]
pub(super) struct Motion {
    page: String,
    clock: f64,
    entered: f64,
    card: Option<(u64, f64, [f32; 4], [f32; 4])>,
    hits: Vec<(usize, [f32; 4], bool)>,
    /// Funds at the last redraw, so cards can grey out unaffordable buys.
    credits: u64,
}
impl Motion {
    pub(super) fn now(&self) -> f64 {
        self.clock
    }
    pub(super) fn slide_offset(&self) -> f32 {
        self.slide()
    }
    pub(super) fn clear_hits(&mut self) {
        self.hits.clear();
    }
    pub(super) fn tick(&mut self, page: &str, clock: f64) {
        self.clock = clock;
        if self.page != page {
            self.page = page.into();
            self.entered = clock;
            self.card = None;
            self.hits.clear();
        }
    }
    fn open(&mut self, id: u64, slot: [f32; 4], panel: [f32; 4]) {
        if !self.card.is_some_and(|card| card.0 == id) {
            self.card = Some((id, self.clock, slot, panel));
        }
    }
    fn slide(&self) -> f32 {
        let distance = match self.page.as_str() {
            "store" => 302.,
            "inventory" => 598.,
            _ => 0.,
        };
        distance * 0.7_f32.powf(((self.clock - self.entered).max(0.) * 30.) as f32)
    }
    fn rect(&self, rect: [f32; 4], detail: bool) -> [f32; 4] {
        let visual = ItemVisual {
            base: xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, 0.),
            detail,
            bob: false,
        };
        let t = visual.transform(self);
        let w = rect[2] * t.scale.x;
        let h = rect[3] * t.scale.y;
        [
            t.translation.x + 400. - w * 0.5,
            300. - t.translation.y - h * 0.5,
            w,
            h,
        ]
    }
}

#[derive(Component, Clone)]
pub(crate) struct ItemVisual {
    base: Transform,
    detail: bool,
    /// ItemBox.cont "hover" timeline: the open box's gun bobs.
    bob: bool,
}
impl ItemVisual {
    pub(super) fn new(x: f32, y: f32, z: f32) -> Self {
        Self {
            base: xy(x, y, z),
            detail: z >= 120.,
            bob: false,
        }
    }
    pub(super) fn transform(&self, motion: &Motion) -> Transform {
        let mut transform = self.base;
        // Acquired-item cards belong to GetItem's modal, outside Menu.cont.
        if self.base.translation.z >= 500. {
            return transform;
        }
        if self.bob {
            if let Some((_, began, ..)) = motion.card {
                transform.translation.y -= gun_bob((motion.clock - began) as f32);
            }
        }
        if self.detail {
            if let Some((_, began, slot, panel)) = motion.card {
                // ItemBox.EnterFrame eases position and scale by .5 at 30 Hz.
                let closed = 0.5_f32.powf(((motion.clock - began).max(0.) * 30.) as f32);
                let center =
                    xy(panel[0] + panel[2] * 0.5, panel[1] + panel[3] * 0.5, 0.).translation;
                let origin = xy(slot[0] + slot[2] * 0.5, slot[1] + slot[3] * 0.5, 0.).translation;
                let scale = Vec3::new(
                    1. - closed * (1. - slot[2] / panel[2]),
                    1. - closed * (1. - slot[3] / panel[3]),
                    1.,
                );
                let offset = transform.translation - center;
                transform.translation = center + offset * scale + (origin - center) * closed;
                transform.scale *= scale;
            }
        }
        // Menu's cont owns both the compact cell and its expanded ItemBox.
        let grid_left = if motion.page == "store" { 503. } else { 207. };
        if self.detail || self.base.translation.x >= grid_left - 400. {
            transform.translation.x += motion.slide();
        }
        transform
    }
}
/// Symbol 2346 frames 2-111: cont.item eases 0 -> 3 px down and back.
pub(super) fn gun_bob(seconds: f32) -> f32 {
    let period = 110. / 30.;
    1.5 * (1. - (seconds / period * std::f32::consts::TAU).cos())
}
pub(super) fn animate(
    ui: &mut OriginalUi,
    parts: &mut Query<(&ItemVisual, &mut Transform), Without<progression_ui::AnimatedValue>>,
) {
    for (part, mut transform) in parts {
        *transform = part.transform(&ui.inventory_motion);
    }
    for &(index, rect, detail) in &ui.inventory_motion.hits {
        if let Some(hit) = ui.hits.get_mut(index) {
            hit.rect = ui.inventory_motion.rect(rect, detail);
        }
    }
}
/// Pages whose grid ItemBoxes ease open each frame (ItemBox.EnterFrame).
/// heroesInv/workshopInv draw the same cards, so they need the same motion.
pub(super) fn has_item_motion(page: &str) -> bool {
    matches!(page, "inventory" | "store" | "heroesInv" | "workshopInv")
}
pub(super) fn page_size(page: &str) -> usize {
    if page == "store" { 12 } else { 24 }
}
fn rgb(value: u32) -> Color {
    color(
        ((value >> 16) & 255) as f32 / 255.,
        ((value >> 8) & 255) as f32 / 255.,
        (value & 255) as f32 / 255.,
    )
}
fn contains(rect: [f32; 4], pointer: Vec2) -> bool {
    pointer.x >= rect[0]
        && pointer.x <= rect[0] + rect[2]
        && pointer.y >= rect[1]
        && pointer.y <= rect[1] + rect[3]
}
fn grid_rect(page: &str, index: usize) -> [f32; 4] {
    let columns = if page == "store" { 2 } else { GRID_COLUMNS };
    [
        if page == "store" { 503. } else { 207. } + (index % columns) as f32 * 146.65,
        63.1 + (index / columns) as f32 * 83.45,
        142.95654,
        79.65243,
    ]
}
fn panel_rect(slot: [f32; 4], store: bool) -> [f32; 4] {
    let width = 238.;
    let height = 218.;
    [
        (slot[0] + slot[2] * 0.5 - width * 0.5)
            .clamp(if store { 260. } else { 205. }, 798. - width),
        (slot[1] + slot[3] * 0.5 - 92.).clamp(60., 565. - height - 47.),
        width,
        height,
    ]
}
/// Store/Inventory hover card: beside the grid so no offer is hidden under
/// it (left of the store grid over the slot machine, over the category list
/// in the inventory), vertically level with the hovered cell.
fn hover_panel_rect(slot: [f32; 4], store: bool) -> [f32; 4] {
    // Inventory: the category column (x 0..205) holds a narrower card.
    let (width, height) = (if store { 238. } else { 202. }, 218.);
    let x = if store {
        grid_rect("store", 0)[0] - 6. - width
    } else {
        2.
    };
    let y = (slot[1] + slot[3] * 0.5 - height * 0.5).clamp(60., 565. - height - 47.);
    [x, y, width, height]
}
fn card_capture_rect(slot: [f32; 4], store: bool) -> [f32; 4] {
    let mut rect = panel_rect(slot, store);
    rect[3] += 47.;
    rect
}
#[cfg(test)]
fn keep_selected_card(slot: [f32; 4], store: bool, pointer: Vec2, inside: bool) -> bool {
    inside && contains(card_capture_rect(slot, store), pointer)
}

// ---------------------------------------------------------------- sidebar data

/// Menu.as category buttons: (weapon type, label, source y).
const CATEGORIES: [(u8, &str, f32); 13] = [
    (3, "Rifles", 83.7),
    (4, "Duals", 108.6),
    (5, "Snipers", 133.5),
    (6, "Shotguns", 158.4),
    (7, "Machine Guns", 183.3),
    (8, "Explosives", 208.2),
    (9, "Elementals", 233.1),
    (10, "Experimentals", 258.),
    (0, "Pistols", 314.8),
    (1, "SMGs", 339.6),
    (2, "Blades", 364.3),
    (11, "Attachments", 418.6),
    (12, "Equipment", 443.5),
];
const ALL_RECT: [f32; 4] = [0., 477., 194., 21.];
const UNEQUIP_RECT: [f32; 4] = [0., 489., 194., 24.];
fn category_hit(y: f32) -> [f32; 4] {
    [0., y - 1.5, 194., 24.]
}
fn has_sidebar(page: &str) -> bool {
    matches!(page, "inventory" | "workshopInv" | "heroesInv")
}
/// 0..13 = category rows, 13 = "all", 14 = unequip.
fn sidebar_hover(page: &str, pointer: Vec2, inside: bool) -> Option<usize> {
    if !inside || !has_sidebar(page) {
        return None;
    }
    CATEGORIES
        .iter()
        .position(|&(_, _, y)| contains(category_hit(y), pointer))
        .or_else(|| (page != "heroesInv" && contains(ALL_RECT, pointer)).then_some(13))
        .or_else(|| (page == "heroesInv" && contains(UNEQUIP_RECT, pointer)).then_some(14))
}
fn class_name(id: &str) -> &'static str {
    match id {
        "eng" => "Engineer",
        "jug" => "Juggernaut",
        "med" => "Medic",
        "gun" => "Gunslinger",
        "eli" => "Elite",
        "mer" => "Mercenary",
        "sni" => "Sniper",
        "nin" => "Ninja",
        _ => "Hero",
    }
}
/// Tooltip text for a category, derived from `class_weapon_types`.
fn category_help(kind: u8, count: usize) -> String {
    let usage = if kind >= 11 {
        if kind == 11 {
            "Weapon mod: fits the attachment slot of any class.".to_string()
        } else {
            "Armor mod: fits the equipment slot of any class.".to_string()
        }
    } else {
        let secondary = kind <= 2;
        let classes: Vec<&str> = profile::CLASS_IDS
            .iter()
            .filter(|class| profile::class_weapon_types(class, secondary).contains(&kind))
            .map(|class| class_name(class))
            .collect();
        format!(
            "{} weapon for {}.",
            if secondary { "Secondary" } else { "Primary" },
            if classes.is_empty() {
                "no standard class".to_string()
            } else {
                classes.join(", ")
            }
        )
    };
    format!("{}\n{} in storage", ui_theme::wrap(&usage, 34), count)
}

pub(super) fn hover_signature(
    ui: &OriginalUi,
    profile: &profile::Profile,
    pointer: Vec2,
    inside: bool,
) -> String {
    let side = sidebar_hover(&ui.page, pointer, inside);
    if ui.page == "workshop" {
        return format!("{:?}", source::blueprint_hover(ui, pointer, inside));
    }
    if !has_item_motion(&ui.page) {
        return side.map(|s| format!("side{s}")).unwrap_or_default();
    }
    let size = page_size(&ui.page);
    let mut hovered = None;
    let mut captured = false;
    for (index, listing) in listings(ui, profile)
        .iter()
        .copied()
        .skip(ui.item_page * size)
        .take(size)
        .enumerate()
    {
        let rect = grid_rect(&ui.page, index);
        if inside && contains(ui.inventory_motion.rect(rect, false), pointer) {
            hovered = Some(index);
        }
        let selected = match listing {
            Listing::Gun(item) => ui.selected_item == Some(item.id),
            Listing::Attachment(item) => ui.selected_attachment == Some(item.id),
        };
        captured |= selected
            && inside
            && contains(
                ui.inventory_motion
                    .rect(card_capture_rect(rect, ui.page == "store"), true),
                pointer,
            );
    }
    format!("{hovered:?}:{captured}:{side:?}")
}

// ------------------------------------------------- motion-aware draw helpers

fn plate(commands: &mut Commands, rect: [f32; 4], tint: Color, z: f32) {
    commands.spawn((
        Sprite::from_color(tint, Vec2::new(rect[2].max(0.), rect[3].max(0.))),
        xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
        ItemVisual::new(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
        OriginalUiArt,
    ));
}
/// Outline that moves with the card it belongs to.
fn frame(commands: &mut Commands, rect: [f32; 4], tint: Color, width: f32, z: f32) {
    let [x, y, w, h] = rect;
    plate(commands, [x, y, w, width], tint, z);
    plate(commands, [x, y + h - width, w, width], tint, z);
    plate(commands, [x, y, width, h], tint, z);
    plate(commands, [x + w - width, y, width, h], tint, z);
}
fn picture(commands: &mut Commands, image: &Handle<Image>, rect: [f32; 4], z: f32) {
    picture_tinted(commands, image, rect, Color::WHITE, z);
}
fn picture_tinted(
    commands: &mut Commands,
    image: &Handle<Image>,
    rect: [f32; 4],
    tint: Color,
    z: f32,
) {
    commands.spawn((
        Sprite {
            image: image.clone(),
            color: tint,
            custom_size: Some(Vec2::new(rect[2], rect[3])),
            ..default()
        },
        xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
        ItemVisual::new(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
        OriginalUiArt,
    ));
}
fn text(
    commands: &mut Commands,
    font: &Handle<Font>,
    value: impl Into<String>,
    x: f32,
    y: f32,
    size: f32,
    tint: Color,
    anchor: Anchor,
    z: f32,
) {
    commands.spawn((
        Text2d::new(value),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size.max(ts::SMALL)),
            ..default()
        },
        TextColor(tint),
        anchor,
        xy(x, y, z),
        ItemVisual::new(x, y, z),
        OriginalUiArt,
    ));
}
/// Text vertically centred in `rect`, moving with its card.
fn put(
    commands: &mut Commands,
    font: &Handle<Font>,
    value: impl Into<String>,
    rect: [f32; 4],
    size: f32,
    tint: Color,
    align: Align,
    z: f32,
) {
    let (x, anchor) = match align {
        Align::Left => (rect[0], Anchor::CENTER_LEFT),
        Align::Center => (rect[0] + rect[2] * 0.5, Anchor::CENTER),
        Align::Right => (rect[0] + rect[2], Anchor::CENTER_RIGHT),
    };
    text(
        commands,
        font,
        value,
        x,
        rect[1] + rect[3] * 0.5,
        size,
        tint,
        anchor,
        z,
    );
}
fn fit(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.to_string()
    } else {
        format!(
            "{}..",
            value
                .chars()
                .take(max.saturating_sub(2))
                .collect::<String>()
                .trim_end()
        )
    }
}
fn stars(ui: &OriginalUi, commands: &mut Commands, count: u32, rect: [f32; 4], z: f32) {
    if count == 0 {
        return;
    }
    if let Some(image) = ui.images.get(&format!("item_stars_{}", count.min(5))) {
        // Source star strip, tinted toward the shared amber.
        picture_tinted(commands, image, rect, Color::srgb(1.0, 0.86, 0.62), z);
    } else {
        for i in 0..count.min(5) {
            let s = rect[3] * 0.7;
            plate(
                commands,
                [
                    rect[0] + rect[2] - (i + 1) as f32 * (s + 3.),
                    rect[1] + rect[3] * 0.15,
                    s,
                    s,
                ],
                palette::AMBER,
                z,
            );
        }
    }
}

/// One star of the source strip: stars_1 (54 x 13 source units) holds its
/// star at the right end (x 42.7..52.7, y 2..11.3), so place the strip so
/// that star covers `rect`.
fn single_star(ui: &OriginalUi, commands: &mut Commands, rect: [f32; 4], z: f32) {
    let k = rect[3] / 9.3;
    stars(
        ui,
        commands,
        1,
        [rect[0] - 42.7 * k, rect[1] - 2. * k, 54. * k, 13. * k],
        z,
    );
}
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Primary,
    Secondary,
    Danger,
}
/// Card/menu button. `look` sets the visual weight; `hit` controls whether
/// the click target is registered (kept separate so a greyed button can
/// still reach the store's own "not enough funds" notice).
fn button(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    rect: [f32; 4],
    value: impl Into<String>,
    action: Action,
    look: Look,
    active: bool,
    hit: bool,
    z: f32,
) {
    let (fill, edge, ink) = if !active {
        (
            Color::srgba(0.14, 0.14, 0.14, 0.95),
            palette::BORDER.with_alpha(0.6),
            palette::DISABLED,
        )
    } else {
        match look {
            Look::Primary => (
                Color::srgba(0.3, 0.25, 0.06, 0.97),
                palette::ACCENT,
                palette::TEXT,
            ),
            Look::Secondary => (
                Color::srgba(0.22, 0.22, 0.22, 0.97),
                palette::BORDER,
                palette::TEXT,
            ),
            Look::Danger => (
                Color::srgba(0.17, 0.05, 0.06, 0.98),
                palette::DANGER.with_alpha(0.8),
                palette::DANGER,
            ),
        }
    };
    let value: String = value.into();
    // Shrink long labels to fit, never below the shared minimum size.
    let base = if rect[3] >= 22. {
        ts::BODY
    } else {
        ts::SMALL + 0.5
    };
    let size = base
        .min((rect[2] - 10.) / (value.chars().count().max(1) as f32 * 0.8))
        .max(ts::SMALL);
    plate(commands, rect, fill, z);
    frame(commands, rect, edge, 1., z + 0.05);
    put(
        commands,
        &ui.font_medium,
        value,
        rect,
        size,
        ink,
        Align::Center,
        z + 0.1,
    );
    if hit {
        ui.hits.push(Hit { rect, action });
    }
}
/// Neutral button: the click target exists only while enabled.
fn control(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    rect: [f32; 4],
    value: impl Into<String>,
    action: Action,
    enabled: bool,
    z: f32,
) {
    button(
        ui,
        commands,
        rect,
        value,
        action,
        Look::Secondary,
        enabled,
        enabled,
        z,
    );
}
#[derive(Clone, Copy)]
enum Listing<'a> {
    Gun(&'a profile::WeaponItem),
    Attachment(&'a profile::AttachmentItem),
}
impl Listing<'_> {
    fn id(self) -> u64 {
        match self {
            Self::Gun(item) => item.id,
            Self::Attachment(item) => item.id,
        }
    }
}
fn listings<'a>(ui: &OriginalUi, profile: &'a profile::Profile) -> Vec<Listing<'a>> {
    let store = ui.page == "store";
    let mut result = Vec::new();
    if !matches!(ui.category, Some(11 | 12)) || store {
        let guns = if store {
            &profile.shop
        } else {
            &profile.inventory
        };
        result.extend(
            guns.iter()
                // SD.items only holds unequipped guns (Menu.as:2300-2303).
                .filter(|gun| {
                    store
                        || !profile.heroes.iter().any(|h| {
                            h.primary_item == Some(gun.id) || h.secondary_item == Some(gun.id)
                        })
                })
                .filter(|gun| {
                    store
                        || ui.category.is_none_or(|kind| {
                            profile::weapon_definition(&gun.weapon_id)
                                .is_some_and(|definition| definition.weapon_type == kind)
                        })
                })
                .map(Listing::Gun),
        );
    }
    if store || matches!(ui.category, Some(11 | 12)) {
        let armor = ui.category == Some(12);
        let mods = if store {
            &profile.attachment_shop
        } else {
            &profile.attachments
        };
        result.extend(
            mods.iter()
                .filter(|item| store || item.is_armor() == armor)
                .filter(|item| {
                    store
                        || !profile
                            .heroes
                            .iter()
                            .any(|h| h.weapon_mod == Some(item.id) || h.armor_mod == Some(item.id))
                })
                .map(Listing::Attachment),
        );
    }
    if store {
        result.sort_by_key(|listing| listing.id());
    }
    result
}
fn category_count(profile: &profile::Profile, kind: u8) -> usize {
    if kind <= 10 {
        return profile.stored_of_type(kind);
    }
    profile
        .attachments
        .iter()
        .filter(|item| item.is_armor() == (kind == 12))
        .filter(|item| {
            !profile
                .heroes
                .iter()
                .any(|h| h.weapon_mod == Some(item.id) || h.armor_mod == Some(item.id))
        })
        .count()
}
/// A source category glyph (`gun0`..`gun13`) letterboxed into `rect` from
/// `badge_geometry` and tinted like the row's text.
// ui.json icons gun0..gun13 (symbol 2034); Menu.as:1157/1168 pick the frame.
const ITEM_BG_DENSITY: f32 = 3.;
/// ItemBox (symbol2380) shows `bg` at alpha 0.2 on idle frames and 0.9 once
/// opened (open ramp 0.45-0.87, close 0.31-0.23). Flash blends in sRGB and
/// Bevy in linear light, so these are the linear alphas that give the same
/// look over the dark menu (fitted across every bg colour).
const IDLE_BG_ALPHA: f32 = 0.07;
pub(super) const OPEN_BG_ALPHA: f32 = 0.84;
/// ItemBox.bg frame for a weapon: InitGun `bg.gotoAndStop(rarity + 1)`.
pub(super) fn gun_background(rarity: u8) -> String {
    format!("item_bg_{}", rarity.min(5))
}
/// ItemBox.bg frame for a perk: InitPerk `type + 10`, armor boxes frame 20.
pub(super) fn mod_background(item: &profile::AttachmentItem) -> String {
    match item.definition() {
        Some(def) if def.armor => "item_bg_f20".into(),
        Some(def) => format!("item_bg_f{}", def.kind as u32 + 10),
        None => "item_bg_f20".into(),
    }
}
/// ItemBox.InitItem txt_level: #ff6600 ("Can't Equip") when the picking
/// hero's level is below the gun's, otherwise #ffcc00.
pub(super) fn level_tint(hero_level: Option<u32>, required: u32) -> Color {
    if hero_level.is_some_and(|level| level < required) {
        rgb(0xff6600)
    } else {
        rgb(0xffcc00)
    }
}
/// Source cell art scaled to cover `rect`, cropped about its centre.
pub(super) fn item_background(
    ui: &OriginalUi,
    commands: &mut Commands,
    key: &str,
    rect: [f32; 4],
    alpha: f32,
    z: f32,
) -> bool {
    let (Some(image), Some(&[cx, cy, cw, ch])) = (ui.images.get(key), ui.item_backgrounds.get(key))
    else {
        return false;
    };
    let aspect = rect[2] / rect[3];
    let (w, h) = if cw / ch > aspect {
        (ch * aspect, ch)
    } else {
        (cw, cw / aspect)
    };
    let (x, y) = (cx + (cw - w) * 0.5, cy + (ch - h) * 0.5);
    let d = ITEM_BG_DENSITY;
    commands.spawn((
        Sprite {
            image: image.clone(),
            color: Color::WHITE.with_alpha(alpha),
            rect: Some(Rect::new(x * d, y * d, (x + w) * d, (y + h) * d)),
            custom_size: Some(Vec2::new(rect[2], rect[3])),
            ..default()
        },
        xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
        ItemVisual::new(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
        OriginalUiArt,
    ));
    true
}
/// Text with a one-pixel black outline (like the source's black GlowFilter on
/// item labels), readable on every ItemBox.bg colour from white to maroon.
/// The card shown inside a GetItem buy/sell prompt (Menu.as store/inventory
/// box click). Drawn on the modal layer so the grid motion leaves it alone.
/// GetItem `get`: the acquired gun's full ItemBox (stats, stars, sell value).
pub(super) fn reward_card(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    item: &profile::WeaponItem,
    rect: [f32; 4],
) {
    let _ = rect;
    itembox_ui::draw(
        ui,
        commands,
        "reward",
        itembox_ui::Item::Gun(item.clone()),
        1,
        [1.1999969, 0., 0., 1.1999969, 395.5, 338.6],
        [0., 0.],
        None,
        true,
        false,
        false,
        None,
        None,
        Some(121.2),
    );
}
pub(super) fn prompt_card(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    profile: &profile::Profile,
    action: &Action,
    rect: [f32; 4],
) -> bool {
    let _ = rect;
    let buy = matches!(action, Action::Buy | Action::BuyAttachment);
    let item = match action {
        Action::Buy | Action::Sell => {
            let list = if buy {
                &profile.shop
            } else {
                &profile.inventory
            };
            ui.selected_item
                .and_then(|id| list.iter().find(|a| a.id == id))
                .cloned()
                .map(itembox_ui::Item::Gun)
        }
        Action::BuyAttachment | Action::SellAttachment => {
            let list = if buy {
                &profile.attachment_shop
            } else {
                &profile.attachments
            };
            ui.selected_attachment
                .and_then(|id| list.iter().find(|a| a.id == id))
                .map(|a| itembox_ui::Item::Perk {
                    id: a.perk_id.clone(),
                    armor: a.is_armor(),
                    price: Some(if buy { a.price() } else { a.sell_price() }),
                })
        }
        _ => None,
    };
    if let Some(item) = item {
        let kind = if matches!(item, itembox_ui::Item::Gun(_)) {
            1
        } else {
            3
        };
        itembox_ui::draw(
            ui,
            commands,
            "prompt",
            item,
            kind,
            [1.1999969, 0., 0., 1.1999969, 395.5, 338.6],
            [0., 0.],
            None,
            true,
            false,
            buy,
            None,
            None,
            Some(121.2),
        );
        true
    } else {
        false
    }
}

pub(super) fn wrap(value: &str, max: usize) -> Vec<String> {
    let mut result = vec![String::new()];
    for word in value.split_whitespace() {
        if result.last().unwrap().len() + word.len() + 1 > max && !result.last().unwrap().is_empty()
        {
            result.push(String::new());
        }
        let line = result.last_mut().unwrap();
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    result
}
pub(super) fn draw(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    profile: &profile::Profile,
    _menu: &Frontend,
    pointer: Vec2,
    pointer_inside: bool,
) {
    ui.inventory_motion.hits.clear();
    ui.inventory_motion.credits = profile.credits;
    // ItemBox.heroLevel is only set while picking a hero's gun.
    ui.picker_level = (ui.page == "heroesInv")
        .then(|| profile.hero(profile.selected_hero).map(|hero| hero.level))
        .flatten();
    ui.picker_compare = (ui.page == "heroesInv")
        .then(|| profile.hero(profile.selected_hero))
        .flatten()
        .and_then(|hero| match ui.equip_slot {
            Some(0) => hero.primary_item,
            Some(1) => hero.secondary_item,
            _ => None,
        })
        .and_then(|id| profile.item(id))
        .cloned();
    if ui.page == "workshop" {
        source::workshop(ui, commands, profile, pointer, pointer_inside);
        return;
    }
    let store = ui.page == "store";
    if store {
        progression_ui::store_keeper(ui, commands);
    }
    if !store {
        source::sidebar(ui, commands, profile, pointer, pointer_inside);
    }
    // Grid backdrop: slides with the cells and hides the baked cell art.
    let entries = listings(ui, profile);
    let size = page_size(&ui.page);
    let pages = entries.len().div_ceil(size).max(1);
    ui.item_page = ui.item_page.min(pages - 1);
    for (index, listing) in entries
        .iter()
        .copied()
        .skip(ui.item_page * size)
        .take(size)
        .enumerate()
    {
        let rect = grid_rect(&ui.page, index);
        let open = ui
            .itembox_pointer
            .is_some_and(|p| contains(ui.inventory_motion.rect(rect, false), p));
        let (item, action, perk) = match listing {
            Listing::Gun(g) => (itembox_ui::Item::Gun(g.clone()), Action::Item(g.id), false),
            Listing::Attachment(a) => (
                itembox_ui::Item::Perk {
                    id: a.perk_id.clone(),
                    armor: a.is_armor(),
                    price: Some(if store { a.price() } else { a.sell_price() }),
                },
                Action::Attachment(a.id),
                true,
            ),
        };
        let key = format!("grid:{}:{}", perk, listing.id());
        let i = if store { index * 2 + index % 2 } else { index };
        let compare = ui.picker_compare.clone();
        itembox_ui::draw(
            ui,
            commands,
            &key,
            item,
            if perk { 3 } else { 1 },
            [
                1.,
                0.,
                0.,
                1.,
                rect[0] + rect[2] / 2.,
                rect[1] + rect[3] / 2.,
            ],
            itembox_ui::grid_delta(i, perk),
            None,
            open,
            false,
            store,
            ui.picker_level,
            compare.as_ref(),
            None,
        );
        let hit = ui.hits.len();
        ui.hits.push(Hit { rect, action });
        ui.inventory_motion.hits.push((hit, rect, false));
    }
    // Source inventory has 24 slots per category. The pager is only needed
    // for older migrated profiles that exceed that capacity.
    if pages > 1 {
        control(
            ui,
            commands,
            [4., 517., 88., 22.],
            "< PREV",
            Action::ItemPage(-1),
            true,
            112.,
        );
        control(
            ui,
            commands,
            [105., 517., 88., 22.],
            "NEXT >",
            Action::ItemPage(1),
            true,
            112.,
        );
    }
    ui.inventory_motion.card = None;
    // New entities must begin at the eased position on their first frame too.
    let motion = ui.inventory_motion.clone();
    for &(index, rect, detail) in &motion.hits {
        ui.hits[index].rect = motion.rect(rect, detail);
    }
    commands.queue(move |world: &mut bevy::prelude::World| {
        let mut parts = world.query::<(&ItemVisual, &mut Transform)>();
        for (part, mut transform) in parts.iter_mut(world) {
            *transform = part.transform(&motion);
        }
    });
    if store {
        slot_controls(ui, commands, profile);
    }
}

fn slot_text(
    ui: &OriginalUi,
    commands: &mut Commands,
    value: impl Into<String>,
    rect: [f32; 4],
    size: f32,
    tint: Color,
) {
    ui.typed_text(commands, value, rect, &ui.font_black, size, tint, 0, 504.);
}
/// SlotMachine.setText picks one of these when funds cover a spin. The source
/// rolls on every visit; keying on the day keeps it steady across redraws.
const SLOT_PITCHES: [&str; 7] = [
    "Test\nyour\nluck!",
    "Spin\nto\nwin!",
    "Give\nit a\nwhirl!",
    "Spin\nit to\nwin it!",
    "Just\ndo\nit!",
    "You\ncould\nwin!",
    "A\nwinner\nis you!",
];
fn slot_pitch(day: u64) -> &'static str {
    SLOT_PITCHES[(day % SLOT_PITCHES.len() as u64) as usize]
}
fn slot_controls(ui: &mut OriginalUi, commands: &mut Commands, profile: &profile::Profile) {
    let price = profile::slot_spin_price(profile.highest_level());
    if profile.slot_spin.is_none() && profile.slot_prize.is_none() {
        let affordable = profile.credits >= price;
        ui.field(
            commands,
            "txt_slotPrice",
            [66.6, 296.45, 178.2, 26.44],
            format!("${price}"),
            20.,
            rgb(GOLD),
        );
        ui.field(
            commands,
            "txt_slotDesc",
            [66.6, 217.4, 178.2, 72.31],
            if affordable {
                slot_pitch(profile.day)
            } else {
                "Can not\nafford!"
            },
            20.,
            rgb(if affordable { GOLD } else { 0xff9900 }),
        );
        if affordable {
            ui.source_hit("bt_slots", [72.34, 208.8, 172.5, 121.51], Action::SpinSlots);
        }
        return;
    }
    // Menu.MouseDown blocks its normal controls while SlotMachine/GetItem is
    // visible. Clearing their hit targets also prevents navigation mid-spin.
    ui.hits.clear();
    ui.inventory_motion.hits.clear();
    ui.inventory_motion.card = None;
    ui.plate_at(
        commands,
        [0., 30., 800., 570.],
        Color::BLACK.with_alpha(0.88),
        500.,
    );
    if let Some(spin) = &profile.slot_spin {
        let tick = ui.slot_elapsed_ticks;
        let extended = matches!(
            spin.outcome,
            Some(profile::SlotSymbol::Sfh | profile::SlotSymbol::Feast)
        );
        let frame = if tick < 40 || spin.outcome.is_none() {
            1
        } else {
            (tick - 40 + 1).min(if extended { 20 } else { 12 })
        };
        let machine_key = if frame == 1 {
            "slot_machine".into()
        } else {
            format!("slot_machine_{frame}")
        };
        if let Some(image) = ui.images.get(&machine_key) {
            ui.image(commands, image, [0., 0., 800., 600.], 501.);
        } else {
            ui.plate_at(
                commands,
                [155., 148., 490., 281.],
                color(0.12, 0.14, 0.15),
                501.,
            );
        }
        let screen = ui.screens.get(&machine_key);
        for reel in 0..3 {
            let stop = [30, 35, 40][reel];
            let stopped = tick >= stop;
            let symbol = spin.reels[reel];
            let origin_x = [144.8, 393.9, 651.15][reel];
            if !stopped {
                let entry = (spin.id as usize + reel * 3) % 11 + 1;
                let reel_frame = if tick < 3 {
                    tick + 2
                } else {
                    5 + (tick - 3 + entry as u32) % 12
                };
                if let Some(image) = ui.images.get(&format!("slot_reel_{reel_frame}")) {
                    ui.image(
                        commands,
                        image,
                        [origin_x - 117., 185.3, 243., 188.35],
                        503.,
                    );
                    continue;
                }
            }
            let bounce = if stopped {
                screen
                    .and_then(|s| s.class_text.get("reel_end_offsets"))
                    .and_then(|values| values.get((tick - stop).min(7) as usize))
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(2.8) as f32
                    - 2.8
            } else {
                0.
            };
            let node_name = format!("slot{}.icon", reel + 1);
            let mut rect = screen
                .and_then(|s| s.nodes.iter().find(|node| node.name == node_name))
                .map(|node| [node.x, node.y, node.width, node.height])
                .unwrap_or([origin_x - 89.15, 186.3, 194., 176.]);
            rect[1] += bounce;
            if let Some(image) = ui
                .images
                .get(&format!("slot_icon_{}", symbol.source_label()))
            {
                ui.image(commands, image, rect, 503.);
            } else {
                ui.plate_at(commands, rect, color(0.7, 0.72, 0.7), 502.);
                slot_text(
                    ui,
                    commands,
                    symbol.source_label().to_uppercase(),
                    rect,
                    19.,
                    if stopped {
                        rgb(0x202020)
                    } else {
                        rgb(0x666666)
                    },
                );
            }
        }
        if tick >= 40 && spin.outcome.is_some() {
            let rect = screen
                .and_then(|s| s.nodes.iter().find(|node| node.name == "txt_result"))
                .map(|node| [node.x, node.y, node.width, node.height])
                .unwrap_or([0., 382.9, 795., 116.9]);
            let alpha = screen
                .and_then(|s| s.class_text.get("slot_alpha"))
                .and_then(|values| values.get("txt_result"))
                .and_then(serde_json::Value::as_f64)
                .unwrap_or(1.) as f32;
            slot_text(
                ui,
                commands,
                spin.result_text(tick),
                rect,
                94.,
                Color::WHITE.with_alpha(alpha),
            );
            let extra = match spin.outcome {
                Some(profile::SlotSymbol::Sfh) => "Now THAT is a weapon!",
                Some(profile::SlotSymbol::Feast) => "All Heroes healed by 1 day!",
                _ => "",
            };
            let rect = screen
                .and_then(|s| s.nodes.iter().find(|node| node.name == "txt_extra"))
                .map(|node| [node.x, node.y, node.width, node.height])
                .unwrap_or([0., 487.9, 795., 46.05]);
            let alpha = screen
                .and_then(|s| s.class_text.get("slot_alpha"))
                .and_then(|values| values.get("txt_extra"))
                .and_then(serde_json::Value::as_f64)
                .unwrap_or(1.) as f32;
            slot_text(
                ui,
                commands,
                extra,
                rect,
                35.,
                Color::WHITE.with_alpha(alpha),
            );
        }
    } else if let Some(prize) = &profile.slot_prize {
        let can_take = profile.can_take_slot_prize();
        let key = if ui.slot_sell_pending {
            "slot_prize_sell"
        } else if !prize.can_take() {
            "slot_prize_junk"
        } else if !can_take {
            "slot_prize_full"
        } else {
            "slot_prize_get"
        };
        if let Some(image) = ui.images.get(key) {
            ui.image(commands, image, [0., 0., 800., 600.], 501.);
        }
        let node_rect = |name: &str, fallback: [f32; 4]| {
            ui.screens
                .get(key)
                .and_then(|screen| screen.nodes.iter().find(|node| node.name == name))
                .map_or(fallback, |node| [node.x, node.y, node.width, node.height])
        };
        let title_rect = node_rect("txt_title", [4., 137.75, 790.95, 54.45]);
        let take_rect = node_rect("bt_take", [285.56, 448.35, 108.24, 37.]);
        let sell_rect = node_rect("bt_sell", [396.61, 448.35, 108.24, 37.]);
        let yes_rect = node_rect("bt_sellYes", take_rect);
        let no_rect = node_rect("bt_sellNo", sell_rect);
        let kind = match prize {
            profile::SlotPrize::Weapon(item) => [
                "Pistol",
                "SMG",
                "Blade",
                "Rifle",
                "Dual",
                "Sniper",
                "Shotgun",
                "Machine Gun",
                "Explosive",
                "Elemental",
                "Experimental",
            ][profile::weapon_definition(&item.weapon_id)
                .map_or(0, |definition| definition.weapon_type.min(10)) as usize],
            profile::SlotPrize::Attachment(item) => {
                if item.is_armor() {
                    "Equipment"
                } else {
                    "Attachment"
                }
            }
            profile::SlotPrize::Junk(_) => "Poop",
        };
        let title = if ui.slot_sell_pending {
            format!("Sell {kind} for ${}?", prize.sell_price())
        } else {
            format!("{kind} Acquired!")
        };
        slot_text(ui, commands, title, title_rect, 40., Color::WHITE);
        match prize {
            profile::SlotPrize::Weapon(item) => itembox_ui::draw(
                ui,
                commands,
                "slot",
                itembox_ui::Item::Gun(item.clone()),
                1,
                [1.1999969, 0., 0., 1.1999969, 395.5, 338.6],
                [0., 0.],
                None,
                true,
                false,
                false,
                None,
                None,
                Some(510.),
            ),
            profile::SlotPrize::Attachment(item) => itembox_ui::draw(
                ui,
                commands,
                "slot",
                itembox_ui::Item::Perk {
                    id: item.perk_id.clone(),
                    armor: item.is_armor(),
                    price: Some(item.sell_price()),
                },
                3,
                [1.1999969, 0., 0., 1.1999969, 395.5, 338.6],
                [0., 0.],
                None,
                true,
                false,
                false,
                None,
                None,
                Some(510.),
            ),
            profile::SlotPrize::Junk(item) => {
                if let Some(image) = ui.perk_icons.get(&item.perk_id) {
                    ui.image(commands, image, [355., 245., 80., 80.], 503.);
                }
                slot_text(
                    ui,
                    commands,
                    &item.name,
                    [240., 330., 320., 35.],
                    22.,
                    rgb(GOLD),
                );
                for (line, value) in wrap(&item.description, 40).iter().enumerate() {
                    slot_text(
                        ui,
                        commands,
                        value,
                        [220., 367. + line as f32 * 18., 360., 18.],
                        14.,
                        Color::WHITE,
                    );
                }
            }
        }
        // The card body must not expose the normal inventory equip/select flow.
        ui.hits.clear();
        if ui.slot_sell_pending {
            ui.hits.push(Hit {
                rect: yes_rect,
                action: Action::ClaimSlotPrize(true),
            });
            ui.hits.push(Hit {
                rect: no_rect,
                action: Action::SlotSellCancel,
            });
        } else {
            if can_take {
                ui.hits.push(Hit {
                    rect: take_rect,
                    action: Action::ClaimSlotPrize(false),
                });
            }
            ui.hits.push(Hit {
                rect: sell_rect,
                action: Action::SlotSellPrompt,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slot_prize_uses_source_modal_hits_and_keeps_its_card_outside_store_slide() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        {
            let mut save = app.world_mut().resource_mut::<SaveGame>();
            save.0.profile.slot_prize =
                Some(profile::SlotPrize::Weapon(save.0.profile.shop[0].clone()));
        }
        {
            let mut ui = app.world_mut().resource_mut::<OriginalUi>();
            ui.page = "store".into();
            ui.inventory_motion.tick("store", 0.);
        }
        let render = app.world_mut().register_system(super::super::render);
        app.world_mut().run_system(render).unwrap();
        let ui = app.world().resource::<OriginalUi>();
        assert_eq!(ui.hits.len(), 2);
        assert!(
            ui.hits
                .iter()
                .any(|hit| matches!(hit.action, Action::ClaimSlotPrize(false)))
        );
        assert!(
            ui.hits
                .iter()
                .any(|hit| matches!(hit.action, Action::SlotSellPrompt))
        );
        assert!(ui.inventory_motion.hits.is_empty());
        let source = ui.screens["slot_prize_get"]
            .nodes
            .iter()
            .find(|node| node.name == "bt_take")
            .unwrap();
        let actual = ui
            .hits
            .iter()
            .find(|hit| matches!(hit.action, Action::ClaimSlotPrize(false)))
            .unwrap();
        assert_eq!(
            actual.rect,
            [source.x, source.y, source.width, source.height]
        );
        let mut query = app.world_mut().query::<(&ItemVisual, &Transform)>();
        let cards: Vec<_> = query
            .iter(app.world())
            .filter(|(part, _)| part.base.translation.z >= 500.)
            .collect();
        assert!(!cards.is_empty());
        for (part, transform) in cards {
            assert_eq!(*transform, part.base);
        }
        {
            let mut ui = app.world_mut().resource_mut::<OriginalUi>();
            ui.slot_sell_pending = true;
            ui.dirty = true;
        }
        app.world_mut().run_system(render).unwrap();
        let ui = app.world().resource::<OriginalUi>();
        assert_eq!(ui.hits.len(), 2);
        assert!(ui.hits.iter().all(|hit| matches!(
            hit.action,
            Action::ClaimSlotPrize(true) | Action::SlotSellCancel
        )));
    }
    #[test]
    fn moving_inventory_cells_keep_their_entities_and_click_targets_together() {
        fn step(
            mut ui: ResMut<OriginalUi>,
            mut parts: Query<(&ItemVisual, &mut Transform), Without<progression_ui::AnimatedValue>>,
        ) {
            animate(&mut ui, &mut parts);
        }
        for page in ["inventory", "store"] {
            let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
            {
                let mut save = app.world_mut().resource_mut::<SaveGame>();
                let item = save.0.profile.shop[0].clone();
                save.0.profile.inventory.push(item);
            }
            {
                let mut ui = app.world_mut().resource_mut::<OriginalUi>();
                ui.page = page.into();
                ui.category = None;
                ui.inventory_motion.tick(page, 0.);
            }
            let render = app.world_mut().register_system(super::super::render);
            app.world_mut().run_system(render).unwrap();
            let mut query = app.world_mut().query::<(Entity, &ItemVisual, &Transform)>();
            let before: Vec<_> = query.iter(app.world()).map(|(e, _, t)| (e, *t)).collect();
            assert!(!before.is_empty());
            let (index, rect, _) = app.world().resource::<OriginalUi>().inventory_motion.hits[0];
            let start = app.world().resource::<OriginalUi>().hits[index].rect;
            app.world_mut()
                .resource_mut::<OriginalUi>()
                .inventory_motion
                .tick(page, 0.1);
            let step = app.world_mut().register_system(step);
            app.world_mut().run_system(step).unwrap();
            let ui = app.world().resource::<OriginalUi>();
            let moved = ui.hits[index].rect;
            assert!(moved[0] < start[0]);
            assert_eq!(moved, ui.inventory_motion.rect(rect, false));
            assert!(contains(moved, Vec2::new(moved[0] + 10., moved[1] + 10.)));
            for (entity, old) in before {
                let (_, visual, current) = query.get(app.world(), entity).unwrap();
                assert_eq!(*current, visual.transform(&ui.inventory_motion));
                if visual.base.translation.x >= if page == "store" { 103. } else { -193. } {
                    assert!(current.translation.x < old.translation.x);
                }
            }
        }
    }
    #[test]
    fn hero_picker_cards_grow_to_the_opened_itembox_like_the_store() {
        // Every page that draws grid ItemBoxes runs the per-frame easing;
        // without it the heroesInv card froze at its compact slot size.
        for page in ["inventory", "store", "heroesInv", "workshopInv"] {
            assert!(has_item_motion(page), "{page}");
        }
        assert!(!has_item_motion("heroes"));
        let mut motion = Motion::default();
        motion.tick("heroesInv", 0.);
        let slot = grid_rect("heroesInv", 1);
        let panel = panel_rect(slot, false);
        motion.open(7, slot, panel);
        let opening = motion.rect(panel, true);
        assert!((opening[2] - slot[2]).abs() < 0.01 && (opening[3] - slot[3]).abs() < 0.01);
        motion.tick("heroesInv", 1.);
        let opened = motion.rect(panel, true);
        assert!(
            (opened[2] - panel[2]).abs() < 0.01 && (opened[3] - panel[3]).abs() < 0.01,
            "{opened:?}"
        );
    }
    #[test]
    fn store_entry_and_item_opening_follow_source_frame_easing() {
        let mut motion = Motion::default();
        motion.tick("store", 0.);
        let grid = ItemVisual::new(575.4, 103., 108.);
        assert!(
            (grid.transform(&motion).translation.x - grid.base.translation.x - 302.).abs() < 0.01
        );
        motion.tick("store", 0.1);
        assert!(
            (grid.transform(&motion).translation.x
                - grid.base.translation.x
                - 302. * 0.7_f32.powi(3))
            .abs()
                < 0.01
        );
        let slot = grid_rect("store", 0);
        let panel = panel_rect(slot, true);
        motion.open(1, slot, panel);
        let detail = ItemVisual::new(panel[0] + panel[2] * 0.5, panel[1] + panel[3] * 0.5, 120.);
        let origin = detail.transform(&motion);
        assert!(
            (origin.translation.x - (slot[0] + slot[2] * 0.5 - 400. + motion.slide())).abs() < 0.01
        );
        assert!((origin.scale.x - slot[2] / panel[2]).abs() < 0.01);
        motion.tick("store", 1.);
        motion.open(1, slot, panel); // Redraw does not restart the tween.
        assert!((detail.transform(&motion).scale.x - 1.).abs() < 0.001);
    }
    #[test]
    fn source_inventory_grid_contains_twenty_four_non_overlapping_cells() {
        assert_eq!(page_size("inventory"), 24);
        for index in 0..24 {
            let rect = grid_rect("inventory", index);
            assert!(rect[0] >= 207. && rect[0] + rect[2] <= 794.);
            assert!(rect[1] >= 63. && rect[1] + rect[3] <= 565.);
            for other in 0..index {
                let b = grid_rect("inventory", other);
                assert!(
                    rect[0] >= b[0] + b[2]
                        || rect[0] + rect[2] <= b[0]
                        || rect[1] >= b[1] + b[3]
                        || rect[1] + rect[3] <= b[1]
                );
            }
        }
        assert!((grid_rect("inventory", 23)[1] - 480.35).abs() < 0.1);
    }
    #[test]
    fn grid_geometry_agrees_with_exported_source_hitboxes() {
        let catalog: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/derived/scripts/ui.json")).unwrap();
        for page in ["inventory", "store"] {
            let screen = catalog["screens"]
                .as_array()
                .unwrap()
                .iter()
                .find(|screen| screen["id"] == page)
                .unwrap();
            for index in 0..page_size(page) {
                let name = format!("cont.hitbox{index}");
                let node = screen["nodes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|node| node["name"] == name)
                    .unwrap();
                let rect = grid_rect(page, index);
                for (coordinate, value) in ["x", "y", "width", "height"].into_iter().zip(rect) {
                    assert!(
                        (node[coordinate].as_f64().unwrap() - value as f64).abs() < 0.16,
                        "{page} {name} {coordinate}"
                    );
                }
            }
        }
    }
    #[test]
    fn store_cells_use_the_source_itembox_bg_frame_for_every_offer() {
        // ItemBox.as: InitGun bg rarity+1; InitPerk type+10; armorPerk + armorname frame 20.
        let source = include_str!("../../../SFH3_datas/scripts/ItemBox.as");
        for line in [
            "this.bg.gotoAndStop(gunInfo.rarity + 1);",
            "this.bg.gotoAndStop(20);",
            "this.bg.gotoAndStop(this.perkInfo.type + 10);",
        ] {
            assert!(source.contains(line), "{line}");
        }
        let variants: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/derived/scripts/weapon_variants.json"
        ))
        .unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let check = |record: &serde_json::Value| {
            let content: [f32; 4] = serde_json::from_value(record["content"].clone()).unwrap();
            let width = record["width"].as_f64().unwrap() as f32;
            let height = record["height"].as_f64().unwrap() as f32;
            assert!(content[2] > 100. && content[3] > 100., "{record}");
            assert!(
                content[0] >= 0.
                    && content[0] + content[2] <= width
                    && content[1] + content[3] <= height
            );
            let (w, h) =
                image::image_dimensions(root.join(record["texture"].as_str().unwrap())).unwrap();
            assert_eq!(
                (w as f32, h as f32),
                (width * ITEM_BG_DENSITY, height * ITEM_BG_DENSITY)
            );
        };
        let rarities: Vec<_> = variants["backgrounds"].as_array().unwrap().iter().collect();
        assert_eq!(rarities.len(), 6);
        for (rarity, record) in rarities.iter().enumerate() {
            assert_eq!(
                gun_background(rarity as u8),
                format!("item_bg_{}", record["rarity"])
            );
            assert_eq!(record["source_frame"], rarity + 1);
            check(record);
        }
        let frames: std::collections::HashMap<String, &serde_json::Value> =
            variants["type_backgrounds"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| (format!("item_bg_f{}", r["frame"]), r))
                .collect();
        frames.values().for_each(|r| check(r));
        assert_eq!(frames["item_bg_f20"]["armor"], true);
        for def in profile::attachment_catalog() {
            let item = profile::AttachmentItem {
                id: 1,
                perk_id: def.id.clone(),
            };
            let key = mod_background(&item);
            assert!(
                frames.contains_key(&key),
                "{} ({key}) has a source bg frame",
                def.id
            );
            assert_eq!(key == "item_bg_f20", def.armor, "{}", def.id);
        }
    }
    #[test]
    fn source_store_grid_has_two_columns_and_twelve_offers() {
        assert_eq!(page_size("store"), 12);
        assert_eq!(grid_rect("store", 0)[0], 503.);
        assert!((grid_rect("store", 1)[0] - 649.65).abs() < 0.1);
        assert!((grid_rect("store", 11)[1] - 480.35).abs() < 0.1);
    }
    #[test]
    fn expanded_cards_fit_above_the_footer_at_all_grid_edges() {
        for page in ["inventory", "store"] {
            for index in 0..page_size(page) {
                let card = panel_rect(grid_rect(page, index), page == "store");
                assert!(card[0] >= 205. && card[0] + card[2] <= 798.);
                assert!(card[1] >= 60. && card[1] + card[3] + 47. <= 565.);
            }
        }
    }
    #[test]
    fn store_and_inventory_hover_cards_leave_the_other_cells_visible() {
        let overlap = |a: [f32; 4], b: [f32; 4]| {
            (a[0] + a[2]).min(b[0] + b[2]) - a[0].max(b[0]) > 0.
                && (a[1] + a[3]).min(b[1] + b[3]) - a[1].max(b[1]) > 0.
        };
        for index in 0..page_size("store") {
            let card = hover_panel_rect(grid_rect("store", index), true);
            assert!(card[0] >= 0. && card[1] + card[3] + 47. <= 565.);
            assert!((0..page_size("store")).all(|cell| !overlap(card, grid_rect("store", cell))));
        }
        for index in 0..page_size("inventory") {
            let card = hover_panel_rect(grid_rect("inventory", index), false);
            assert!(
                (0..page_size("inventory"))
                    .all(|cell| !overlap(card, grid_rect("inventory", cell)))
            );
        }
    }
    #[test]
    fn selected_card_keeps_pointer_while_reaching_its_actions() {
        let slot = grid_rect("inventory", 0);
        let card = panel_rect(slot, false);
        let button = Vec2::new(card[0] + card[2] * 0.5, card[1] + card[3] + 12.);
        // The controls overlap a later grid row, but must keep their selected gun.
        assert!(contains(grid_rect("inventory", 8), button));
        assert!(keep_selected_card(slot, false, button, true));
        assert!(!keep_selected_card(slot, false, button, false));
        assert!(!keep_selected_card(slot, false, Vec2::new(790., 70.), true));
    }
    #[test]
    fn category_tooltips_name_the_classes_that_carry_each_type() {
        let duals = category_help(4, 2);
        assert!(
            duals.contains("Primary") && duals.contains("Gunslinger") && duals.contains("Ninja")
        );
        assert!(duals.ends_with("2 in storage"));
        assert!(category_help(0, 0).contains("Secondary"));
        assert!(category_help(12, 0).contains("any class"));
    }
    #[test]
    fn source_sidebar_keeps_categories_without_port_only_all_items_row() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        {
            let mut ui = app.world_mut().resource_mut::<OriginalUi>();
            ui.page = "inventory".into();
            ui.inventory_motion.tick("inventory", 0.);
        }
        let render = app.world_mut().register_system(super::super::render);
        app.world_mut().run_system(render).unwrap();
        let ui = app.world().resource::<OriginalUi>();
        for &(kind, _, y) in &CATEGORIES {
            assert_eq!(
                ui.hits.iter().any(|hit| hit.rect == category_hit(y)
                    && matches!(hit.action, Action::Category(Some(k)) if k == kind)),
                ui.category != Some(kind)
            );
        }
        assert!(
            !ui.hits
                .iter()
                .any(|hit| matches!(hit.action, Action::Category(None)))
        );
    }
    #[test]
    fn sidebar_category_icons_exist_in_exported_ui_art() {
        let catalog: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/derived/scripts/ui.json")).unwrap();
        let icons = catalog["icons"].as_array().unwrap();
        let (app, _) = crate::input_tests::fixture(Screen::Menu);
        let ui = app.world().resource::<OriginalUi>();
        for &(kind, _, _) in &CATEGORIES {
            let id = format!("gun{kind}");
            let icon = icons
                .iter()
                .find(|icon| icon["id"] == id.as_str())
                .unwrap_or_else(|| panic!("ui.json icons is missing {id}"));
            assert!(ui.badges.contains_key(&id), "badges is missing {id}");
            let density = icon["density"].as_f64().unwrap() as f32;
            let expected = [
                icon["width"].as_f64().unwrap() as f32 / density,
                icon["height"].as_f64().unwrap() as f32 / density,
            ];
            let (size, _) = ui.badge_geometry[&id];
            for (size, expected) in size.into_iter().zip(expected) {
                assert!((size - expected).abs() < 0.01, "{id} geometry");
            }
        }
        // The unequip row draws the source "no weapon" glyph (Menu.as:1168).
        assert!(icons.iter().any(|icon| icon["id"] == "gun13"));
        assert!(ui.badges.contains_key("gun13"));
    }
    #[test]
    fn sidebar_renders_every_category_glyph_between_row_and_label() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        {
            let mut ui = app.world_mut().resource_mut::<OriginalUi>();
            ui.page = "inventory".into();
            ui.inventory_motion.tick("inventory", 0.);
        }
        let render = app.world_mut().register_system(super::super::render);
        app.world_mut().run_system(render).unwrap();
        let expected: Vec<(String, Handle<Image>)> = {
            let ui = app.world().resource::<OriginalUi>();
            CATEGORIES
                .iter()
                .map(|&(kind, _, _)| {
                    let id = format!("gun{kind}");
                    let handle = ui.badges[&id].clone();
                    (id, handle)
                })
                .collect()
        };
        let world = app.world_mut();
        let mut query = world.query::<(&Sprite, &Transform)>();
        let drawn: Vec<(Handle<Image>, f32)> = query
            .iter(world)
            .map(|(sprite, transform)| (sprite.image.clone(), transform.translation.z))
            .collect();
        for (id, handle) in expected {
            // Source background105 < glyph106 < source field106.1.
            assert!(
                drawn
                    .iter()
                    .any(|(image, z)| *image == handle && (*z - 106.).abs() < 0.01),
                "sidebar is missing the {id} glyph"
            );
        }
    }
    #[test]
    fn description_wrapping_preserves_all_words() {
        let value = "Extremely Low Detection and greater accuracy while crouching";
        assert_eq!(wrap(value, 21).join(" "), value);
        assert!(wrap(value, 21).iter().all(|line| line.len() <= 21));
    }
}
