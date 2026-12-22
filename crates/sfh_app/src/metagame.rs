//! Persistent original-game data and economics. Formulae are transcribed from
//! SD, UnitInfo, Stats_Classes, Stats_Guns, PostGame and GetItem.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct AttachmentDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub armor: bool,
    /// Stats_Perks type 0..9; `Stats_Perks.setType` turns it into the card tag.
    pub kind: u8,
    pub value: f64,
    /// Stats_Perks.lvlCost controls price; attachments have no equip-level gate.
    pub level_cost: f64,
}
impl AttachmentDefinition {
    pub fn price(&self) -> u64 {
        (70.0 + 930.0 / 29.0 * (self.level_cost - 1.0)) as u64
    }
    /// Stats_Perks.setType: the tag the source prints on the item card. Without
    /// it every mod read as a generic "MOD"/"GEAR" and looked like a hero skill.
    pub fn type_name(&self) -> &'static str {
        match self.kind {
            0 => "UTILITY",
            1 => "DEFENSIVE",
            2 => "OFFENSIVE",
            3 => "FLAW",
            4 => "TRAIT",
            5 => "ATTACHMENT",
            6 => "KILLSTREAK",
            7 => "LOCKED",
            9 => "POOP",
            _ => "",
        }
    }
    /// The source text colour for `type_name` (`setType` textColor).
    pub fn type_rgb(&self) -> u32 {
        match self.kind {
            0 => 0xffff00,
            1 => 0x99ccff,
            2 => 0xff3333,
            3 => 0xcc9900,
            4 => 0x66ff99,
            5 => 0x9999ff,
            6 => 0xff9933,
            7 => 0x999999,
            9 => 0xcc9900,
            _ => 0xffffff,
        }
    }
}
pub fn attachment_catalog() -> &'static [AttachmentDefinition] {
    static CATALOG: OnceLock<Vec<AttachmentDefinition>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        calls(
            include_str!("../../../SFH3_datas/scripts/Stats_Perks.as"),
            "         addItem(",
        )
        .into_iter()
        .filter_map(|a| {
            let armor = !unquote(a.get(3)?).is_empty();
            if a.first()? != "5" && !armor {
                return None;
            }
            Some(AttachmentDefinition {
                id: unquote(&a[1]),
                name: unquote(&a[if armor { 3 } else { 2 }]),
                description: unquote(&a[7]),
                armor,
                kind: a[0].parse().ok()?,
                value: a[4].parse().ok()?,
                level_cost: a[5].parse().ok()?,
            })
        })
        .collect()
    })
}
pub fn attachment_definition(id: &str) -> Option<&'static AttachmentDefinition> {
    attachment_catalog()
        .iter()
        .find(|a| a.id == id)
        .or_else(|| super::slot_machine::slot_equipment_definition(id))
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AttachmentItem {
    pub id: u64,
    pub perk_id: String,
}
impl AttachmentItem {
    pub fn definition(&self) -> Option<&'static AttachmentDefinition> {
        attachment_definition(&self.perk_id)
    }
    pub fn price(&self) -> u64 {
        self.definition().map_or(0, AttachmentDefinition::price)
    }
    pub fn sell_price(&self) -> u64 {
        self.price().div_ceil(2)
    }
    pub fn is_armor(&self) -> bool {
        self.definition().is_some_and(|a| a.armor)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DailyDescriptor {
    pub date: String,
    pub map_id: String,
    pub mode_id: String,
    pub score: u32,
    pub team1: usize,
    pub team2: usize,
}
pub fn daily_descriptor(date: &str) -> std::io::Result<DailyDescriptor> {
    let normalized = date.replace('-', "");
    let bad = || {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Daily date must be a valid YYYYMMDD calendar date",
        )
    };
    if date.contains('-')
        && (date.len() != 10
            || date.as_bytes().get(4) != Some(&b'-')
            || date.as_bytes().get(7) != Some(&b'-'))
    {
        return Err(bad());
    }
    if normalized.len() != 8 || !normalized.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let year = normalized[0..4].parse::<u32>().map_err(|_| bad())?;
    let month = normalized[4..6].parse::<usize>().map_err(|_| bad())?;
    let day = normalized[6..8].parse::<usize>().map_err(|_| bad())?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if year == 0 || !(1..=12).contains(&month) || day == 0 || day > days[month - 1] {
        return Err(bad());
    }
    let selector = day + month - 1;
    let mode = super::MODE_IDS[selector % super::MODE_IDS.len()];
    let teams = matches!(mode, "tdm" | "ctf" | "dom" | "tgg");
    let score = match mode {
        "dm" => 25,
        "ctf" => 10,
        "dom" => 150,
        _ => 50,
    };
    Ok(DailyDescriptor {
        date: normalized,
        map_id: super::MAP_IDS[selector % super::MAP_IDS.len()].into(),
        mode_id: mode.into(),
        score,
        team1: if teams { 5 } else { 1 },
        team2: if teams { 5 } else { 9 },
    })
}

