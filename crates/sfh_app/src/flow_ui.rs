//! Source-shaped settings, onboarding and confirmation flows, plus the shared
//! menu chrome (title bar, tab row, status bar) and themed buttons.
use super::ui_theme::{self as theme};
use super::*;
use crate::weapon_presentation;

/// Opaque panel fill used where a baked plate graphic must be fully hidden.
pub(super) const SOLID: Color = Color::srgb(0.17, 0.17, 0.17);

/// Screens whose baked SimpleButton hover art is hidden under native panels.
/// The sponsor bar, main tabs and footer icons stay source art everywhere.
pub(super) fn restyled(_screen: &str, _rect: [f32; 4]) -> bool {
    false
}

/// Menu.as sponsor bar, main tabs and footer are baked into every source
/// plate (frame 2913, with Menu.Init's gold tint on the current tab), and the
/// tabs/footer icons keep their SimpleButton over/down art. Only the dynamic
/// footer fields are drawn here: Menu.Init `txt_day.text = SD.day` and
/// `txt_funds.text = "$" + SD.money` (font 23, 16 px, #00ffff / #ffcc00).
pub(super) fn chrome(
    ui: &mut OriginalUi,
    c: &mut Commands,
    p: &profile::Profile,
    page: &str,
    _early: bool,
) {
    // Menu's footer occludes heroCont while it slides below y=572.
    // Portraits are runtime sprites, so the still plate alone cannot do this.
    let z = 118.;
    // The Options plate has its own footer: only the gear, and room for BACK.
    if page != "options"
        && let (Some(image), Some(piece)) =
            (ui.images.get("menu_footer"), ui.screens.get("menu_footer"))
    {
        ui.image(
            c,
            image,
            [-piece.pivot[0], -piece.pivot[1], piece.width, piece.height],
            z - 0.05,
        );
    }
    // Explicit readability request: cover the baked luminous DAY/FUNDS text
    // with a calm footer. Sharp labels and dark value fields keep contrast
    // stable over the source silver strip, including large balances.
    let ink = Color::srgb(0.07, 0.11, 0.16);
    theme::rect_sprite(c, [325., 572., 475., 28.], Color::srgb(0.72, 0.76, 0.83), z);
    ui.typed_text(
        c,
        "DAY",
        [335., 577., 38., 18.],
        &ui.font_medium,
        13.,
        ink,
        -1,
        z + 0.05,
    );
    theme::rect_sprite(c, [376., 576., 62., 21.], ink, z + 0.02);
    ui.typed_text(
        c,
        p.day.to_string(),
        [380., 576., 54., 21.],
        &ui.font_black,
        15.,
        Color::srgb(0., 0.95, 0.95),
        0,
        z + 0.05,
    );
    ui.typed_text(
        c,
        "FUNDS",
        [602., 577., 55., 18.],
        &ui.font_medium,
        13.,
        ink,
        -1,
        z + 0.05,
    );
    theme::rect_sprite(c, [659., 576., 132., 21.], ink, z + 0.02);
    let shown = progression_ui::readable_funds(&ui.progress.funds_text(false));
    let font_size = if shown.len() > 11 { 11. } else { 15. };
    let entity = ui.typed_text(
        c,
        shown,
        [664., 576., 122., 21.],
        &ui.font_black,
        font_size,
        Color::srgb(1., 0.8, 0.),
        1,
        z + 0.05,
    );
    c.entity(entity)
        .insert(progression_ui::AnimatedValue::MenuFunds);
    // Options (Menu.as:2507 bt_back): the optionsTut plate bakes the back
    // arrow (symbol 2584); the regular Options plate needs the same piece.
    if let Some(i) = ui
        .hits
        .iter()
        .position(|h| h.rect[1] > 565. && matches!(h.action, Action::Back))
    {
        let rect = ui
            .screens
            .get("optionsTut")
            .and_then(|s| s.nodes.iter().find(|n| n.name == "bt_back"))
            .map(|n| [n.x, n.y, n.width, n.height])
            .unwrap_or([59.95, 573.85, 64.75, 28.05]);
        ui.hits[i].rect = rect;
        if let (Some(image), Some(piece)) = (
            ui.images.get("options_back").cloned(),
            ui.screens.get("options_back"),
        ) {
            // Piece origin (-0.45, 0) under bt_back's matrix (60.4, 573.85).
            ui.image(
                c,
                &image,
                [rect[0], rect[1], piece.width, piece.height],
                z + 0.05,
            );
        }
    }
}

