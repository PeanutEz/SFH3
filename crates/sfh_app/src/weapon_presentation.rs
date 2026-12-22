//! ItemBox.InitGun display values, independent of simulation and saved state.
use crate::profile::WeaponItem;
use serde::Deserialize;
use std::{collections::HashMap, sync::OnceLock};

#[derive(Deserialize)]
struct Catalog {
    weapons: Vec<SourceWeapon>,
}
#[derive(Deserialize)]
struct SourceWeapon {
    id: String,
    name: String,
    custom_name: String,
    #[serde(rename = "type")]
    family: u8,
    damage: f64,
    clip_size: u32,
    accuracy: f64,
    rps: f64,
    extra: serde_json::Value,
    perfect: serde_json::Value,
    description: String,
    perfect_description: String,
    maximum_family_impact: f64,
}
fn catalog() -> &'static HashMap<String, SourceWeapon> {
    static CATALOG: OnceLock<HashMap<String, SourceWeapon>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str::<Catalog>(include_str!(
            "../../../assets/derived/scripts/weapon_variants.json"
        ))
        .expect("Original weapon presentation catalog")
        .weapons
        .into_iter()
        .map(|weapon| (weapon.id.clone(), weapon))
        .collect()
    })
}
fn stem(id: &str) -> String {
    id.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
/// ItemBox.InitGun: `stats.type == 4` (Stats_Guns.getGunType "Dual") selects
/// item frame "gun2", which draws two GunMC instances. The derived `icon_path`
/// texture of a dual weapon is that two-gun composition (converter:
/// tools/prepare_weapon_variants.py `dual_item_layers`), so every ItemBox-like
/// caller (inventory, store, loadout, GetItem, slot prize) shows both guns.
/// Blueprint frames place a single GunMC instead; see `single_icon_path`.
pub fn is_dual(id: &str) -> bool {
    catalog().get(id).is_some_and(|weapon| weapon.family == 4)
}
/// One-gun picture used by blueprint frames (GetItem blueprint/unlock and the
/// Menu workshop list), which never switch to ItemBox's "gun2" frame.
pub fn single_icon_path(id: &str, rarity: u8) -> String {
    if is_dual(id) {
        format!(
            "derived/images/weapon_variants_{}_r{}_single_icon.png",
            stem(id),
            rarity.min(5)
        )
    } else {
        icon_path(id, rarity)
    }
}
pub fn icon_path(id: &str, rarity: u8) -> String {
    format!(
        "derived/images/weapon_variants_{}_r{}_icon.png",
        stem(id),
        rarity.min(5)
    )
}
pub fn native_path(id: &str, rarity: u8) -> String {
    format!(
        "derived/sprites/weapon_variants_{}_r{}_native.png",
        stem(id),
        rarity.min(5)
    )
}
pub fn background_path(rarity: u8) -> String {
    format!(
        "derived/images/weapon_variants_background_r{}.png",
        rarity.min(5)
    )
}
pub fn stars_path(count: u32) -> String {
    format!("derived/images/weapon_variants_stars_{}.png", count.min(5))
}
pub fn rarity_name(rarity: u8) -> &'static str {
    [
        "NORMAL",
        "REFINED",
        "FLAWLESS",
        "CUSTOM",
        "BROKEN",
        "PROTOTYPE",
    ][rarity.min(5) as usize]
}
pub fn rarity_color(rarity: u8) -> u32 {
    [0x999999, 0x66ff99, 0x99ccff, 0xffff00, 0xcc9900, 0x9999ff][rarity.min(5) as usize]
}
pub fn name(id: &str, rarity: u8) -> String {
    catalog()
        .get(id)
        .map(|weapon| {
            if rarity == 3 {
                &weapon.custom_name
            } else {
                &weapon.name
            }
        })
        .cloned()
        .unwrap_or_else(|| id.into())
}