#[derive(Clone, Debug)]
pub struct AchievementDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub target: Option<u64>,
    pub progress: String,
    pub unlock: Option<String>,
}
pub fn achievement_catalog() -> &'static [AchievementDefinition] {
    static CATALOG: OnceLock<Vec<AchievementDefinition>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let source = include_str!("../../../SFH3_datas/scripts/Stats_Achievements.as");
        let order = calls(source, "         achOrder.push(")
            .into_iter()
            .flatten()
            .map(|id| unquote(&id))
            .collect::<Vec<_>>();
        order
            .into_iter()
            .filter_map(|id| {
                let marker = format!("case \"{id}\":");
                let section = source.split(&marker).nth(1)?.split("break;").next()?;
                let text = |key: &str| {
                    let m = format!("ob.{key} = \"");
                    section
                        .split(&m)
                        .nth(1)
                        .and_then(|s| s.split('"').next())
                        .map(str::to_string)
                };
                let target = section
                    .split("ob.max = ")
                    .nth(1)
                    .and_then(|s| s.split(';').next())
                    .and_then(|s| s.trim().parse().ok());
                Some(AchievementDefinition {
                    id,
                    name: text("name").unwrap_or_default(),
                    description: text("desc").unwrap_or_default(),
                    target,
                    progress: text("progress").unwrap_or_default(),
                    unlock: text("unlock"),
                })
            })
            .collect()
    })
}

pub const CLASS_IDS: &[&str] = &["eng", "jug", "med", "gun", "eli", "mer", "sni", "nin"];