fn picture(ui: &OriginalUi, c: &mut Commands, id: &str, z: f32) {
    if let Some(im) = ui.images.get(id) {
        ui.image(c, im, [0., 0., 800., 600.], z);
    }
}
fn modal_hits(ui: &mut OriginalUi) {
    ui.hits.clear();
    ui.inventory_motion.clear_hits();
    ui.hits.push(Hit {
        rect: [0., 0., 800., 600.],
        action: Action::CancelDismiss,
    });
}

/// Menu.as:1414-1433 `options`: the plate bakes every row label and the
/// black value strips; Init writes txt_<name> (Xoireqe 12 px, white,
/// centred) and bt_<name> cycles the setting. Delete is inline:
/// bt_delete swaps txt_delete for txt_deleteyes / txt_deleteno.
pub(super) fn options(ui: &mut OriginalUi, c: &mut Commands, p: &profile::Profile) {
    // Options has a single return action; hidden navigation must not retain hitboxes.
    ui.hits.clear();
    let z = 106.5;
    let screen = "options";
    for (name, value, key) in preference_values(&p.settings) {
        let r = ui.rect(&format!("bt_{name}"), [428.4, 128., 230., 19.]);
        ui.source_field(c, screen, &format!("txt_{name}"), value, [0., 0.], z + 0.2);
        ui.hits.push(Hit {
            rect: r,
            action: Action::Preference(key),
        });
        // Port addition (no source control): volume steps for music and
        // sound effects, set on the row's grey label strip in the row font.
        let level = match name {
            "music" => Some(("music", p.settings.music_volume)),
            "sound" => Some(("sound", p.settings.sound_volume)),
            _ => None,
        };
        if let Some((target, level)) = level {
            let ink = Color::srgb(0.1, 0.1, 0.1);
            for (text, rect, step) in [
                ("-", [300., r[1], 16., r[3]], -1),
                ("+", [372., r[1], 16., r[3]], 1),
            ] {
                ui.typed_text(c, text, rect, &ui.font_black, 14., ink, 0, z + 0.3);
                ui.hits.push(Hit {
                    rect,
                    action: Action::Volume(target, step),
                });
            }
            ui.typed_text(
                c,
                format!("{}%", level as u32 * 10),
                [316., r[1], 56., r[3]],
                &ui.font_medium,
                12.,
                ink,
                0,
                z + 0.3,
            );
        }
    }
    ui.hits.push(Hit {
        rect: [59.95, 573.85, 64.75, 28.05],
        action: Action::Back,
    });
    if ui.reset_pending {
        ui.source_field(c, screen, "txt_deleteyes", "DELETE", [0., 0.], z + 0.2);
        ui.source_field(c, screen, "txt_deleteno", "Cancel", [0., 0.], z + 0.2);
        let yes = ui.rect("bt_deleteyes", [335.85, 500.05, 90., 19.]);
        let no = ui.rect("bt_deleteno", [431.4, 500.05, 225.8, 19.]);
        ui.hits.push(Hit {
            rect: yes,
            action: Action::ResetConfirm,
        });
        ui.hits.push(Hit {
            rect: no,
            action: Action::ResetCancel,
        });
    } else {
        ui.source_field(c, screen, "txt_delete", "DELETE Data", [0., 0.], z + 0.2);
        let r = ui.rect("bt_delete", [465.8, 500.05, 159.9, 19.]);
        ui.hits.push(Hit {
            rect: r,
            action: Action::ResetPrompt,
        });
    }
}
pub(super) fn recruit(ui: &mut OriginalUi, c: &mut Commands, p: &profile::Profile) {
    if !ui.recruiting {
        return;
    }
    let full = p.heroes.len() >= 15;
    let hired = p.last_hire_day == Some(p.day);
    let afford = p.credits >= p.hire_price() && !hired && !full;
    let screen = if p.credits < p.hire_price() {
        "recruit_modal_error"
    } else {
        "recruit_modal"
    };
    // GetItem.InitHire uses its original 800x600 stage. Preserve the source
    // letterbox, silhouette, banner and button geometry instead of stretching
    // the middle strip vertically to fill the window.
    prompt_plate(ui, c, screen);
    ui.source_field(
        c,
        "recruit_modal",
        "txt_title",
        format!("Hire a new hero for ${}?", p.hire_price()),
        [0., 0.],
        121.,
    );
    ui.source_field(
        c,
        "recruit_modal",
        "txt_desc",
        if hired {
            "You have already hired a hero today."
        } else if full {
            "Your roster is full (15 heroes)."
        } else {
            "(You can only hire 1 hero per day)"
        },
        [0., 0.],
        121.,
    );
    modal_hits(ui);
    if afford && !ui.prompt_waiting() {
        ui.hits.push(Hit {
            rect: getitem_button(ui, "recruit_modal", "bt_hire", GETITEM_LEFT),
            action: Action::Recruit,
        });
    }
    ui.hits.push(Hit {
        rect: getitem_button(ui, "recruit_modal", "bt_cancel", GETITEM_RIGHT),
        action: Action::RecruitPanel,
    });
}

