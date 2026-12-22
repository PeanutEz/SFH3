//! Source surfaces for Inventory/Store/Workshop. Transactions stay in Profile.
use super::*;

fn piece(
    ui: &OriginalUi,
    c: &mut Commands,
    id: &str,
    origin: [f32; 2],
    scale: f32,
    z: f32,
    moving: bool,
) {
    let (Some(image), Some(p)) = (ui.images.get(id), ui.screens.get(id)) else {
        return;
    };
    let rect = [
        origin[0] - p.pivot[0] * scale,
        origin[1] - p.pivot[1] * scale,
        p.width * scale,
        p.height * scale,
    ];
    if moving {
        picture(c, image, rect, z)
    } else {
        ui.image(c, image, rect, z)
    }
}

pub(super) fn sidebar(
    ui: &mut OriginalUi,
    c: &mut Commands,
    p: &profile::Profile,
    pointer: Vec2,
    inside: bool,
) {
    let picker = (ui.page == "heroesInv").then_some(ui.equip_slot.unwrap_or(0));
    let allowed = picker.map(|slot| match slot {
        2 => vec![11],
        3 => vec![12],
        _ => p
            .hero(p.selected_hero)
            .map(|h| profile::class_weapon_types(&h.class_id, slot == 1).to_vec())
            .unwrap_or_default(),
    });
    for &(kind, name, y) in &CATEGORIES {
        let selected = ui.category == Some(kind);
        let locked = allowed.as_ref().is_some_and(|a| !a.contains(&kind))
            || ui.page == "workshopInv" && kind > 10;
        let hovered = inside && !locked && !selected && contains(category_hit(y), pointer);
        let id = if selected {
            "inventory_category_2"
        } else if hovered {
            "inventory_category_over"
        } else {
            "inventory_category_1"
        };
        let origin = [-0.5, y - 1.];
        let tint = if locked {
            Color::WHITE.with_alpha(0.1)
        } else {
            Color::WHITE
        };
        if let (Some(image), Some(part)) = (ui.images.get(id), ui.screens.get(id)) {
            c.spawn((
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(part.width, part.height)),
                    color: tint,
                    ..default()
                },
                xy(
                    origin[0] - part.pivot[0] + part.width / 2.,
                    origin[1] - part.pivot[1] + part.height / 2.,
                    105.,
                ),
                OriginalUiArt,
            ));
        }
        // Source mc_icon is centred at(14,11.95), scale1.49948.
        if let (Some(image), Some((size, pivot))) = (
            ui.badges.get(&format!("gun{kind}")),
            ui.badge_geometry.get(&format!("gun{kind}")),
        ) {
            let k = 1.4994812;
            c.spawn((
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(size[0] * k, size[1] * k)),
                    color: tint,
                    ..default()
                },
                xy(
                    origin[0] + 14. - pivot[0] * k + size[0] * k / 2.,
                    origin[1] + 11.95 - pivot[1] * k + size[1] * k / 2.,
                    106.,
                ),
                OriginalUiArt,
            ));
        }
        if let Some(entity) = ui.source_field(c, id, "txt_type", name, origin, 106.1) {
            c.entity(entity)
                .insert(TextColor(Color::BLACK.with_alpha(if locked {
                    0.1
                } else {
                    1.
                })));
        }
        if !locked && !selected {
            ui.hits.push(Hit {
                rect: category_hit(y),
                action: Action::Category(Some(kind)),
            });
        }
    }
    if picker.is_some() {
        let full = ui
            .category
            .is_some_and(|kind| category_count(p, kind) >= profile::ITEM_TYPE_CAP);
        piece(ui, c, "inventory_category_1", [-0.5, 489.], 1., 105., false);
        if let Some(entity) = ui.source_field(
            c,
            "inventory_category_1",
            "txt_type",
            if full { "Inventory Full" } else { "Unequip" },
            [-0.5, 489.],
            106.1,
        ) {
            if full {
                c.entity(entity)
                    .insert(TextColor(rgb(0xff9900).with_alpha(0.7)));
            }
        }
        if let (Some(image), Some((size, pivot))) =
            (ui.badges.get("gun13"), ui.badge_geometry.get("gun13"))
        {
            let k = 1.4994812;
            c.spawn((
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(size[0] * k, size[1] * k)),
                    color: Color::WHITE.with_alpha(if full { 0.7 } else { 1. }),
                    ..default()
                },
                xy(
                    13.5 - pivot[0] * k + size[0] * k / 2.,
                    500.95 - pivot[1] * k + size[1] * k / 2.,
                    106.,
                ),
                OriginalUiArt,
            ));
        }
        if !full {
            ui.hits.push(Hit {
                rect: UNEQUIP_RECT,
                action: Action::PickerUnequip,
            });
        }
    }
}

