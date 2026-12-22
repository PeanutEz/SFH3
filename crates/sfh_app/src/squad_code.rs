//! SD.createSquadCode/readSquadCode: 23 source-index fields per soldier.
use super::{ClassId, HeroConfig, profile};
use std::io;

const CLASSES: [&str; 9] = [
    "eng", "eli", "jug", "mer", "sni", "nin", "med", "gun", "akq",
];
fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "Invalid squad code: copy the complete SFH3[...] code",
    )
}
fn perks(kind: i32) -> Vec<String> {
    include_str!("../../../SFH3_datas/scripts/Stats_Perks.as")
        .lines()
        .filter_map(|line| {
            let tail = line.trim().strip_prefix("addItem(")?;
            let (ty, rest) = tail.split_once(',')?;
            let fields: Vec<_> = rest.split('"').collect();
            let ty: i32 = ty.parse().ok()?;
            let armor = fields.get(5).is_some_and(|s| !s.is_empty());
            ((kind == 8 && armor)
                || (kind == 0 && (0..=2).contains(&ty))
                || (kind != 0 && kind != 8 && kind == ty))
                .then(|| fields[1].to_string())
        })
        .collect()
}
fn index(list: &[String], id: &str) -> io::Result<i32> {
    if id == "none" || id.is_empty() {
        return Ok(-1);
    }
    list.iter()
        .position(|v| v == id)
        .map(|v| v as i32)
        .ok_or_else(invalid)
}
fn resolve(list: &[String], value: i32, optional: bool) -> io::Result<String> {
    if optional && value == -1 {
        return Ok("none".into());
    }
    usize::try_from(value)
        .ok()
        .and_then(|i| list.get(i))
        .cloned()
        .ok_or_else(invalid)
}
fn glyph(value: i32) -> io::Result<char> {
    char::from_u32((value + 36) as u32)
        .map(|c| if c == '<' { '!' } else { c })
        .ok_or_else(invalid)
}
pub fn encode(profile: &profile::Profile) -> io::Result<String> {
    let mut fields = Vec::new();
    let guns: Vec<_> = profile::weapon_catalog()
        .iter()
        .map(|g| g.id.clone())
        .collect();
    let mut count = 0;
    for hero in profile
        .squad
        .iter()
        .filter_map(|id| profile.hero(*id))
        .take(5)
    {
        count += 1;
        fields.extend([
            CLASSES
                .iter()
                .position(|id| *id == hero.class_id)
                .ok_or_else(invalid)? as i32,
            hero.level as i32,
            index(&perks(3), &hero.flaw)?,
            index(&perks(6), &hero.streak)?,
        ]);
        for tier in 0..3 {
            let choice = hero.selected_perks[tier];
            let id = if (1..=2).contains(&choice) {
                &hero.perk_choices[tier][choice as usize - 1]
            } else {
                "none"
            };
            fields.push(index(&perks(0), id)?);
        }
        let defaults = HeroConfig::for_class(ClassId::from_id(&hero.class_id).ok_or_else(invalid)?);
        for (item, default) in [
            (hero.primary_item, defaults.primary),
            (hero.secondary_item, defaults.secondary),
        ] {
            let item = item.and_then(|id| profile.item(id));
            fields.push(index(
                &guns,
                item.map_or(default.name(), |g| g.weapon_id.as_str()),
            )?);
            fields.push(item.map_or(1, |g| g.level) as i32);
            fields.push(item.map_or(0, |g| g.rarity) as i32);
        }
        let attachment = |id: Option<u64>| {
            profile
                .attachments
                .iter()
                .find(|a| Some(a.id) == id)
                .map_or("none", |a| a.perk_id.as_str())
        };
        // SlotMachine can grant perkAr entries without iTypeArmor. Flash's
        // cc(num:int) coerces that missing property to zero in the share code.
        let armor = attachment(hero.armor_mod);
        let armor_index = index(&perks(8), armor).or_else(|_| {
            profile::attachment_definition(armor)
                .filter(|d| d.armor)
                .map(|_| 0)
                .ok_or_else(invalid)
        })?;
        fields.extend([
            index(&perks(5), attachment(hero.weapon_mod))?,
            armor_index,
            hero.face as i32,
            hero.skin as i32,
            hero.hair as i32,
            hero.color as i32,
            i32::from(hero.head / 10),
            i32::from(hero.head % 10),
            i32::from(hero.body / 10),
            i32::from(hero.body % 10),
        ]);
    }
    if count == 0 {
        return Err(invalid());
    }
    let checksum = 10000 - fields.iter().sum::<i32>();
    if !(0..10000).contains(&checksum) {
        return Err(invalid());
    }
    let mut code = format!("SFH3[{}", glyph(count)?);
    for digit in format!("{checksum:04}").bytes() {
        code.push(glyph(i32::from(digit - b'0'))?);
    }
    for value in fields {
        code.push(glyph(value)?);
    }
    code.push(']');
    Ok(code)
}
pub fn decode(code: &str) -> io::Result<Vec<HeroConfig>> {
    let body = code
        .trim()
        .strip_prefix("SFH3[")
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(invalid)?;
    let values: Vec<i32> = body
        .chars()
        .map(|c| if c == '!' { '<' } else { c } as i32 - 36)
        .collect();
    let count = *values.first().ok_or_else(invalid)?;
    if !(1..=5).contains(&count) || values.len() != 5 + count as usize * 23 {
        return Err(invalid());
    }
    if !values[1..5].iter().all(|d| (0..=9).contains(d)) {
        return Err(invalid());
    }
    let expected = 10000 - values[1..5].iter().fold(0, |n, d| n * 10 + d);
    if values[5..].iter().sum::<i32>() != expected {
        return Err(invalid());
    }
    let guns: Vec<_> = profile::weapon_catalog()
        .iter()
        .map(|g| g.id.clone())
        .collect();
    values[5..]
        .as_chunks::<23>()
        .0
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let class = usize::try_from(v[0])
                .ok()
                .and_then(|i| CLASSES.get(i))
                .and_then(|id| ClassId::from_id(id))
                .ok_or_else(invalid)?;
            if !(1..=30).contains(&v[1])
                || ![v[8], v[11]].iter().all(|n| (1..=31).contains(n))
                || ![v[9], v[12]].iter().all(|n| (0..=5).contains(n))
                || !(1..=3).contains(&v[15])
                || !(1..=8).contains(&v[16])
                || !(1..=13).contains(&v[17])
                || !(1..=6).contains(&v[18])
                || ![v[19], v[21]].iter().all(|n| (0..=19).contains(n))
                || ![v[20], v[22]].iter().all(|n| (0..=9).contains(n))
            {
                return Err(invalid());
            }
            let mut hero = HeroConfig::for_class(class);
            // SD.readSquadCode creates UnitInfo without a trait, readiness or upgrades.
            hero.trait_id = None;
            hero.name = format!("EnemySquad {}", i + 1);
            hero.level = v[1] as u32;
            hero.streak = Some(resolve(&perks(6), v[3], false)?);
            hero.skills = vec![resolve(&perks(3), v[2], false)?];
            for &value in &v[4..7] {
                hero.skills.push(resolve(&perks(0), value, true)?);
            }
            hero.skills.push(resolve(&perks(5), v[13], true)?);
            hero.skills.push(resolve(&perks(8), v[14], true)?);
            hero.primary = super::weapon_id(&resolve(&guns, v[7], false)?);
            hero.secondary = super::weapon_id(&resolve(&guns, v[10], false)?);
            hero.primary_level = v[8] as u32;
            hero.primary_rarity = v[9] as u8;
            hero.secondary_level = v[11] as u32;
            hero.secondary_rarity = v[12] as u8;
            hero.face = v[15] as u32;
            hero.skin = v[16] as u32;
            hero.hair = v[17] as u32;
            hero.color = v[18] as u32;
            hero.head_frame = (v[19] * 10 + v[20]) as u32;
            hero.body_frame = (v[21] * 10 + v[22]) as u32;
            if hero.head_frame == 0 || hero.body_frame == 0 {
                return Err(invalid());
            }
            Ok(hero)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_format_roundtrip_and_corruption_rejection() {
        let mut p = profile::Profile::default();
        p.heroes[0].level = 24;
        p.heroes[0].color = 6;
        let code = encode(&p).unwrap();
        assert_eq!(code.chars().count(), 34);
        assert!(!code.contains('<'));
        let decoded = decode(&code).unwrap();
        assert_eq!(decoded[0].level, 24);
        assert_eq!(decoded[0].class, ClassId::Engineer);
        assert_eq!(decoded[0].color, 6);
        assert!(decoded[0].trait_id.is_none());
        assert_eq!(
            decoded[0].primary,
            HeroConfig::for_class(ClassId::Engineer).primary
        );
        assert!(decode(&code.replace("SFH3", "SFH2")).is_err());
        let mut corrupt = code.clone().into_bytes();
        corrupt[13] += 1;
        assert!(decode(std::str::from_utf8(&corrupt).unwrap()).is_err());
        for len in 0..code.len() {
            assert!(decode(&code[..len]).is_err());
        }
        assert!(decode("SFH3[💣]").is_err());
    }
    #[test]
    fn full_squad_equipment_and_cosmetics_reach_custom_roster_only() {
        let mut p = profile::Profile::default();
        for i in 1..5 {
            let mut hero = p.heroes[0].clone();
            hero.id = i + 1;
            hero.class_id = CLASSES[i as usize].into();
            hero.level = 30;
            hero.head = 191;
            hero.body = 191;
            hero.skin = 8;
            hero.face = 3;
            hero.hair = 13;
            p.heroes.push(hero);
            p.squad.push(i + 1);
        }
        let decoded = decode(&encode(&p).unwrap()).unwrap();
        assert_eq!(decoded.len(), 5);
        assert_eq!(decoded[4].class.id(), "sni");
        assert_eq!(decoded[4].head_frame, 191);
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut menu = super::super::Frontend::load(&root, &p, &super::super::Options::default());
        menu.custom.squad_code = encode(&p).unwrap();
        menu.custom.use_squad_code = true;
        let roster = super::super::mission_runtime::roster(&menu, &p, 1, 5);
        assert_eq!(roster[5].name, "EnemySquad 5");
        assert_eq!(roster[5].level, 30);
        menu.campaign = true;
        assert_ne!(
            super::super::mission_runtime::roster(&menu, &p, 1, 1)[1].name,
            "EnemySquad 1"
        );
    }
}