pub(super) fn recruit_rect(rect: [f32; 4]) -> [f32; 4] {
    rect
}

/// GetItem (symbol 2408) at a settled frame: `panel_getitem_<label>` from
/// tools/prepare_ui_panels.py, or `new_class_modal` (unlock, frame 137).
/// The frame bakes its black bands, ink banner, grey field and answer
/// buttons; txt_title is Xoireqe 25 px #ffcc00, centred.
fn getitem_frame(ui: &OriginalUi, c: &mut Commands, id: &str, title: &str) {
    if ui.images.contains_key(id) {
        prompt_plate(ui, c, id);
    } else {
        ui.plate_at(
            c,
            [0., 51., 800., 520.],
            Color::srgba(0.5, 0.5, 0.5, 0.9),
            119.5,
        );
    }
    ui.source_field(c, "new_class_modal", "txt_title", title, [0., 0.], 121.);
}
/// Hit rect of a GetItem button on `id`'s frame.
fn getitem_button(ui: &OriginalUi, id: &str, name: &str, fallback: [f32; 4]) -> [f32; 4] {
    ui.screens
        .get(id)
        .and_then(|s| s.nodes.iter().find(|n| n.name == name))
        .map(|n| [n.x, n.y, n.width, n.height])
        .unwrap_or(fallback)
}
/// GetItem (symbol2408) plays from the prompt's label to its `stop()` frame
/// with the spinner (2390) where the answer button appears at the end.
pub(super) struct Prompt {
    key: String,
    opened: u32,
    frames: u32,
    waiting: bool,
}
impl OriginalUi {
    /// The open popup still shows its spinner: only No/Cancel can be used.
    pub(super) fn prompt_waiting(&self) -> bool {
        self.prompt.as_ref().is_some_and(|p| p.waiting)
    }
    /// Let the spinner of the open popup run out.
    #[cfg(test)]
    pub(crate) fn finish_prompt(&mut self) {
        let prompt = self.prompt.as_mut().expect("a popup is open");
        assert!(prompt.waiting, "the spinner is turning");
        prompt.opened = self.animation_tick.wrapping_sub(prompt.frames);
        advance_prompt(self);
        assert!(!self.prompt_waiting() && self.dirty);
    }
}
/// GetItem.setSell: sell3 6-90, sell2 46-90, sell1 71-90, sell0 90.
fn gun_sell_frames(rarity: u8) -> u32 {
    match rarity {
        2 => 45,
        3 => 85,
        _ => 20,
    }
}
/// Stats_Perks type 9 is slot machine junk.
fn perk_sell_frames(kind: u8) -> u32 {
    if kind == 9 { 1 } else { 45 }
}
/// The popup the current state shows, and how many frames its spinner turns.
fn open_prompt(ui: &OriginalUi, p: &profile::Profile) -> Option<(String, u32)> {
    use profile::RewardNotice as N;
    if let Some(hero) = ui.dismiss_pending {
        return Some((format!("fire {hero}"), 21)); // 150-170
    }
    if let Some(notice) = ui.reward_notice(p) {
        let item = match notice {
            N::Item { item_id } => p.item(*item_id),
            N::HeldItem { item } => Some(item),
            _ => None,
        };
        let frames = match item {
            Some(item) if ui.reward_sell_confirm => gun_sell_frames(item.rarity),
            Some(_) => return None, // `get` stops at once.
            None => 13,             // unlock 124-136
        };
        let key = format!("{} {notice:?} {}", p.pending_rewards.len(), frames);
        return Some((key, frames));
    }
    if let Some((question, action)) = &ui.confirm {
        let frames = match action {
            Action::Sell => gun_sell_frames(
                ui.selected_item
                    .and_then(|id| p.item(id))
                    .map_or(1, |item| item.rarity),
            ),
            Action::SellAttachment => perk_sell_frames(
                ui.selected_attachment
                    .and_then(|id| p.attachment(id))
                    .and_then(|item| item.definition())
                    .map_or(0, |perk| perk.kind),
            ),
            Action::Buy | Action::BuyAttachment => 13, // 92-104
            _ => 14,                                   // build 108-121
        };
        return Some((question.clone(), frames));
    }
    (ui.recruiting && p.credits >= p.hire_price()).then(|| ("hire".into(), 10)) // 138-147
}
/// Restart the spinner when another popup opens; keep it across redraws.
pub(super) fn keep_prompt(ui: &mut OriginalUi, previous: Option<Prompt>, p: &profile::Profile) {
    ui.prompt = open_prompt(ui, p).map(|(key, frames)| match previous {
        Some(previous) if previous.key == key => previous,
        _ => Prompt {
            key,
            opened: ui.animation_tick,
            frames,
            waiting: true,
        },
    });
}
/// Redraw with the answer button once the timeline reached its stop frame.
pub(super) fn advance_prompt(ui: &mut OriginalUi) {
    let tick = ui.animation_tick;
    if let Some(prompt) = &mut ui.prompt
        && prompt.waiting
        && tick.wrapping_sub(prompt.opened) >= prompt.frames
    {
        prompt.waiting = false;
        ui.dirty = true;
    }
}
/// A GetItem plate. While waiting, the baked answer button (and its label) is
/// left out: the field behind it is flat, 0x545454 at alpha 191.
pub(super) fn prompt_plate(ui: &OriginalUi, c: &mut Commands, id: &str) {
    const Z: f32 = 119.5;
    let Some(image) = ui.images.get(id).cloned() else {
        return;
    };
    if !ui.prompt_waiting() {
        ui.image(c, &image, [0., 0., 800., 600.], Z);
        return;
    }
    // Spinner placements: 335.45,466.3 and 384.95,468.35 on `unlock`.
    let (hole, centre) = if id == "new_class_modal" {
        ([334., 447., 112., 40.], [384.95, 468.35])
    } else {
        ([284., 447., 112., 40.], [335.45, 466.3])
    };
    let (right, bottom) = (hole[0] + hole[2], hole[1] + hole[3]);
    for [x, y, w, h] in [
        [0., 0., 800., hole[1]],
        [0., bottom, 800., 600. - bottom],
        [0., hole[1], hole[0], hole[3]],
        [right, hole[1], 800. - right, hole[3]],
    ] {
        c.spawn((
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::new(w, h)),
                // Plates hold two pixels per stage unit.
                rect: Some(Rect::new(x * 2., y * 2., (x + w) * 2., (y + h) * 2.)),
                ..default()
            },
            xy(x + w * 0.5, y + h * 0.5, Z),
            OriginalUiArt,
        ));
    }
    ui.plate_at(c, hole, Color::srgba_u8(84, 84, 84, 191), Z);
    if let (Some(image), Some(piece), Some(prompt)) = (
        ui.images.get("getitem_spinner"),
        ui.screens.get("getitem_spinner"),
        &ui.prompt,
    ) {
        let place = xy(centre[0], centre[1], 121.).translation;
        menu_actor::draw_spinning(c, image, piece, place, prompt.opened, ui.animation_tick);
    }
}
const GETITEM_LEFT: [f32; 4] = [285.6, 448.35, 108.2, 37.];
const GETITEM_RIGHT: [f32; 4] = [396.65, 448.35, 108.2, 37.];
pub(super) fn overlays(ui: &mut OriginalUi, c: &mut Commands, p: &profile::Profile, m: &Frontend) {
    if ui.page == "options" {
        return;
    }
    if !ui.recruiting && ui.reward_notice(p).is_none() {
        let tutorial = p
            .menu_tutorial(&ui.page, m.mission)
            .filter(|frame| *frame != 1 || (m.campaign && m.daily.is_none()));
        if let Some(frame) = tutorial {
            if frame == 1 {
                ui.plate_at(c, [0., 30., 800., 42.], Color::BLACK, 114.);
            }
            let id = format!("menu_tutorial_{frame}");
            picture(ui, c, &id, 115.);
            menu_actor::draw_tutorial_hands(c, ui, &id, 115.1);
            if frame == 3 {
                ui.hits.push(Hit {
                    rect: [0., 520., 175., 51.],
                    action: Action::RecruitPanel,
                });
            }
        }
    }
    recruit(ui, c, p);
    if let Some(notice) = ui.reward_notice(p).cloned() {
        reward_popup(ui, c, p, &notice);
    } else if let Some((question, action)) = ui.confirm.clone()
        && !item_prompt(ui, c, p, &question, &action)
    {
        confirm_popup(ui, c, &question, action);
    }
}