pub(super) fn blueprint_hover(ui: &OriginalUi, pointer: Vec2, inside: bool) -> Option<usize> {
    if !inside {
        return None;
    }
    (0..5)
        .find(|&i| {
            let r = [605., 120. + i as f32 * 75., 190., 72.];
            pointer.x >= r[0]
                && pointer.x <= r[0] + r[2]
                && pointer.y >= r[1]
                && pointer.y <= r[1] + r[3]
        })
        .map(|i| ui.blueprint_page * 5 + i)
}

pub(super) fn workshop(
    ui: &mut OriginalUi,
    c: &mut Commands,
    p: &profile::Profile,
    pointer: Vec2,
    inside: bool,
) {
    let selected = ui.selected_item.and_then(|id| p.item(id));
    if selected.is_none() {
        piece(ui, c, "workshop_bench", [71.4, 166.15], 1., 105., false);
    }
    let early = p.completed_missions() < 3;
    let state = if early {
        4
    } else if selected.is_none() {
        2
    } else if selected.is_some_and(|i| i.stars() >= 5) {
        3
    } else {
        1
    };
    let id = format!("workshop_upgrade_{state}");
    if ui.upgrade_clip.is_none() {
        piece(ui, c, &id, [67.45, 330.5], 1., 110., false);
    }
    if let Some(item) = selected {
        // Keep the readable expanded information, backed by original ItemBox art.
        itembox_ui::draw(
            ui,
            c,
            "workshop",
            itembox_ui::Item::Gun(item.clone()),
            2,
            [1., 0., 0., 1.0000305, 144.45, 219.9],
            [0., 0.],
            None,
            true,
            false,
            false,
            None,
            None,
            Some(110.),
        );
        if state == 1 && ui.upgrade_clip.is_none() {
            let affordable = p.credits >= item.upgrade_cost();
            ui.source_field(
                c,
                &id,
                "txt_cost",
                format!("${}", item.upgrade_cost()),
                [67.45, 330.5],
                126.,
            );
            if let Some(entity) = ui.source_field(
                c,
                &id,
                "txt_updesc",
                if affordable {
                    format!("{:.0}% odds", item.upgrade_chance() * 100.)
                } else {
                    "Low Funds".into()
                },
                [67.45, 330.5],
                126.,
            ) {
                c.entity(entity).insert(TextColor(if affordable {
                    rgb(GOLD)
                } else {
                    rgb(0xff3300)
                }));
            }
            stars(ui, c, item.stars(), [86.65, 333.8, 110., 17.], 126.);
            if affordable {
                ui.hits.push(Hit {
                    rect: [72.9, 330.4, 132.3, 88.9],
                    action: Action::Upgrade,
                });
            }
        }
    }
    if !early {
        ui.hits.push(Hit {
            rect: [39., 119., 213., 191.],
            action: Action::Page("workshopInv"),
        });
    }
    let catalog = profile::weapon_catalog();
    let rows: Vec<_> = [1u8, 2, 0]
        .into_iter()
        .flat_map(|mode| {
            catalog.iter().enumerate().filter_map(move |(i, w)| {
                let m = if p.blueprints.contains(&w.id) {
                    1
                } else if p.built_blueprints.contains(&w.id) {
                    2
                } else {
                    0
                };
                (m == mode).then_some((i, m))
            })
        })
        .collect();
    let pages = rows.len().div_ceil(5).max(1);
    ui.blueprint_page = ui.blueprint_page.min(pages - 1);
    for (slot, (index, mode)) in rows
        .iter()
        .copied()
        .skip(ui.blueprint_page * 5)
        .take(5)
        .enumerate()
    {
        let origin = [687.05, 162.15 + slot as f32 * 75.];
        let id = format!("workshop_bp_{mode}_{index}");
        piece(ui, c, &id, origin, 1., 110., false);
        let rect = [610., origin[1] - 35., 176., 70.];
        if mode == 1 {
            ui.hits.push(Hit {
                rect,
                action: Action::Blueprint(catalog[index].id.clone()),
            });
            if inside && contains(rect, pointer) {
                let price = p.blueprint_price(&catalog[index].id).unwrap_or(0);
                ui_theme::tooltip(
                    c,
                    &ui.font_book,
                    pointer,
                    &format!("Blueprint {}", index + 1),
                    &format!("Build for ${price}"),
                    150.,
                );
            }
        }
    }
    ui.typed_text(
        c,
        format!("{} / {}", ui.blueprint_page + 1, pages),
        [657., 520., 83., 19.],
        &ui.font_book,
        12.,
        Color::WHITE,
        0,
        112.,
    );
    control(
        ui,
        c,
        [610., 520., 44., 22.],
        "<",
        Action::BlueprintPage(-1),
        pages > 1,
        112.,
    );
    control(
        ui,
        c,
        [744., 520., 44., 22.],
        ">",
        Action::BlueprintPage(1),
        pages > 1,
        112.,
    );
}