#[derive(Clone, Debug, PartialEq)]
pub struct WeaponPresentation {
    pub name: String,
    pub rarity_name: &'static str,
    pub rarity_color: u32,
    pub level: u32,
    pub stars: u32,
    pub dps: u64,
    pub dps_exact: f64,
    pub raw_stats: [f64; 4],
    pub impact_limit: f64,
    pub impact: u32,
    pub fire_rate: u32,
    pub accuracy: u32,
    pub ammo: u32,
    pub stat_fractions: [f32; 4],
    pub upgraded: [bool; 5],
    pub description: String,
    pub description_color: u32,
    pub price: u64,
    pub sell_price: u64,
    pub icon_path: String,
    pub background_path: String,
}
pub fn for_item(item: &WeaponItem) -> WeaponPresentation {
    let weapon = catalog().get(&item.weapon_id);
    let rarity = item.rarity.min(5);
    let number = |key: &str, default: f64| {
        weapon
            .and_then(|w| {
                if rarity == 3 {
                    w.perfect.get(key).or_else(|| w.extra.get(key))
                } else {
                    w.extra.get(key)
                }
            })
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(default)
    };
    let mut damage = number("dmg", weapon.map_or(0., |w| w.damage));
    let mut accuracy = number("aim", weapon.map_or(0., |w| w.accuracy));
    let mut rps = number("rps", weapon.map_or(0., |w| w.rps));
    let mut ammo = number("clipSize", weapon.map_or(0., |w| w.clip_size as f64)) as u32;
    let multiplier = [1., 1.03, 1.06, 1.1, 0.9, 0.95][rarity as usize];
    damage *= multiplier;
    accuracy *= multiplier;
    rps *= multiplier;
    if item.upgrades & 1 != 0 {
        damage *= 1.1;
    }
    if item.upgrades & 2 != 0 {
        rps *= 1.1;
    }
    if item.upgrades & 4 != 0 {
        accuracy *= 1.1;
    }
    if item.upgrades & 8 != 0 {
        ammo = (ammo as f64 * 1.3) as u32;
    }
    rps = rps.min(10.);
    accuracy = accuracy.min(99.);
    let level = item.level.clamp(1, 31);
    let scaled_damage = damage * (1. + (level as f64 - 1.) / 29. * 1.5);
    // Source Stats_Guns multiplies by level and then divides multiShots before
    // ItemBox computes DPS; its tooltip therefore intentionally shows per-ray DPS.
    let shots = number(
        "multiShots",
        if weapon.is_some_and(|w| w.family == 6) {
            5.
        } else {
            0.
        },
    );
    let dps = (scaled_damage / if shots > 0. { shots } else { 1. } * rps).ceil() as u64;
    let description = weapon
        .map(|w| {
            if rarity == 3 {
                w.perfect_description.clone()
            } else if rarity == 4 && w.family != 2 {
                "Chance to jam while firing".into()
            } else {
                w.description.clone()
            }
        })
        .unwrap_or_default();
    let description_color = if rarity == 3 {
        0xffff00
    } else if rarity == 4 && weapon.is_some_and(|w| w.family != 2) {
        0x990000
    } else {
        0x333333
    };
    let maximum = weapon.map_or(1., |w| w.maximum_family_impact * 1.2).max(1.);
    WeaponPresentation {
        name: name(&item.weapon_id, rarity),
        rarity_name: rarity_name(rarity),
        rarity_color: rarity_color(rarity),
        level: item.required_level(),
        stars: item.stars(),
        dps,
        dps_exact: scaled_damage / if shots > 0. { shots } else { 1. } * rps,
        raw_stats: [damage, rps, accuracy, ammo as f64],
        impact_limit: maximum,
        impact: damage.round() as u32,
        fire_rate: (rps * 3.).round() as u32,
        accuracy: accuracy.round() as u32,
        ammo,
        stat_fractions: [
            (damage / maximum).min(1.) as f32,
            (rps / 10.).min(1.) as f32,
            (accuracy / 99.).min(1.) as f32,
            (ammo as f64 / 100.).min(1.) as f32,
        ],
        upgraded: [1, 2, 4, 8, 16].map(|bit| item.upgrades & bit != 0),
        description,
        description_color,
        price: item.price(),
        sell_price: item.sell_price(),
        icon_path: icon_path(&item.weapon_id, rarity),
        background_path: background_path(rarity),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rehab_reference_matches_source_itembox_values_without_balance_changes() {
        let item = WeaponItem {
            id: 1,
            weapon_id: "Intervention".into(),
            level: 31,
            rarity: 3,
            upgrades: 31,
        };
        let shown = for_item(&item);
        assert_eq!(
            (
                &*shown.name,
                shown.level,
                shown.stars,
                shown.dps,
                shown.impact,
                shown.fire_rate,
                shown.accuracy,
                shown.ammo,
                shown.sell_price
            ),
            ("Rehab", 30, 5, 449, 73, 7, 99, 6, 3837)
        );
        assert_eq!(shown.description, "Extremely Low Detection");
        assert_eq!(shown.rarity_color, 0xffff00);
        assert_eq!(shown.upgraded, [true; 5]);
        assert!(shown.stat_fractions[0] > 0.86 && shown.stat_fractions[0] < 0.87);
    }
    #[test]
    fn rarity_text_colors_and_special_descriptions_follow_source_switch() {
        let source = include_str!("../../../SFH3_datas/scripts/Stats_Guns.as");
        for rarity in 0..6 {
            assert!(source.contains(&format!("txt.text = \"{}\"", rarity_name(rarity))));
            assert!(source.contains(&format!("txt.textColor = {}", rarity_color(rarity))));
        }
        let broken = for_item(&WeaponItem {
            id: 1,
            weapon_id: "Intervention".into(),
            level: 1,
            rarity: 4,
            upgrades: 0,
        });
        assert_eq!(broken.name, "Intervention");
        assert_eq!(broken.description, "Chance to jam while firing");
    }
    #[test]
    fn dual_weapon_icons_use_itembox_two_gun_frame_and_blueprints_keep_one_gun() {
        // ItemBox.InitGun places gun2 (behind) and a rotated gun for type 4.
        let item_box = include_str!("../../../SFH3_datas/scripts/ItemBox.as");
        for line in [
            "this.cont.item.gotoAndStop(\"gun2\");",
            "this.cont.item.gun.rotation = 8;",
            "this.cont.item.gun.x -= 15;",
            "this.cont.item.gun.y += 8;",
            "this.cont.item.gun2.reg_menu.x * this.cont.item.gun2.scaleX + 15;",
            "this.cont.item.gun2.reg_menu.y * this.cont.item.gun2.scaleY - 8;",
        ] {
            assert!(item_box.contains(line), "{line}");
        }
        let duals: Vec<_> = catalog()
            .values()
            .filter(|w| is_dual(&w.id))
            .map(|w| w.id.as_str())
            .collect();
        let mut sorted = duals.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, ["BM9", "FMG9", "Judge", "Sawed-Off", "Uzi"]);
        assert!(!is_dual("Intervention") && !is_dual("TAC 45"));
        assert_eq!(single_icon_path("TAC 45", 2), icon_path("TAC 45", 2));

        let variants: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/derived/scripts/weapon_variants.json"
        ))
        .unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for variant in variants["variants"].as_array().unwrap() {
            let id = variant["id"].as_str().unwrap();
            let rarity = variant["rarity"].as_u64().unwrap() as u8;
            let icon = &variant["icon"];
            assert_eq!(icon["texture"], icon_path(id, rarity).as_str());
            if !is_dual(id) {
                assert!(icon.get("layers").is_none() && variant.get("single_icon").is_none());
                continue;
            }
            let layers = icon["layers"].as_array().unwrap();
            let names: Vec<_> = layers
                .iter()
                .map(|l| l["instance"].as_str().unwrap())
                .collect();
            assert_eq!(names, ["gun2", "gun"], "{id}: gun2 is drawn behind gun");
            let m = |i: usize| -> Vec<f64> {
                layers[i]["matrix"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_f64().unwrap())
                    .collect()
            };
            let (back, front) = (m(0), m(1));
            // Script rotation 8 degrees on the authored ~1.989 scale; gun2 keeps
            // its authored ItemBox matrix (item clip symbol2345 frame "gun2").
            let angle = front[1].atan2(front[0]).to_degrees();
            assert!((angle - 8.).abs() < 1e-6, "{id}: {angle}");
            assert!((front[0].hypot(front[1]) - 1.9893).abs() < 1e-3);
            assert!(
                (back[0] - 1.84210205078125).abs() < 1e-9
                    && (back[1] + 0.0485382080078125).abs() < 1e-9
            );
            // Same reg_menu point: front = -reg*s_front - 15, back = -reg*s_back + 15.
            let s = [front[0].hypot(front[1]), back[0].hypot(back[1])];
            let reg_x = (back[4] - 15.) / -s[1];
            let reg_y = (back[5] + 8.) / -s[1];
            assert!((front[4] - (-reg_x * s[0] - 15.)).abs() < 1e-6, "{id}");
            assert!((front[5] - (-reg_y * s[0] + 8.)).abs() < 1e-6, "{id}");
            let single = single_icon_path(id, rarity);
            assert_eq!(variant["single_icon"]["texture"], single.as_str());
            let two = std::fs::read(root.join(icon_path(id, rarity))).unwrap();
            let one = std::fs::read(root.join(&single)).unwrap();
            assert_ne!(
                two, one,
                "{id} r{rarity}: ItemBox icon must differ from one gun"
            );
        }
    }
}