/// Transient message just above the footer. It covers the first-mission hint
/// (`menu_tutorial_1`, y 535-552) and stays below GetItem popups (z 119.5).
pub(super) fn notice(ui: &OriginalUi, c: &mut Commands, text: &str) {
    if text.is_empty() {
        return;
    }
    let lines = notice_lines(text);
    let rect = [100., 532., 600., 36.];
    ui_theme::rect_sprite(c, rect, ui_theme::palette::SURFACE, 118.);
    ui_theme::outline(c, rect, ui_theme::palette::BORDER, 1., 118.01);
    ui_theme::rect_sprite(
        c,
        [rect[0], rect[1], 3., rect[3]],
        ui_theme::palette::ACCENT,
        118.02,
    );
    let height = 15.;
    let top = rect[1] + (rect[3] - height * lines.len() as f32) * 0.5;
    for (index, line) in lines.into_iter().enumerate() {
        ui_theme::label(
            c,
            &ui.font_medium,
            line,
            [rect[0], top + index as f32 * height, rect[2], height],
            ui_theme::size::BODY,
            ui_theme::palette::TEXT,
            ui_theme::Align::Center,
            118.03,
        );
    }
}
/// At most two lines; a cut message ends in "...".
fn notice_lines(text: &str) -> Vec<String> {
    let wrapped = ui_theme::wrap(text, 72);
    let mut lines: Vec<String> = wrapped.lines().take(2).map(String::from).collect();
    if wrapped.lines().count() > 2
        && let Some(last) = lines.last_mut()
    {
        last.push_str("...");
    }
    lines
}