pub fn class_costumes(class_id: &str) -> &'static [u16] {
    match class_id {
        "eng" => &[81, 91],
        "eli" => &[21, 31],
        "jug" => &[121, 131],
        "mer" => &[141, 151],
        "sni" => &[101, 111],
        "nin" => &[61, 71],
        "med" => &[1, 11],
        "gun" => &[41, 51],
        "akq" => &[41, 51],
        _ => &[],
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct HeroAppearance {
    pub color: u8,
    pub head: u16,
    pub body: u16,
    pub face: u8,
    pub skin: u8,
    pub hair: u8,
}
impl HeroAppearance {
    pub fn valid_for(&self, hero: &HeroRecord) -> bool {
        (1..=6).contains(&self.color)
            && (1..=3).contains(&self.face)
            && (1..=8).contains(&self.skin)
            && (1..=13).contains(&self.hair)
            && hero.available_costumes().contains(&self.head)
            && hero.available_costumes().contains(&self.body)
    }
}

#[derive(Clone, Debug)]
pub struct WeaponDefinition {
    pub id: String,
    pub weapon_type: u8,
    pub cost_mod: f64,
    pub starter: bool,
}

/// Legacy IDs are retained by the compatibility arsenal API only.
pub fn source_weapon_id(id: &str) -> &str {
    match id {
        "Xm8a1" => "XM8A1",
        "Tac45" => "TAC 45",
        "HoneyBadger" => "Honey Badger",
        "Ak12" => "AK12",
        "FalOsw" => "FAL OSW",
        _ => id,
    }
}

// Split AS3 arguments without splitting arrays, objects or quoted strings.
fn arguments(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut depth, mut quoted, mut escaped) = (0, 0i32, false, false);
    for (i, c) in text.char_indices() {
        if quoted {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                quoted = false;
            }
        } else {
            match c {
                '"' => quoted = true,
                '[' | '{' | '(' => depth += 1,
                ']' | '}' | ')' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(text[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
        }
    }
    out.push(text[start..].trim());
    out
}
fn calls(source: &str, marker: &str) -> Vec<Vec<String>> {
    source
        .split(marker)
        .skip(1)
        .filter_map(|tail| {
            let end = tail.find(");")?;
            Some(
                arguments(&tail[..end])
                    .into_iter()
                    .map(str::to_string)
                    .collect(),
            )
        })
        .collect()
}
/// Decodes one ActionScript string literal argument. The decompiled source
/// escapes apostrophes and quotes (`"Enemies won\'t ..."`, `"\"Betsy\""`,
/// Stats_Perks.as:91,170); they must reach the UI as plain `'`/`"`.
fn unquote(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix('"').unwrap_or(s);
    let s = s.strip_suffix('"').unwrap_or(s);
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}
pub fn weapon_catalog() -> &'static [WeaponDefinition] {
    static CATALOG: OnceLock<Vec<WeaponDefinition>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        calls(
            include_str!("../../../SFH3_datas/scripts/Stats_Guns.as"),
            "         addItem(",
        )
        .into_iter()
        .filter_map(|a| {
            let weapon_type = a.first()?.parse::<u8>().ok()?;
            if weapon_type > 10 {
                return None;
            }
            Some(WeaponDefinition {
                weapon_type,
                id: unquote(a.get(1)?),
                cost_mod: a.get(4)?.parse().ok()?,
                starter: a.get(16).is_some_and(|x| x.contains("\"bp\":true")),
            })
        })
        .collect()
    })
}
pub fn weapon_definition(id: &str) -> Option<&'static WeaponDefinition> {
    weapon_catalog()
        .iter()
        .find(|w| w.id == source_weapon_id(id))
}
pub fn class_weapon_types(class: &str, secondary: bool) -> &'static [u8] {
    match (class, secondary) {
        ("eng", false) => &[3, 8],
        ("eli", false) => &[10, 9],
        ("jug", false) => &[9, 6],
        ("mer", false) => &[8, 7],
        ("sni", false) => &[5, 10],
        ("nin", false) => &[6, 4],
        ("med", false) => &[7, 3],
        ("gun", false) => &[4, 5],
        ("eng", true) => &[0, 1, 2],
        ("eli", true) => &[2, 0, 1],
        ("jug" | "mer", true) => &[1, 2],
        ("sni", true) => &[0, 2],
        ("nin", true) => &[2, 0],
        ("med", true) => &[1, 0],
        ("gun", true) => &[0, 1],
        ("akq", _) => &[2],
        _ => &[],
    }
}
pub fn default_weapon_id(class: &str, secondary: bool) -> &'static str {
    let kind = class_weapon_types(class, secondary)
        .first()
        .copied()
        .unwrap_or(3);
    weapon_catalog()
        .iter()
        .find(|w| w.weapon_type == kind)
        .map(|w| w.id.as_str())
        .unwrap_or("TAC 45")
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WeaponItem {
    pub id: u64,
    pub weapon_id: String,
    pub level: u32,
    pub rarity: u8,
    /// Damage, fire rate, accuracy, magazine, lower level requirement bits.
    pub upgrades: u8,
}
impl WeaponItem {
    pub fn stars(&self) -> u32 {
        (self.upgrades & 31).count_ones()
    }
    pub fn required_level(&self) -> u32 {
        self.level
            .saturating_sub(u32::from(self.upgrades & 16 != 0))
    }
    pub fn price(&self) -> u64 {
        // AS3 cost is uint: every multiplication truncates, including base curve.
        let l = self.level.clamp(1, 31) as f64 - 1.0;
        let mut cost = (70.0 + 930.0 / (29.0 * 29.0) * l * l) as u64;
        let rarity = match self.rarity {
            1 => 1.1,
            2 => 1.45,
            3 => 2.0,
            4 => 0.7,
            5 => 0.5,
            _ => 1.0,
        };
        cost = (cost as f64 * rarity) as u64;
        for (bit, multiplier) in [(1, 1.5), (2, 1.3), (4, 1.2), (8, 1.1), (16, 1.4)] {
            if self.upgrades & bit != 0 {
                cost = (cost as f64 * multiplier) as u64;
            }
        }
        cost
    }
    pub fn sell_price(&self) -> u64 {
        self.price().div_ceil(2)
    }
    pub fn upgrade_cost(&self) -> u64 {
        (self.price() as f64 * (0.4 + self.stars() as f64 * 0.4)).ceil() as u64
    }
    pub fn upgrade_chance(&self) -> f64 {
        [0.9, 0.85, 0.75, 0.6, 0.4, 0.0][self.stars() as usize]
    }
    pub fn rarity_name(&self) -> &'static str {
        match self.rarity {
            1 => "Refined",
            2 => "Flawless",
            3 => "Custom",
            4 => "Broken",
            5 => "Prototype",
            _ => "Normal",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HeroRecord {
    pub id: u64,
    pub name: String,
    pub class_id: String,
    pub level: u32,
    pub xp: f64,
    pub lifetime_xp: f64,
    pub status: u32,
    pub primary_item: Option<u64>,
    pub secondary_item: Option<u64>,
    #[serde(default)]
    pub weapon_mod: Option<u64>,
    #[serde(default)]
    pub armor_mod: Option<u64>,
    pub trait_id: String,
    pub flaw: String,
    pub streak: String,
    pub skills: Vec<String>,
    pub perk_choices: [[String; 2]; 3],
    /// 0 is unselected; choices are 1 and 2, unlocked at levels 5,10,15.
    pub selected_perks: [u8; 3],
    #[serde(default)]
    pub color: u8,
    #[serde(default)]
    pub head: u16,
    #[serde(default)]
    pub body: u16,
    #[serde(default)]
    pub face: u8,
    #[serde(default)]
    pub skin: u8,
    #[serde(default)]
    pub hair: u8,
    /// Original named hero's costume stays selectable after customization.
    #[serde(default)]
    pub unique_costume: Option<u16>,
}
impl HeroRecord {
    pub fn appearance(&self) -> HeroAppearance {
        HeroAppearance {
            color: self.color,
            head: self.head,
            body: self.body,
            face: self.face,
            skin: self.skin,
            hair: self.hair,
        }
    }
    pub fn available_costumes(&self) -> Vec<u16> {
        let mut costumes = class_costumes(&self.class_id).to_vec();
        if let Some(unique) = self.unique_costume {
            if !costumes.contains(&unique) {
                costumes.push(unique);
            }
        }
        costumes
    }
    pub(super) fn apply_appearance(&mut self, appearance: HeroAppearance) {
        self.color = appearance.color;
        self.head = appearance.head;
        self.body = appearance.body;
        self.face = appearance.face;
        self.skin = appearance.skin;
        self.hair = appearance.hair;
    }
    pub fn next_exp(&self) -> u64 {
        super::next_level_exp(self.level)
    }
    pub fn stat_multiplier(&self, captain: bool) -> f32 {
        match self.status {
            301.. => {
                if captain {
                    1.15
                } else {
                    1.0
                }
            }
            201..=300 => 0.8,
            101..=200 => 0.5,
            _ => 0.01,
        }
    }
    /// UnitInfo.hasUpgrade >= 0: a perk tier reached at level 5/10/15 is
    /// still unchosen (Menu.as:921,973-974).
    pub fn has_pending_perk(&self) -> bool {
        (0..3).any(|tier| self.level >= (tier as u32 + 1) * 5 && self.selected_perks[tier] == 0)
    }
    pub(super) fn rebuild_skills(&mut self) {
        self.skills.clear();
        for tier in 0..3 {
            let selection = self.selected_perks[tier];
            if self.level >= (tier as u32 + 1) * 5 && (1..=2).contains(&selection) {
                self.skills
                    .push(self.perk_choices[tier][selection as usize - 1].clone());
            }
        }
    }
    pub fn has_skill(&self, id: &str) -> bool {
        self.trait_id == id || self.flaw == id || self.skills.iter().any(|s| s == id)
    }
    pub(super) fn add_xp(&mut self, amount: f64) {
        let amount = amount.max(0.0).min(self.next_exp() as f64);
        self.xp += amount;
        self.lifetime_xp += amount;
        while self.level < 30 && self.xp > self.next_exp() as f64 {
            self.xp -= self.next_exp() as f64;
            self.level += 1;
        }
        if self.level == 30 {
            self.xp = self.xp.min(self.next_exp() as f64);
        }
        self.rebuild_skills();
    }
}
pub(super) fn random(state: &mut u64) -> f64 {
    if *state == 0 {
        *state = 0xa0761d6478bd642f;
    }
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 11) as f64 / ((1u64 << 53) as f64)
}
fn pick<'a>(state: &mut u64, values: &'a [&'a str]) -> &'a str {
    values[(random(state) * values.len() as f64) as usize]
}
pub(super) fn new_hero(id: u64, class: &str, name: &str, rng: &mut u64) -> HeroRecord {
    generate_hero(id, class, name, rng, id != 1)
}

/// Stats_Classes.newHero gives starter2 and named recruits fixed perk choices.
/// They still make the initial appearance draws before entering the template.
pub(super) fn new_fixed_recruit(id: u64, rng: &mut u64) -> HeroRecord {
    generate_hero(id, "eng", "", rng, false)
}

fn generate_hero(
    id: u64,
    class: &str,
    name: &str,
    rng: &mut u64,
    random_perks: bool,
) -> HeroRecord {
    let (traits, streaks, categories): (&[&str], &[&str], [usize; 3]) = match class {
        "eli" => (&["coating", "energy"], &["firebeam", "icebeam"], [2, 0, 1]),
        "jug" => (&["deflect", "bomb"], &["mirror", "element"], [1, 0, 1]),
        "mer" => (&["proof", "bomb"], &["akimbo", "betsy"], [1, 2, 1]),
        "sni" => (&["magnet", "assist"], &["aimbot", "wallhack"], [2, 0, 2]),
        "nin" => (&["stealth", "dodge"], &["shuriken", "smoke"], [2, 1, 2]),
        "med" => (&["aura", "love"], &["armor", "heal"], [0, 1, 0]),
        "gun" | "akq" => (
            &["gunplay", "inspire"],
            &["critboost", "rofboost"],
            [0, 2, 0],
        ),
        _ => (
            &["turret1", "turret2"],
            &["rockettur", "dualtur"],
            [0, 1, 2],
        ),
    };
    let perks = calls(
        include_str!("../../../SFH3_datas/scripts/Stats_Perks.as"),
        "         addItem(",
    );
    // Stats_Classes.newHero: name, trait, flaw, streak, appearance; only then
    // UnitInfo.RandomPerks. Keep these independent draws on the saved stream.
    let random_names = calls(
        include_str!("../../../SFH3_datas/scripts/MatchSettings.as"),
        "         heroNames.push(",
    )
    .into_iter()
    .flatten()
    .map(|name| unquote(&name))
    .collect::<Vec<_>>();
    let generated_name = random_names[(random(rng) * random_names.len() as f64) as usize].clone();
    let trait_id = pick(rng, traits).to_string();
    let flaws: Vec<_> = perks.iter().filter(|a| a[0] == "3").collect();
    let flaw = unquote(&flaws[(random(rng) * flaws.len() as f64) as usize][1]);
    let streak = pick(rng, streaks).to_string();
    let color = 1 + (random(rng) * 6.) as u8;
    let face = 1 + (random(rng) * 3.) as u8;
    let skin = 1 + (random(rng) * 8.) as u8;
    let hair = 1 + (random(rng) * 12.) as u8;
    let head = class_costumes(class)[(random(rng) * 2.) as usize];
    let body = class_costumes(class)[(random(rng) * 2.) as usize];
    let mut used = vec![flaw.clone()];
    let mut choices: [[String; 2]; 3] = Default::default();
    for tier in 0..if random_perks { 3 } else { 0 } {
        let pool: Vec<_> = perks
            .iter()
            .filter(|a| a[0] == categories[tier].to_string())
            .collect();
        for choice in &mut choices[tier] {
            loop {
                let perk = pool[(random(rng) * pool.len() as f64) as usize];
                let pid = unquote(&perk[1]);
                // UnitInfo.as:182-197 seeds perkList with itemOb[flaw].clash,
                // which is "" for every flaw, so flaws exclude no perk.
                if used.contains(&pid) {
                    continue;
                }
                used.push(pid.clone());
                *choice = pid;
                break;
            }
        }
    }
    let mut hero = HeroRecord {
        id,
        name: if name.trim().is_empty() {
            generated_name
        } else {
            name.chars().take(32).collect()
        },
        class_id: class.into(),
        level: 1,
        xp: 0.0,
        lifetime_xp: 0.0,
        status: 400,
        primary_item: None,
        secondary_item: None,
        weapon_mod: None,
        armor_mod: None,
        trait_id,
        flaw,
        streak,
        skills: vec![],
        perk_choices: choices,
        selected_perks: [0; 3],
        color,
        face,
        skin,
        hair,
        head,
        body,
        unique_costume: None,
    };
    if id == 1 {
        hero.name = "Wesley".into();
        hero.class_id = "eng".into();
        hero.trait_id = "tired1".into();
        hero.flaw = "detect0".into();
        hero.streak = "aimbot".into();
        hero.perk_choices = [
            ["gold1".into(), "exp1".into()],
            ["regen1".into(), "regen2".into()],
            ["aim1".into(), "aim3".into()],
        ];
        hero.apply_appearance(HeroAppearance {
            color: 3,
            head: 81,
            body: 81,
            face: 3,
            skin: 2,
            hair: 13,
        });
    }
    hero
}

pub(super) fn apply_unique_hero(hero: &mut HeroRecord, unique_id: &str) {
    let source = include_str!("../../../SFH3_datas/scripts/Stats_Classes.as");
    let marker = format!("case \"{unique_id}\":");
    let Some(section) = source
        .split(&marker)
        .nth(1)
        .and_then(|s| s.split("break;").next())
    else {
        return;
    };
    hero.class_id = unique_id.trim_start_matches('$').into();
    for (property, target) in [
        ("name", &mut hero.name),
        ("trait", &mut hero.trait_id),
        ("flaw", &mut hero.flaw),
        ("streak", &mut hero.streak),
    ] {
        let assignment = format!("unitInfo.{property} = \"");
        if let Some(value) = section
            .split(&assignment)
            .nth(1)
            .and_then(|s| s.split('"').next())
        {
            *target = value.into();
        }
    }
    for (tier, call) in calls(section, "unitInfo.perks.push(")
        .iter()
        .take(3)
        .enumerate()
    {
        let values = arguments(call[0].trim().trim_start_matches('[').trim_end_matches(']'));
        if values.len() >= 2 {
            hero.perk_choices[tier] = [unquote(values[0]), unquote(values[1])];
        }
    }
    apply_template_appearance(hero, section);
}

fn apply_template_appearance(hero: &mut HeroRecord, section: &str) {
    for statement in section.split(';') {
        let Some((left, right)) = statement.rsplit_once('=') else {
            continue;
        };
        let expression = right.trim();
        let value = expression.parse::<u16>().ok().or_else(|| {
            if expression.contains(".frames[") {
                let index = expression
                    .split(".frames[")
                    .nth(1)?
                    .split(']')
                    .next()?
                    .parse::<usize>()
                    .ok()?;
                class_costumes(&hero.class_id).get(index).copied()
            } else {
                None
            }
        });
        let Some(value) = value else {
            continue;
        };
        for (field, target) in [("head", &mut hero.head), ("body", &mut hero.body)] {
            if left.contains(&format!("unitInfo.{field}")) {
                *target = value;
            }
        }
        for (field, target) in [
            ("color", &mut hero.color),
            ("face", &mut hero.face),
            ("skin", &mut hero.skin),
            ("hair", &mut hero.hair),
        ] {
            if left.contains(&format!("unitInfo.{field}")) {
                *target = value as u8;
            }
        }
    }
    if !class_costumes(&hero.class_id).contains(&hero.head) {
        hero.unique_costume = Some(hero.head);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourceHeroTemplate {
    pub hero: HeroRecord,
    pub primary: WeaponItem,
    pub secondary: WeaponItem,
    pub weapon_mod: Option<String>,
    pub armor_mod: Option<String>,
}
/// Deterministic factory for Stats_Classes.newHero plus setupLevelStats. It does
/// not mutate a profile or consume the shop/reward RNG. Pass a match-derived seed.
pub fn source_hero_template(
    class_id: &str,
    specific: &str,
    name: &str,
    level: u32,
    seed: u64,
) -> std::io::Result<SourceHeroTemplate> {
    let source = include_str!("../../../SFH3_datas/scripts/Stats_Classes.as");
    let marker = format!("case \"{specific}\":");
    let section = if specific.is_empty() {
        ""
    } else {
        source
            .split(&marker)
            .nth(1)
            .and_then(|s| s.split("break;").next())
            .unwrap_or("")
    };
    let override_class = section
        .split("unitInfo.cls = \"")
        .nth(1)
        .and_then(|s| s.split('"').next());
    let class = override_class.unwrap_or(if CLASS_IDS.contains(&specific) {
        specific
    } else if class_id.is_empty() {
        "eng"
    } else {
        class_id
    });
    if !CLASS_IDS.contains(&class) && class != "akq" {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Unknown source hero class",
        ));
    }
    let mut rng = seed;
    let mut hero = new_hero(0, class, name, &mut rng);
    if specific.starts_with('$') {
        apply_unique_hero(&mut hero, specific);
    } else {
        for (property, target) in [
            ("name", &mut hero.name),
            ("trait", &mut hero.trait_id),
            ("flaw", &mut hero.flaw),
            ("streak", &mut hero.streak),
        ] {
            // Multiple assignments preserve AS3's last-write behavior (Wesley).
            let assignment = format!("unitInfo.{property} = \"");
            for value in section
                .split(&assignment)
                .skip(1)
                .filter_map(|s| s.split('"').next())
            {
                *target = value.into();
            }
        }
        for (tier, call) in calls(section, "unitInfo.perks.push(")
            .iter()
            .take(3)
            .enumerate()
        {
            let values = arguments(call[0].trim().trim_start_matches('[').trim_end_matches(']'));
            if values.len() >= 2 {
                hero.perk_choices[tier] = [unquote(values[0]), unquote(values[1])];
            }
        }
        apply_template_appearance(&mut hero, section);
    }
    if section.contains("UT.randEl(MatchSettings.evilNames)") {
        let names = calls(
            include_str!("../../../SFH3_datas/scripts/MatchSettings.as"),
            "         evilNames.push(",
        )
        .into_iter()
        .flatten()
        .map(|s| unquote(&s))
        .collect::<Vec<_>>();
        if !names.is_empty() {
            hero.name = names[(random(&mut rng) * names.len() as f64) as usize].clone();
        }
    }
    let elemental = specific
        .strip_prefix("eEli")
        .and_then(|n| n.parse::<usize>().ok())
        .filter(|n| *n < 5);
    if let Some(index) = elemental {
        hero.color = [2, 6, 5, 1, 3][index];
    }
    hero.level = level.clamp(1, 35);
    hero.rebuild_skills();
    let make_gun = |id: String, rarity: u8, rng: &mut u64| {
        let mut upgrades = 0;
        for bit in 0..5 {
            if random(rng) < 0.1 {
                upgrades |= 1 << bit;
            }
        }
        WeaponItem {
            id: 0,
            weapon_id: id,
            level: level.clamp(1, 35),
            rarity,
            upgrades,
        }
    };
    let mut guns = Vec::new();
    let random_equipment = section.contains("randEquips = true");
    for secondary in [false, true] {
        let slot = if secondary { "secondary" } else { "primary" };
        let expression = section
            .split(&format!("unitInfo.{slot} = "))
            .nth(1)
            .and_then(|s| s.split(';').next())
            .unwrap_or("");
        let explicit = if expression.starts_with("new GunInfo(\"") {
            let params = expression
                .trim_start_matches("new GunInfo(")
                .trim_end_matches(')');
            let args = arguments(params);
            Some((
                unquote(args[0]),
                args.get(2).and_then(|r| r.parse::<u8>().ok()).unwrap_or(0),
            ))
        } else {
            None
        };
        let (id, rarity) = if let Some(fixed) = explicit {
            fixed
        } else if !secondary && elemental.is_some() {
            let pool = weapon_catalog()
                .iter()
                .filter(|w| w.weapon_type == 10)
                .collect::<Vec<_>>();
            (pool[elemental.unwrap()].id.clone(), 0)
        } else if random_equipment || expression.contains("getRandomWeapon") {
            let types = class_weapon_types(&hero.class_id, secondary);
            let kind = types[(random(&mut rng) * types.len() as f64) as usize];
            let pool = weapon_catalog()
                .iter()
                .filter(|w| w.weapon_type == kind)
                .collect::<Vec<_>>();
            let id = pool[(random(&mut rng) * pool.len() as f64) as usize]
                .id
                .clone();
            // SD.randAiRarity has 30 entries: 16x0, 8x1, 4x2, 2x3.
            let roll = (random(&mut rng) * 30.0) as u32;
            let rarity = match roll {
                0..=15 => 0,
                16..=23 => 1,
                24..=27 => 2,
                _ => 3,
            };
            (id, rarity)
        } else {
            (default_weapon_id(&hero.class_id, secondary).into(), 0)
        };
        guns.push(make_gun(id, rarity, &mut rng));
    }
    let mut mods = Vec::new();
    for armor in [false, true] {
        let assignment = if armor {
            "unitInfo.armorMod = UT.randEl"
        } else {
            "unitInfo.weaponMod = UT.randEl"
        };
        if random_equipment || section.contains(assignment) {
            let pool = attachment_catalog()
                .iter()
                .filter(|a| a.armor == armor)
                .collect::<Vec<_>>();
            let id = pool[(random(&mut rng) * pool.len() as f64) as usize]
                .id
                .clone();
            hero.skills.push(id.clone());
            mods.push(Some(id));
        } else {
            mods.push(None);
        }
    }
    if section.contains("unitInfo.extra.skills =") {
        if let Some(extra) = section
            .split("unitInfo.extra.skills =")
            .nth(1)
            .and_then(|s| s.split(';').next())
            .and_then(|s| serde_json::from_str::<serde_json::Value>(s.trim()).ok())
        {
            if let Some(skills) = extra.as_object() {
                for id in skills.keys() {
                    if !hero.skills.contains(id) {
                        hero.skills.push(id.clone());
                    }
                }
            }
        }
    }
    Ok(SourceHeroTemplate {
        hero,
        primary: guns.remove(0),
        secondary: guns.remove(0),
        weapon_mod: mods.remove(0),
        armor_mod: mods.remove(0),
    })
}

#[derive(Clone, Debug)]
pub(super) struct MissionRewards {
    pub challenge: bool,
    pub team1: usize,
    pub rewards: [String; 3],
}
pub(super) fn mission_rewards() -> &'static [MissionRewards] {
    static REWARDS: OnceLock<Vec<MissionRewards>> = OnceLock::new();
    REWARDS.get_or_init(|| {
        let src = include_str!("../../../SFH3_datas/scripts/Stats_Missions.as");
        let pool: Vec<String> = calls(src, "         rewards.push(")
            .into_iter()
            .flatten()
            .map(|x| unquote(&x))
            .collect();
        // Stats_Missions.addItem: rotating missions (empty mode) take
        // maps[iMap].mode and force team1 = 1 when that mode has no teams.
        let rotation: Vec<&str> = src
            .split("maps = [];")
            .nth(1)
            .unwrap_or("")
            .split("\"mode\":\"")
            .skip(1)
            .filter_map(|part| part.split('"').next())
            .collect();
        let mut rotation = rotation.into_iter();
        let mut missions: Vec<_> = calls(src, "         addItem(")
            .into_iter()
            .filter_map(|a| {
                let rotating = unquote(a.get(1)?).is_empty();
                let solo = rotating
                    && rotation.next().is_some_and(|mode| {
                        !matches!(mode, "tdm" | "ctf" | "dom" | "tgg" | "telim")
                    });
                let r = arguments(
                    a.get(6)?
                        .trim()
                        .trim_start_matches('[')
                        .trim_end_matches(']'),
                );
                Some(MissionRewards {
                    challenge: !unquote(a.first()?).is_empty(),
                    team1: if solo {
                        1
                    } else {
                        a.get(4)?.trim().parse().ok()?
                    },
                    rewards: std::array::from_fn(|i| {
                        unquote(r.get(i).copied().unwrap_or("random2"))
                    }),
                })
            })
            .collect();
        let mut next = 0;
        for tier in 0..3 {
            for mission in &mut missions {
                if mission.rewards[tier] == "0" {
                    mission.rewards[tier] = pool.get(next).cloned().unwrap_or("random2".into());
                    next += 1;
                }
            }
        }
        missions
    })
}
pub fn mission_level(mission: usize, difficulty: u8) -> u32 {
    match difficulty {
        2 => ((mission + 1) as f64 * 0.3).ceil() as u32 + 10,
        3 => 30,
        _ => ((mission + 1) as f64 * 0.3).ceil() as u32,
    }
}
