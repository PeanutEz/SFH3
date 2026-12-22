//! Source Heroes and Deploy composition, using the attached reference layout.
use super::ui_theme as theme;
use super::*;
use crate::weapon_presentation as guns;
/// Heroes ItemBox hover targets: 0 trait, 1 flaw, 2 streak, 3 primary, 4 secondary.
pub(super) fn hover_box(pointer: Vec2) -> Option<u8> {
    let boxes = [
        TRAIT_CARDS[0],
        TRAIT_CARDS[1],
        TRAIT_CARDS[2],
        PRIMARY_CARD,
        SECONDARY_CARD,
    ];
    boxes
        .iter()
        .position(|r| {
            pointer.x >= r[0]
                && pointer.x <= r[0] + r[2]
                && pointer.y >= r[1]
                && pointer.y <= r[1] + r[3]
        })
        .map(|i| i as u8)
}
/// box_left.txt_name, an input field in the source Heroes page.
pub(super) const NAME_RECT: [f32; 4] = [6.9, 142.95, 157.6, 20.85];
fn roster_rect(index: usize) -> [f32; 4] {
    [9.7 + index as f32 * 53., 518.35, 40., 40.]
}
/// Tile 2076 GlowFilter (black, blur 10) as fading rings around the tile.
/// Tile `selected` clip 2069: a 2.8 px ring (mask 2065) showing the yellow
/// radial burst 2068 over a #660000 40% outer edge (2066). The burst's slow
/// rotation is not animated here.
fn selected_frame(ui: &OriginalUi, commands: &mut Commands, rect: [f32; 4]) {
    if let Some(image) = ui.images.get("hero_selected_tile") {
        ui.image(commands, image, rect, 110.51);
    }
}
fn roster_glow(commands: &mut Commands, rect: [f32; 4]) {
    for (grow, alpha) in [(1., 0.35), (2.5, 0.2), (4., 0.1)] {
        let ring = [
            rect[0] - grow,
            rect[1] - grow,
            rect[2] + grow * 2.,
            rect[3] + grow * 2.,
        ];
        theme::outline(commands, ring, Color::BLACK.with_alpha(alpha), 1.5, 104.5);
    }
}
fn deploy_info_offset(picking: bool) -> f32 {
    if picking { -20. } else { 0. }
}
fn label(
    ui: &OriginalUi,
    commands: &mut Commands,
    value: impl Into<String>,
    rect: [f32; 4],
    size: f32,
    tint: Color,
    align: i8,
) {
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
    commands.spawn((
        Text2d::new(value),
        TextFont {
            font: ui.font_book.clone().into(),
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
        xy(x, rect[1] + rect[3] * 0.5, 112.),
        OriginalUiArt,
    ));
}
fn info_rect(
    ui: &OriginalUi,
    index: usize,
    name: &str,
    fallback: [f32; 4],
    offset: f32,
) -> [f32; 4] {
    let mut rect = ui.rect(&format!("info{index}.{name}"), fallback);
    rect[1] += offset;
    rect
}
fn deploy_card_rect(ui: &OriginalUi, index: usize, x: f32, offset: f32) -> [f32; 4] {
    let mut rect = ui.rect(&format!("info{index}"), [x, 414.8, 138.24, 107.85]);
    rect[1] += offset;
    rect
}
/// Menu frame 36 char0..char4: registration point, scale and stacking rank
/// (char3 < char1 < char4 < char2 < char0). No class size on this page.
const DEPLOY_CHARS: [([f32; 2], f32, f32); 5] = [
    ([397.1, 454.], 2.75, 4.),
    ([260.1, 439.7], 2.5, 1.),
    ([535.6, 439.7], 2.5, 3.),
    ([125.85, 431.3], 2.2916, 0.),
    ([663.4, 431.3], 2.2499, 2.),
];
/// Sprite 2777 plate (shapes 2765/2773): white 0.5 top strip 15.45 px and
/// bottom strip from 88.45, white 0.3 band between, #333333 XP track on
/// filled slots, all under a soft white GlowFilter (blur 10, strength 0.5).
/// Drawn above every char so the plates hide the legs, as in the source.
fn deploy_card(commands: &mut Commands, rect: [f32; 4], filled: bool) {
    let [x, y, w, h] = rect;
    let k = h / 107.65;
    for (grow, alpha) in [(1., 0.12), (2.5, 0.07), (4.5, 0.035)] {
        let ring = [x - grow, y - grow, w + grow * 2., h + grow * 2.];
        theme::outline(commands, ring, Color::WHITE.with_alpha(alpha), 1.5, 108.9);
    }
    let top = 15.45 * k;
    let bottom = 88.45 * k;
    theme::rect_sprite(
        commands,
        [x, y, w, top],
        Color::WHITE.with_alpha(0.498),
        109.,
    );
    theme::rect_sprite(
        commands,
        [x, y + top, w, bottom - top],
        Color::WHITE.with_alpha(0.298),
        109.,
    );
    theme::rect_sprite(
        commands,
        [x, y + bottom, w, h - bottom],
        Color::WHITE.with_alpha(0.498),
        109.,
    );
    if filled {
        let track = [x + 4.35, y + 83.8 * k, 130.45 * w / 137.75, 2.7];
        theme::rect_sprite(commands, track, menu_actor::rgb(0x333333), 109.02);
    }
}
/// Menu frame 36 static text 2763 "CAPTAIN" (font 23, 10 px, #ffcc00, black
/// GlowFilter blur 5 strength 3) and arrow 2764 (#ffcc00, 2 px black
/// stroke), stacked above chars 1-4 and below char0.
fn captain_marker(ui: &OriginalUi, commands: &mut Commands) {
    let z = 106.75;
    let yellow = menu_actor::rgb(0xffcc00);
    let rect = [378.9, 171.3, 60., 12.];
    for radius in [2., 1.] {
        for (dx, dy) in [
            (-1., -1.),
            (0., -1.),
            (1., -1.),
            (-1., 0.),
            (1., 0.),
            (-1., 1.),
            (0., 1.),
            (1., 1.),
        ] {
            let shadow = [
                rect[0] + dx * radius,
                rect[1] + dy * radius,
                rect[2],
                rect[3],
            ];
            let alpha = if radius > 1. { 0.55 } else { 0.95 };
            ui.typed_text(
                commands,
                "CAPTAIN",
                shadow,
                &ui.font_black,
                10.,
                Color::BLACK.with_alpha(alpha),
                0,
                z - 0.02,
            );
        }
    }
    ui.typed_text(commands, "CAPTAIN", rect, &ui.font_black, 10., yellow, 0, z);
    // Triangle (399.25,183.25) (421.6,183.25) (410.45,196), outlined.
    for (grow, tint, depth) in [(2_f32, Color::BLACK, z - 0.01), (0., yellow, z)] {
        let (top, bottom) = (183.25 - grow, 196. + grow * 1.6);
        let width = 22.35 + grow * 3.;
        let rows = ((bottom - top) * 2.).round() as i32;
        for row in 0..rows {
            let t = (row as f32 + 0.5) / rows as f32;
            let span = (width * (1. - t)).max(0.6);
            let y = top + row as f32 * (bottom - top) / rows as f32;
            theme::rect_sprite(
                commands,
                [
                    410.45 - span * 0.5,
                    y,
                    span,
                    (bottom - top) / rows as f32 + 0.3,
                ],
                tint,
                depth,
            );
        }
    }
}
/// Plate text; `glow` adds the source's black GlowFilter (blur 4,
/// strength 3) as eight one-pixel offset copies.
#[allow(clippy::too_many_arguments)]
fn deploy_text(
    ui: &OriginalUi,
    commands: &mut Commands,
    font: &Handle<Font>,
    value: impl Into<String>,
    rect: [f32; 4],
    size: f32,
    tint: Color,
    align: i8,
    glow: bool,
) {
    deploy_text_entities(
        ui,
        commands,
        font,
        &value.into(),
        rect,
        size,
        tint,
        align,
        glow,
    );
}
#[allow(clippy::too_many_arguments)]
fn deploy_text_entities(
    ui: &OriginalUi,
    commands: &mut Commands,
    font: &Handle<Font>,
    value: &str,
    rect: [f32; 4],
    size: f32,
    tint: Color,
    align: i8,
    glow: bool,
) -> Vec<Entity> {
    let mut entities = Vec::new();
    if glow {
        for (dx, dy) in [
            (-1., -1.),
            (0., -1.),
            (1., -1.),
            (-1., 0.),
            (1., 0.),
            (-1., 1.),
            (0., 1.),
            (1., 1.),
        ] {
            let shadow = [rect[0] + dx, rect[1] + dy, rect[2], rect[3]];
            entities.push(ui.typed_text(
                commands,
                value,
                shadow,
                font,
                size,
                Color::BLACK.with_alpha(0.75),
                align,
                111.9,
            ));
        }
    }
    entities.push(ui.typed_text(commands, value, rect, font, size, tint, align, 112.));
    entities
}
fn icon(ui: &OriginalUi, commands: &mut Commands, id: &str, rect: [f32; 4]) {
    if let Some(image) = ui.perk_icons.get(id) {
        ui.image(commands, image, rect, 111.);
    }
}
fn hit(ui: &mut OriginalUi, rect: [f32; 4], action: Action) {
    ui.hits.push(Hit { rect, action });
}
fn source_rect(ui: &OriginalUi, screen: &str, name: &str, fallback: [f32; 4]) -> [f32; 4] {
    ui.screens
        .get(screen)
        .and_then(|s| s.nodes.iter().find(|n| n.name == name))
        .map(|n| [n.x, n.y, n.width, n.height])
        .unwrap_or(fallback)
}
fn actor(
    ui: &OriginalUi,
    commands: &mut Commands,
    content: &Content,
    images: &Assets<Image>,
    profile: &profile::Profile,
    hero: &profile::HeroRecord,
    origin: [f32; 2],
    scale: f32,
) {
    if ui
        .menu_actors
        .as_ref()
        .is_some_and(|art| match ui.hire_pose {
            // Menu.hiredHero: the new recruit plays "hire" once, then idles.
            Some((id, start)) if id == hero.id && ui.page == "heroes" => art.draw_hired(
                commands,
                profile,
                hero,
                origin,
                scale,
                ui.animation_tick,
                start,
            ),
            _ => art.draw(commands, profile, hero, origin, scale, ui.animation_tick),
        })
    {
        return;
    }
    ui.hero_actor(
        commands,
        content,
        images,
        profile,
        hero,
        [
            origin[0] - 90.,
            origin[1] - scale * 100.,
            180.,
            scale * 100.,
        ],
    );
}
fn roster(ui: &mut OriginalUi, commands: &mut Commands, profile: &profile::Profile) {
    let picking = ui.page == "deploy";
    let slots = if picking {
        ui.deploy_slots(profile)
    } else {
        [None; 5]
    };
    let selected = if picking {
        ui.squad_picker.and_then(|slot| slots[slot])
    } else {
        Some(profile.selected_hero)
    };
    // heroCont frame 1 (Heroes page only): DefineText 2471 "Heroes" in
    // Xoireqe 20 px #ffcc00 plus the shape 2472 arrow, riding with the strip.
    if !picking {
        source_plate(
            ui,
            commands,
            "hero_roster_title",
            [0.; 4],
            ui_motion::ROSTER_TITLE_Z,
        );
    }
    for (index, hero) in profile.heroes.iter().enumerate() {
        let rect = roster_rect(index);
        let active = Some(hero.id) == selected;
        roster_glow(commands, rect);
        if !ui
            .menu_actors
            .as_ref()
            .is_some_and(|art| art.roster(commands, hero, rect))
        {
            ui.hero_portrait(commands, hero, rect);
        }
        if active {
            selected_frame(ui, commands, rect);
        }
        // The source tile's mc.newskill arrow is left out at the user's
        // request; box_left.newskill still flags an unspent upgrade.
        let occupied = picking && slots.contains(&Some(hero.id));
        if occupied && !active {
            ui.plate_at(commands, rect, Color::BLACK.with_alpha(0.7), 111.);
        }
        if !occupied {
            hit(ui, rect, Action::Hero(hero.id));
        }
    }
    if !picking && profile.heroes.len() < 15 && profile.last_hire_day != Some(profile.day) {
        // Tile frame 5 (shape 2075): light-blue box, white recruit
        // silhouette and a green plus.
        let rect = roster_rect(profile.heroes.len());
        roster_glow(commands, rect);
        if let Some(image) = ui.images.get("hero_recruit_tile") {
            ui.image(commands, image, rect, 105.2);
        }
        hit(ui, rect, Action::RecruitPanel);
    }
}
/// Hero page weapon cards: (header, card) for primary and secondary.
const PRIMARY_CARD: [f32; 4] = [575.6, 143.65, 216.7, 79.65];
const SECONDARY_CARD: [f32; 4] = [575.6, 263.1, 216.7, 79.65];
/// Mod cards share one row under the "Mods" header.
const MOD_CARDS: [[f32; 4]; 2] = [
    [574.24, 380.425, 109.53, 79.65],
    [688.29, 380.425, 109.53, 79.65],
];
const DISMISS_RECT: [f32; 4] = [681.1, 467.55, 105.55, 26.8];
/// Trait/flaw/streak cards and the 3x2 upgrade grid.
const TRAIT_CARDS: [[f32; 4]; 3] = [
    [10.24, 313.02, 58.52, 42.56],
    [85.29, 313.02, 58.52, 42.56],
    [161.59, 313.02, 58.52, 42.56],
];
fn perk_rect(tier: usize, choice: usize) -> [f32; 4] {
    [
        [10.24, 83.24, 158.24][tier],
        382.42 + choice as f32 * 62.,
        58.52,
        42.56,
    ]
}
/// Source ItemBox.idle2 and idle4 keep their background at alpha 51/256.
const HERO_GUN_BG_ALPHA: f32 = 0.19921875;
fn source_plate(ui: &OriginalUi, commands: &mut Commands, id: &str, _crop: [f32; 4], z: f32) {
    let (Some(image), Some(screen)) = (ui.images.get(id), ui.screens.get(id)) else {
        return;
    };
    ui.image(
        commands,
        image,
        [
            -screen.pivot[0],
            -screen.pivot[1],
            screen.width,
            screen.height,
        ],
        z,
    );
}
fn local_piece(
    ui: &OriginalUi,
    commands: &mut Commands,
    id: &str,
    origin: [f32; 2],
    scale: f32,
    z: f32,
) {
    if let (Some(image), Some(piece)) = (ui.images.get(id), ui.screens.get(id)) {
        ui.image(
            commands,
            image,
            [
                origin[0] - piece.pivot[0] * scale,
                origin[1] - piece.pivot[1] * scale,
                piece.width * scale,
                piece.height * scale,
            ],
            z,
        );
    }
}
fn stat_bar(ui: &OriginalUi, commands: &mut Commands, rect: [f32; 4], tint: Color, z: f32) {
    if let Some(image) = ui.images.get("panel_stat_bar") {
        commands.spawn((
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::new(rect[2].max(0.), rect[3])),
                color: tint,
                ..default()
            },
            xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
            OriginalUiArt,
        ));
    }
}
fn weapon_slot(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    profile: &profile::Profile,
    hero: &profile::HeroRecord,
    secondary: bool,
) {
    let item = if secondary {
        hero.secondary_item
    } else {
        hero.primary_item
    }
    .and_then(|id| profile.item(id));
    let rect = if secondary {
        SECONDARY_CARD
    } else {
        PRIMARY_CARD
    };
    let name = if secondary { "secondary" } else { "primary" };
    if let Some(matrix) = itembox_ui::hero_matrix(ui, name) {
        let click = source_rect(ui, "heroes_right", &format!("{name}box"), rect);
        let open = ui.itembox_pointer.is_some_and(|p| inside(click, p));
        itembox_ui::draw(
            ui,
            commands,
            name,
            item.cloned()
                .map(itembox_ui::Item::Gun)
                .unwrap_or(itembox_ui::Item::EmptyGun),
            2,
            matrix,
            [0., 0.],
            None,
            open,
            false,
            false,
            None,
            None,
            None,
        );
    }
    let click = source_rect(
        ui,
        "heroes_right",
        if secondary {
            "secondarybox"
        } else {
            "primarybox"
        },
        rect,
    );
    hit(ui, click, Action::OpenPicker(u8::from(secondary)));
}
fn inside(r: [f32; 4], p: Vec2) -> bool {
    p.x >= r[0] && p.x <= r[0] + r[2] && p.y >= r[1] && p.y <= r[1] + r[3]
}
fn perk_card(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    rect: [f32; 4],
    id: &str,
    chosen: bool,
    _locked: Option<u32>,
) {
    let name = if rect[1] < 360. {
        ["trait", "flaw", "streak"][TRAIT_CARDS.iter().position(|r| r == &rect).unwrap_or(0)]
            .to_string()
    } else {
        let tier = [10.24_f32, 83.24, 158.24]
            .iter()
            .position(|x| (*x - rect[0]).abs() < 0.1)
            .unwrap_or(0);
        format!("perk{tier}{}", usize::from(rect[1] > 430.))
    };
    if let Some(matrix) = itembox_ui::hero_matrix(ui, &name) {
        let click = source_rect(ui, "heroes_left", &format!("{name}box"), rect);
        let open = ui.itembox_pointer.is_some_and(|p| inside(click, p));
        let delta = if name == "trait" || name.starts_with("perk0") {
            [50., 0.]
        } else {
            [0., 0.]
        };
        itembox_ui::draw(
            ui,
            commands,
            &name,
            itembox_ui::Item::Perk {
                id: id.into(),
                armor: false,
                price: None,
            },
            4,
            matrix,
            delta,
            Some(0.9),
            open,
            chosen,
            false,
            None,
            None,
            None,
        );
    }
}
pub(super) fn draw(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    profile: &profile::Profile,
    menu: &Frontend,
    content: &Content,
    images: &Assets<Image>,
) {
    if ui.page == "deploy" {
        deploy(ui, commands, profile, menu, content, images);
        return;
    }
    // Menu.as:1574-1583 always keeps heroCont alive. Its Y eases to 515
    // while the pointer is in the bottom 100 px and to 572 otherwise.
    // ui_motion applies that offset without rebuilding the portraits.
    roster(ui, commands, profile);
    let Some(hero) = profile.hero(profile.selected_hero) else {
        return;
    };
    let class = ClassId::from_id(&hero.class_id).unwrap();

    // The panel artwork, divider shapes and headings come directly from
    // Menu.box_left2470/box_right2447 at their settled source placements.
    source_plate(ui, commands, "heroes_left", [0., 106., 230., 390.], 104.);
    source_plate(ui, commands, "heroes_right", [570., 106., 230., 390.], 104.);
    if let (Some(image), Some((size, pivot))) = (
        ui.badges.get(&hero.class_id),
        ui.badge_geometry.get(&hero.class_id),
    ) {
        let k = 1.2423706;
        ui.image(
            commands,
            image,
            [
                14.95 - pivot[0] * k,
                128.95 - pivot[1] * k,
                size[0] * k,
                size[1] * k,
            ],
            111.,
        );
    }
    ui.source_field(
        commands,
        "heroes_left",
        "txt_class",
        class.name(),
        [0., 0.],
        112.,
    );
    ui.source_field(
        commands,
        "heroes_left",
        "txt_level",
        format!("Lv {}", hero.level),
        [0., 0.],
        112.,
    );
    let name = ui
        .rename
        .as_ref()
        .map(|s| format!("{s}_"))
        .unwrap_or_else(|| hero.name.clone());
    ui.source_field(commands, "heroes_left", "txt_name", name, [0., 0.], 112.);
    hit(ui, NAME_RECT, Action::RenameHero);
    // Menu.as setBar uses 150 px for stat ranges and 215 for hero XP.
    let xp = (hero.xp.max(0.) / hero.next_exp() as f64).clamp(0., 1.) as f32;
    stat_bar(
        ui,
        commands,
        [7.65, 161.2, 215. * xp, 3.7],
        menu_actor::rgb(0xffcc00),
        110.,
    );
    let stats = class.stats(hero.level, 400);
    let max = class.stats(30, 400);
    for (index, name, value, upper, limit) in [
        (0, "health", stats.health, max.health, 300.),
        (1, "crit", stats.critical, max.critical, 100.),
        (2, "aim", stats.aim, max.aim, 10.),
        (3, "mobile", stats.mobility, max.mobility, 10.),
        (4, "aggro", stats.aggression, max.aggression, 10.),
    ] {
        ui.source_field(
            commands,
            "heroes_left",
            &format!("txt_{name}"),
            format!("{value:0.0}"),
            [0., 0.],
            112.,
        );
        let y = 174.1 + index as f32 * 17.5;
        let tint = if index < 2 {
            Color::WHITE
        } else {
            menu_actor::rgb(0x99ffff)
        };
        stat_bar(
            ui,
            commands,
            [33.25, y, 150. * (upper / limit) as f32, 11.5],
            Color::WHITE.with_alpha(0.05078125),
            109.,
        );
        stat_bar(
            ui,
            commands,
            [33.25, y, 150. * (value / limit) as f32, 11.5],
            tint,
            110.,
        );
    }
    for index in 0..6 {
        let rect = [14. + index as f32 * 34.6, 266.4, 25., 20.306];
        if let Some(image) = ui.images.get(&format!("color_swatch_{}", index + 1)) {
            commands.spawn((
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(rect[2], rect[3])),
                    color: Color::WHITE.with_alpha(if hero.color == index as u8 + 1 {
                        1.
                    } else {
                        0.5
                    }),
                    ..default()
                },
                xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, 110.),
                OriginalUiArt,
            ));
        }
        hit(ui, rect, Action::Color(index as u8 + 1));
    }
    for (id, rect) in [&hero.trait_id, &hero.flaw, &hero.streak]
        .into_iter()
        .zip(TRAIT_CARDS)
    {
        perk_card(ui, commands, rect, id, false, None);
    }
    for tier in 0..3 {
        for choice in 0..2 {
            let required = (tier as u32 + 1) * 5;
            let rect = perk_rect(tier, choice);
            if hero.level < required {
                perk_card(
                    ui,
                    commands,
                    rect,
                    &format!("lock{tier}"),
                    false,
                    Some(required),
                );
            } else {
                perk_card(
                    ui,
                    commands,
                    rect,
                    &hero.perk_choices[tier][choice],
                    hero.selected_perks[tier] as usize == choice + 1,
                    None,
                );
                let click = source_rect(ui, "heroes_left", &format!("perk{tier}{choice}box"), rect);
                hit(ui, click, Action::Perk(tier, choice));
            }
        }
    }
    if hero.has_pending_perk() {
        if let Some(image) = ui.images.get("newskill") {
            ui.image(commands, image, [84., 356., 16., 16.], 112.);
        }
        ui.source_field(
            commands,
            "heroes_left",
            "txt_newskill",
            "New Skill",
            [0., 0.],
            112.,
        );
    }
    actor(
        ui,
        commands,
        content,
        images,
        profile,
        hero,
        [387.95, 496.75],
        3.15 * class.size() as f32,
    );
    let (status, tint, _) = menu_actor::status(hero.status);
    if !status.is_empty() {
        source_plate(ui, commands, "hero_status", [260., 156., 282., 52.], 107.);
        if let Some(entity) = ui.source_field(
            commands,
            "hero_status",
            "txt_status",
            status,
            [0., 0.],
            112.,
        ) {
            commands
                .entity(entity)
                .insert(TextColor(menu_actor::rgb(tint)));
        }
    }
    weapon_slot(ui, commands, profile, hero, false);
    weapon_slot(ui, commands, profile, hero, true);
    for (armor, item, rect) in [
        (false, hero.weapon_mod, MOD_CARDS[0]),
        (true, hero.armor_mod, MOD_CARDS[1]),
    ] {
        let name = if armor { "armor" } else { "gun" };
        if let Some(matrix) = itembox_ui::hero_matrix(ui, name) {
            let click = source_rect(ui, "heroes_right", &format!("{name}box"), rect);
            let open = ui.itembox_pointer.is_some_and(|p| inside(click, p));
            let content = item
                .and_then(|id| profile.attachment(id))
                .map(|a| itembox_ui::Item::Perk {
                    id: a.perk_id.clone(),
                    armor,
                    price: Some(a.sell_price()),
                })
                .unwrap_or(itembox_ui::Item::EmptyPerk);
            itembox_ui::draw(
                ui,
                commands,
                name,
                content,
                4,
                matrix,
                if armor { [-40., 0.] } else { [0., 0.] },
                None,
                open,
                false,
                false,
                None,
                None,
                None,
            );
        }
        let click = source_rect(
            ui,
            "heroes_right",
            if armor { "armorbox" } else { "gunbox" },
            rect,
        );
        hit(ui, click, Action::OpenPicker(if armor { 3 } else { 2 }));
    }
    if profile.heroes.len() > 1 && profile.completed_missions() >= 3 {
        source_plate(ui, commands, "hero_dismiss", DISMISS_RECT, 111.);
        hit(ui, DISMISS_RECT, Action::Dismiss);
    }
    hit(ui, [262., 213., 38., 38.], Action::Costume);

    if ui.dismiss_pending == Some(hero.id) {
        ui.hits.clear();
        hit(ui, [0., 0., 800., 600.], Action::CancelDismiss);
        if let Some(image) = ui.images.get("dismiss_modal") {
            ui.image(commands, image, [0., 0., 800., 600.], 119.5);
        }
        ui.source_field(
            commands,
            "dismiss_modal",
            "txt_title",
            format!("Dismiss {}?", hero.name),
            [0., 0.],
            121.,
        );
        ui.source_field(
            commands,
            "dismiss_modal",
            "txt_desc",
            format!(
                "Really dismiss {}?\nThis hero and their equipment will be gone forever.",
                hero.name
            ),
            [0., 0.],
            121.,
        );
        for (name, fallback, action) in [
            (
                "bt_fire",
                [285.6, 448.35, 108.2, 37.],
                Action::DismissConfirm,
            ),
            (
                "bt_cancel",
                [396.65, 448.35, 108.2, 37.],
                Action::CancelDismiss,
            ),
        ] {
            let rect = ui
                .screens
                .get("dismiss_modal")
                .and_then(|s| s.nodes.iter().find(|n| n.name == name))
                .map(|n| [n.x, n.y, n.width, n.height])
                .unwrap_or(fallback);
            hit(ui, rect, action);
        }
    }
}
/// Hover key for the redraw signature: 0..=2 trait cards, 3..=8 upgrade cards
/// (tier * 2 + choice + 3), 9/10 weapon cards, 11/12 mod cards.
#[allow(dead_code)]
pub(super) fn hover_key(pointer: Vec2) -> Option<u8> {
    let inside = |r: [f32; 4]| {
        pointer.x >= r[0]
            && pointer.x <= r[0] + r[2]
            && pointer.y >= r[1]
            && pointer.y <= r[1] + r[3]
    };
    if let Some(i) = TRAIT_CARDS.iter().position(|r| inside(*r)) {
        return Some(i as u8);
    }
    for tier in 0..3 {
        for choice in 0..2 {
            if inside(perk_rect(tier, choice)) {
                return Some((tier * 2 + choice + 3) as u8);
            }
        }
    }
    if inside(PRIMARY_CARD) {
        return Some(9);
    }
    if inside(SECONDARY_CARD) {
        return Some(10);
    }
    MOD_CARDS
        .iter()
        .position(|r| inside(*r))
        .map(|i| i as u8 + 11)
}
fn deploy(
    ui: &mut OriginalUi,
    commands: &mut Commands,
    profile: &profile::Profile,
    menu: &Frontend,
    content: &Content,
    images: &Assets<Image>,
) {
    let picking = ui.squad_picker.is_some();
    let offset = deploy_info_offset(picking);
    let slots = ui.deploy_slots(profile);
    // Menu.as:1637-1640: bt_start hides while picking, without a captain and
    // at stage 2 until a second hero is deployed. The picker plate is the
    // same hangar frame without bt_start.
    let start = !picking
        && slots[0].is_some()
        && !(profile.completed_missions() == 1 && slots[1].is_none());
    if !start {
        let early = profile.completed_missions() < 3;
        let key = if early {
            "early_deploy_picker"
        } else {
            "deploy_picker"
        };
        if let Some(image) = ui
            .images
            .get(key)
            .or_else(|| ui.images.get("deploy_picker"))
            .cloned()
        {
            ui.image(commands, &image, [0., 0., 800., 600.], 100.1);
        }
    }
    captain_marker(ui, commands);
    let order = [2, 1, 3, 0, 4];
    let allowed = menu
        .daily
        .as_ref()
        .map(|d| d.team1)
        .or_else(|| menu.selected_mission().map(|m| m.team1))
        .unwrap_or_else(|| {
            if GameMode::from_id(menu.mode_id()).is_some_and(GameMode::is_team) {
                5
            } else {
                1
            }
        })
        .min(5);
    // Menu.as:1072-1075 hides info/char slots beyond the mission's team1.
    for index in 0..allowed {
        let x = 25.35 + order[index] as f32 * 152.;
        let card = deploy_card_rect(ui, index, x, offset);
        let hero = slots[index].and_then(|id| profile.hero(id));
        deploy_card(commands, card, hero.is_some());
        // Sprite 2777 local coordinates on the settled plate.
        let local = |lx: f32, ly: f32, w: f32, h: f32| [card[0] + lx, card[1] + ly, w, h];
        let Some(hero) = hero else {
            // Frames "captain" (slot 0) and "hero": static text 2775/2774.
            let (word, tint, split) = if index == 0 {
                ("CAPTAIN", menu_actor::rgb(0xffcc00), 62.)
            } else {
                ("HERO", Color::WHITE, 70.)
            };
            let row = |lx: f32, w: f32| local(lx, 44., w, 12.);
            deploy_text(
                ui,
                commands,
                &ui.font_book,
                "Select a",
                row(split - 60., 60.),
                10.,
                Color::BLACK,
                1,
                false,
            );
            let font = if index == 0 { &ui.font_black } else { &ui.font };
            deploy_text(
                ui,
                commands,
                font,
                word,
                row(split + 3., 70.),
                10.,
                tint,
                -1,
                false,
            );
            if index == 0 {
                let orange = menu_actor::rgb(0xff6600);
                deploy_text(
                    ui,
                    commands,
                    &ui.font_black,
                    "A CAPTAIN IS",
                    local(0., 58., card[2], 12.),
                    10.,
                    orange,
                    0,
                    false,
                );
                deploy_text(
                    ui,
                    commands,
                    &ui.font_black,
                    "REQUIRED",
                    local(0., 72., card[2], 12.),
                    10.,
                    orange,
                    0,
                    false,
                );
            }
            hit(ui, card, Action::SquadPick(index));
            continue;
        };
        // Menu frame 36: char{i} placement; plates (above) cover the legs.
        let (origin, scale, layer) = DEPLOY_CHARS[index];
        let origin = [origin[0], origin[1] + offset];
        if !ui.menu_actors.as_ref().is_some_and(|art| {
            art.draw_at(
                commands,
                profile,
                hero,
                origin,
                scale,
                ui.animation_tick,
                106. + layer * 0.2,
            )
        }) {
            actor(ui, commands, content, images, profile, hero, origin, scale);
        }
        let selecting = ui.squad_picker == Some(index);
        // Menu.as:1085-1089: while picking, the other plates fade to 0.5.
        if picking && !selecting {
            theme::rect_sprite(commands, card, Color::BLACK.with_alpha(0.45), 112.04);
        }
        deploy_text(
            ui,
            commands,
            &ui.font,
            &hero.name,
            info_rect(ui, index, "txt_name", local(0.85, -0.2, 136.6, 16.), offset),
            10.,
            Color::WHITE,
            0,
            true,
        );
        hit(ui, card, Action::SquadPick(index));
        for (secondary, y) in [(false, 17.), (true, 34.25)] {
            let item = if secondary {
                hero.secondary_item
            } else {
                hero.primary_item
            }
            .and_then(|id| profile.item(id));
            // Menu.as:1111-1132: "Default" hides mc_primary/mc_secondary;
            // an item shows its "gun"+type frame of sprite 2034.
            if let Some(image) = item
                .and_then(|item| profile::weapon_definition(&item.weapon_id))
                .and_then(|w| ui.badges.get(&format!("gun{}", w.weapon_type)))
            {
                let field = if secondary {
                    "mc_secondary"
                } else {
                    "mc_primary"
                };
                let rect = info_rect(ui, index, field, local(1.65, y + 0.4, 16.4, 16.35), offset);
                ui.image(commands, image, rect, 109.5);
            }
            let name = item
                .map(|item| guns::name(&item.weapon_id, item.rarity))
                .unwrap_or_else(|| "Default".into());
            let field = if secondary {
                "txt_secondary"
            } else {
                "txt_primary"
            };
            // Reference capture: mixed-case Book text (BlackMajuscles has
            // capitals only).
            deploy_text(
                ui,
                commands,
                &ui.font_book,
                name,
                info_rect(ui, index, field, local(18.6, y, 117.6, 16.3), offset),
                10.,
                Color::BLACK,
                -1,
                false,
            );
        }
        let (status, tint, _) = menu_actor::status(hero.status);
        deploy_text(
            ui,
            commands,
            &ui.font_book,
            // Menu.as:1136-1143 then Stats_Classes.setActiveStatus(txt_info).
            match status {
                "" if index == 0 => "Captain: +15% Stats",
                "" => "",
                "TIRED" => "Tired: -20% Stats",
                "INJURED" => "Injured: -50% Stats",
                _ => "Critical: -99% Stats",
            },
            info_rect(
                ui,
                index,
                "txt_bonus",
                local(3.65, 49.55, 130., 16.),
                offset,
            ),
            10.,
            menu_actor::rgb(if status.is_empty() { 0x00ff66 } else { tint }),
            0,
            true,
        );
        let level = info_rect(ui, index, "txt_lvl", local(0.25, 66.15, 64., 21.25), offset);
        let level_text = format!("Lv {}", ui.progress.hero(hero).0);
        for entity in deploy_text_entities(
            ui,
            commands,
            &ui.font,
            &level_text,
            level,
            14.,
            menu_actor::rgb(0xff9900),
            -1,
            true,
        ) {
            commands
                .entity(entity)
                .insert(progression_ui::AnimatedValue::Level(hero.id));
        }
        // Stats_Classes.setActiveStatus: "Tired" / "Injured" / "Critical".
        let mut word = status.to_lowercase();
        if let Some(first) = word.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        deploy_text(
            ui,
            commands,
            &ui.font_book,
            word,
            info_rect(
                ui,
                index,
                "txt_status",
                local(67.95, 67.9, 67.3, 18.4),
                offset,
            ),
            12.,
            menu_actor::rgb(tint),
            1,
            false,
        );
        // Frame "select" (the slot being changed) has no REMOVE.
        if !selecting {
            let remove = local(65.65, 87.9, 72.05, 18.75);
            deploy_text(
                ui,
                commands,
                &ui.font_black,
                "REMOVE",
                remove,
                12.,
                menu_actor::rgb(0xff0000),
                0,
                false,
            );
            hit(
                ui,
                info_rect(
                    ui,
                    index,
                    "bt_remove",
                    local(65.25, 88.8, 72.95, 18.55),
                    offset,
                ),
                Action::SquadRemove(hero.id),
            );
        }
        if index > 0 {
            hit(
                ui,
                [x, 241. + offset, 138., 174.],
                Action::SquadCaptain(hero.id),
            );
        }
        let xp_rect = info_rect(ui, index, "bar", local(4.35, 83.5, 130.45, 2.7), offset);
        progression_ui::bar(ui, commands, hero, xp_rect, 109.03);
    }
    if picking {
        roster(ui, commands, profile);
    } else if start {
        ui.source_hit("bt_start", [272., 535., 256., 33.], Action::Deploy);
    }
    ui.source_hit("bt_back", [17., 4., 65., 28.], Action::Page("missions"));
    // Menu.as:982-985: mc_squadcode is hidden while stages.length <= 3.
    if let Ok(code) = squad_code::encode(profile)
        .map_err(|_| ())
        .and_then(|code| {
            if profile.completed_missions() >= 3 {
                Ok(code)
            } else {
                Err(())
            }
        })
    {
        label(
            ui,
            commands,
            code,
            [142., 81.3, 624.55, 20.85],
            10.,
            color(0.6, 0.6, 0.6),
            -1,
        );
        ui.source_hit(
            "mc_squadcode.bt_copy",
            [25.96, 81.75, 115.07, 19.34],
            Action::CopySquadCode,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heroes_uses_source_name_font_and_source_equipment_click_geometry() {
        let (mut app, _) = crate::input_tests::fixture(Screen::Menu);
        app.world_mut().resource_mut::<OriginalUi>().page = "heroes".into();
        let name = app.world().resource::<SaveGame>().0.profile.heroes[0]
            .name
            .clone();
        let render = app.world_mut().register_system(super::super::render);
        app.world_mut().run_system(render).unwrap();
        let mut texts = app.world_mut().query::<(&Text2d, &TextFont)>();
        let names: Vec<_> = texts
            .iter(app.world())
            .filter(|(text, _)| text.0 == name)
            .collect();
        assert!(!names.is_empty());
        assert!(
            names
                .iter()
                .all(|(_, font)| font.font_size == FontSize::Px(14.))
        );
        assert!(
            !texts
                .iter(app.world())
                .any(|(text, _)| text.0 == "READY" || text.0 == "Colour")
        );
        let ui = app.world().resource::<OriginalUi>();
        for (name, slot) in [
            ("primarybox", 0),
            ("secondarybox", 1),
            ("gunbox", 2),
            ("armorbox", 3),
        ] {
            let node = ui.screens["heroes_right"]
                .nodes
                .iter()
                .find(|n| n.name == name)
                .unwrap();
            let hit = ui
                .hits
                .iter()
                .find(|h| matches!(h.action,Action::OpenPicker(i) if i==slot))
                .unwrap();
            assert_eq!(hit.rect, [node.x, node.y, node.width, node.height]);
        }
    }
    #[test]
    fn source_picker_roster_fits_between_shifted_cards_and_footer() {
        let bottom = 506. + deploy_info_offset(true) + 18.;
        for i in 0..15 {
            let rect = roster_rect(i);
            assert!(rect[0] >= 0. && rect[0] + rect[2] <= 800.);
            assert!(rect[1] > bottom && rect[1] + rect[3] < 570.);
        }
        assert_eq!(deploy_info_offset(false), 0.);
        assert_eq!(deploy_info_offset(true), -20.);
    }
}