/// GetItem buy/sell from a box: the question as a banner, the item's card in
/// the middle and the two choices under it. False when there is no item card.
fn item_prompt(
    ui: &mut OriginalUi,
    c: &mut Commands,
    p: &profile::Profile,
    question: &str,
    action: &Action,
) -> bool {
    // Below txt_title (y 138-192) and above the answer buttons (y 448).
    let card = [291., 200., 218., 218.];
    let shown = match action {
        Action::Buy | Action::Sell | Action::BuyAttachment | Action::SellAttachment => {
            inventory_ui::prompt_card(ui, c, p, action, card)
        }
        _ => false,
    };
    if !shown {
        return false;
    }
    // GetItem.setBuy / setSell: `buy` (bt_buyYes/bt_buyNo) or `sell`
    // (bt_sellYes/bt_sellNo) frame, question in txt_title.
    let sell = matches!(action, Action::Sell | Action::SellAttachment);
    let id = if sell {
        "panel_getitem_sell"
    } else {
        "panel_getitem_buy"
    };
    getitem_frame(ui, c, id, question);
    modal_hits(ui);
    let (yes, no) = if sell {
        ("bt_sellYes", "bt_sellNo")
    } else {
        ("bt_buyYes", "bt_buyNo")
    };
    let yes = getitem_button(ui, id, yes, GETITEM_LEFT);
    let no = getitem_button(ui, id, no, GETITEM_RIGHT);
    if !ui.prompt_waiting() {
        ui.hits.push(Hit {
            rect: yes,
            action: Action::Confirmed(Box::new(action.clone())),
        });
    }
    ui.hits.push(Hit {
        rect: no,
        action: Action::ConfirmNo,
    });
    true
}

/// GetItem.InitBuild `build` frame: question plus bt_build / bt_cancel.
fn confirm_popup(ui: &mut OriginalUi, c: &mut Commands, question: &str, action: Action) {
    let id = "panel_getitem_build";
    getitem_frame(ui, c, id, question);
    if let Action::Blueprint(weapon_id) = &action {
        // item2 "blueprint" frame (ItemContainer 2345), as on the reward popup.
        let key = mission_ui::blueprint_art(weapon_id);
        if let (Some(image), Some(piece)) = (ui.images.get(&key).cloned(), ui.screens.get(&key)) {
            let scale = (230. / piece.width).min(120. / piece.height);
            let (w, h) = (piece.width * scale, piece.height * scale);
            ui.image(c, &image, [391. - w * 0.5, 300. - h * 0.5, w, h], 121.);
        }
    }
    modal_hits(ui);
    let yes = getitem_button(ui, id, "bt_build", GETITEM_LEFT);
    let no = getitem_button(ui, id, "bt_cancel", GETITEM_RIGHT);
    if !ui.prompt_waiting() {
        ui.hits.push(Hit {
            rect: yes,
            action: Action::Confirmed(Box::new(action)),
        });
    }
    ui.hits.push(Hit {
        rect: no,
        action: Action::ConfirmNo,
    });
}

/// GetItem.InitItem popups queued in SD.mapItem (`get` and `unlock` frames).
fn reward_popup(
    ui: &mut OriginalUi,
    c: &mut Commands,
    p: &profile::Profile,
    notice: &profile::RewardNotice,
) {
    use profile::RewardNotice as N;
    let class_name = |id: &str| ClassId::from_id(id).map(|c| c.name()).unwrap_or("Hero");
    let class_text = |id: &str| {
        ui.screens
            .get("new_class_modal")
            .and_then(|s| s.class_text.get(id))
            .and_then(|v| v.get("description"))
            .and_then(|v| v.as_str())
            .map(String::from)
    };
    let item = match notice {
        N::Item { item_id } => p.item(*item_id).cloned(),
        N::HeldItem { item } => Some(item.clone()),
        _ => None,
    };
    let (heading, body, icon): (String, String, Option<Handle<Image>>) = match notice {
        N::Class { class_id } => (
            format!("New Class: {}!", class_name(class_id)),
            class_text(class_id).unwrap_or_else(|| {
                format!("{}s can now be randomly recruited from the Heroes menu!", class_name(class_id))
            }),
            class_icon(ui, class_id),
        ),
        N::UniqueClass { class_id } => {
            let name = class_name(class_id);
            (
                format!("Unique Hero: {name}!"),
                format!("A Unique {name} is waiting to be recruited! Recruit a new Hero to gain this special Unique Hero!"),
                class_icon(ui, class_id),
            )
        }
        N::Hired { hero_id, unique } => {
            let hero = p.heroes.iter().find(|h| h.id == *hero_id);
            let name = hero.map(|h| h.name.clone()).unwrap_or_default();
            let class_id = hero.map(|h| h.class_id.clone()).unwrap_or_default();
            (
                format!("{name} recruited!"),
                if *unique {
                    format!("{name} is a Unique Hero. As one of the best Heroes in the world, {name} will fight by your side.")
                } else {
                    // Stats_Classes desc: the class-modal text minus its
                    // "...can now be randomly recruited...!" lead sentence.
                    let desc = class_text(&class_id).unwrap_or_default();
                    let desc = desc.split_once("! ").map_or(desc.as_str(), |(_, rest)| rest);
                    format!("Recruited {name}, the {}. {desc}", class_name(&class_id))
                },
                class_icon(ui, &class_id),
            )
        }
        N::Gold { amount } => (
            format!("${amount} earned!"),
            "You've earned some Funds! You can use them to build blueprints, recruit heroes, or buy/upgrade weapons!".into(),
            None,
        ),
        N::Features => (
            "Base Expanded!".into(),
            "You are now able to visit the store, play the slot machine and can upgrade and enhance your weapons!".into(),
            ui.badges.get("shop").cloned(),
        ),
        N::Blueprint { weapon_id } => (
            format!("{} blueprint Acquired!", gun_type(weapon_id)),
            "Build this blueprint in the Workshop to unlock it in the store, slot machine, and as random rewards!".into(),
            blueprint_icon(ui, weapon_id),
        ),
        N::Item { .. } | N::HeldItem { .. } => match &item {
            Some(item) => (
                // GetItem.setGet: "<gun type> Acquired!".
                format!("{} Acquired!", gun_type(&item.weapon_id)),
                if ui.reward_sell_confirm {
                    format!("Sell {} {} for ${}?", item.rarity_name(), item.weapon_id, item.sell_price())
                } else {
                    format!("{} {}  /  LVL {}", item.rarity_name(), item.weapon_id, item.level)
                },
                ui.weapon_icon(&item.weapon_id, item.rarity).cloned(),
            ),
            None => ("Item Acquired!".into(), String::new(), None),
        },
    };
    // GetItem frames: `get` (bt_take/bt_sell) for a gun, `sell`
    // (bt_sellYes/No) once Sell was pressed, `unlock` (bt_okay) otherwise.
    let frame = match (&item, ui.reward_sell_confirm) {
        (Some(_), true) => "panel_getitem_sell",
        (Some(_), false) => "panel_getitem_get",
        (None, _) => "new_class_modal",
    };
    let title = if item.is_some() && ui.reward_sell_confirm {
        body.clone()
    } else {
        heading.clone()
    };
    getitem_frame(ui, c, frame, &title);
    if frame == "new_class_modal"
        && let (Some(image), Some(piece)) = (
            ui.images.get("unlock_shine"),
            ui.screens.get("unlock_shine"),
        )
    {
        menu_actor::draw_unlock_shine(c, image, piece, ui.animation_tick);
    }
    // GetItem item2 frames from ItemContainer 2345 (exported as mission_item_*):
    // gold, features, class3 (unique) and blueprint.
    let source_art = match notice {
        N::Gold { .. } => Some("mission_item_gold".to_string()),
        N::Features => Some("mission_item_features".to_string()),
        N::UniqueClass { class_id } => Some(format!("mission_item_class3_{class_id}")),
        N::Hired {
            hero_id,
            unique: true,
        } => p
            .heroes
            .iter()
            .find(|h| h.id == *hero_id)
            .map(|h| format!("mission_item_class3_{}", h.class_id)),
        N::Blueprint { weapon_id } => Some(mission_ui::blueprint_art(weapon_id)),
        _ => None,
    }
    .and_then(|id| {
        Some((
            ui.images.get(&id)?.clone(),
            ui.screens.get(&id)?.width,
            ui.screens.get(&id)?.height,
        ))
    });
    // GetItem `get`: the gun's ItemBox (item, scale 1.2 about 395.5,338.6);
    // `unlock`: ItemContainer item2 centred under the shine (391, 243).
    if let Some(item) = item.as_ref() {
        inventory_ui::reward_card(ui, c, item, [281., 200., 238., 218.]);
    } else if let Some((image, w, h)) = source_art {
        let scale = (230. / w).min(120. / h);
        let (w, h) = (w * scale, h * scale);
        ui.image(c, &image, [391. - w * 0.5, 243. - h * 0.5, w, h], 121.);
    } else if let Some(im) = icon {
        // item2.classicon (symbol 2034) bounds on the unlock frame.
        let rect = getitem_button(
            ui,
            "new_class_modal",
            "item2.classicon",
            [334., 185., 109., 109.],
        );
        ui.image(c, &im, rect, 121.);
    }
    if item.is_none() {
        // txt_desc: font 20 (QTypeSquare Book) 18 px, white, centred.
        ui.source_field(
            c,
            "new_class_modal",
            "txt_desc",
            wrap(&body, 40),
            [0., 0.],
            121.,
        );
    }
    modal_hits(ui);
    if item.is_some() {
        // GetItem `get`: bt_take / bt_sell, then bt_sellYes / bt_sellNo.
        let buttons = if ui.reward_sell_confirm {
            [
                ("bt_sellYes", Action::RewardSellConfirm(true)),
                ("bt_sellNo", Action::RewardSellConfirm(false)),
            ]
        } else {
            [
                ("bt_take", Action::DismissUnlock),
                ("bt_sell", Action::RewardSell),
            ]
        };
        for (i, (name, action)) in buttons.into_iter().enumerate() {
            if i == 0 && ui.prompt_waiting() {
                continue;
            }
            let rect = getitem_button(
                ui,
                frame,
                name,
                if i == 0 { GETITEM_LEFT } else { GETITEM_RIGHT },
            );
            ui.hits.push(Hit { rect, action });
        }
    } else if !ui.prompt_waiting() {
        let rect = getitem_button(ui, frame, "bt_okay", [335.6, 448.4, 108.2, 37.]);
        ui.hits.push(Hit {
            rect,
            action: Action::DismissUnlock,
        });
    }
}

fn class_icon(ui: &OriginalUi, class: &str) -> Option<Handle<Image>> {
    ui.images
        .get(&format!("class_large_{class}"))
        .or_else(|| ui.badges.get(class))
        .cloned()
}

/// GetItem.setBlueprint uses item frame "blueprint" with one GunMC, even for
/// dual weapons; only ItemBox.InitGun switches to the two-gun "gun2" frame
/// that the derived dual `icon` reproduces. Use the converter's single_icon
/// when the icon catalog has registered it. (guns.json pictures are not a
/// substitute: they omit the GunMC `part` layer that blueprints also show.)
fn blueprint_icon(ui: &OriginalUi, weapon_id: &str) -> Option<Handle<Image>> {
    ui.icons
        .get(&weapon_presentation::single_icon_path(weapon_id, 0))
        .or_else(|| ui.weapon_icon(weapon_id, 0))
        .cloned()
}

/// Stats_Guns.getGunType
fn gun_type(weapon_id: &str) -> &'static str {
    profile::weapon_definition(weapon_id)
        .and_then(|w| profile::GUN_TYPE_NAMES.get(w.weapon_type as usize).copied())
        .unwrap_or("Weapon")
}

fn wrap(text: &str, max: usize) -> String {
    let mut result = String::new();
    let mut count = 0;
    for word in text.split_whitespace() {
        if count > 0 && count + word.len() + 1 > max {
            result.push('\n');
            count = 0;
        } else if count > 0 {
            result.push(' ');
            count += 1;
        }
        result.push_str(word);
        count += word.len();
    }
    result
}

#[cfg(test)]
mod notice_tests {
    use super::notice_lines;

    #[test]
    fn long_notices_use_two_lines_and_show_when_they_are_cut() {
        assert_eq!(notice_lines("Squad code copied"), ["Squad code copied"]);
        let long = notice_lines(&"word ".repeat(60));
        assert_eq!(long.len(), 2);
        assert!(long[1].ends_with("..."));
        assert!(long.iter().all(|line| line.chars().count() <= 75));
    }
}
