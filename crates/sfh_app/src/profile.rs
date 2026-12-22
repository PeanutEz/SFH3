//! Versioned, atomic local progression, roster, inventory and original economics.
//! Legacy aggregate match rewards remain compatible; record_squad_match accepts
//! actual per-hero combat XP and applies the source's sharing and skill modifiers.

#[path = "metagame.rs"]
mod metagame;
pub use metagame::*;
#[path = "slot_machine.rs"]
mod slot_machine;
pub use slot_machine::*;

use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const SAVE_VERSION: u32 = 4;
pub const HERO_NAME_MAX: usize = 16;
pub const MAX_FUNDS: u64 = 999_999;
/// GetItem.as:686-711: at most 24 unequipped guns of each type.
pub const ITEM_TYPE_CAP: usize = 24;
/// Stats_Guns.getGunType
pub const GUN_TYPE_NAMES: [&str; 14] = [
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
    "Attachment",
    "Equipment",
    "Poop",
];
fn full_error(weapon_type: u8) -> io::Error {
    invalid(&format!(
        "Your {} inventory is full. Make room first.",
        GUN_TYPE_NAMES
            .get(weapon_type as usize)
            .unwrap_or(&"weapon")
    ))
}

/// One GetItem.InitItem popup (`get`/`unlock` frames).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RewardNotice {
    /// Legacy notice for an item already placed in the inventory.
    Item {
        item_id: u64,
    },
    /// SD.mapItem GunInfo: kept here until Take (needs room) or Sell.
    HeldItem {
        item: WeaponItem,
    },
    Blueprint {
        weapon_id: String,
    },
    Gold {
        amount: u64,
    },
    Class {
        class_id: String,
    },
    UniqueClass {
        class_id: String,
    },
    Features,
    /// GetItem.InitHiredHero / InitUniqueHero after a hire.
    Hired {
        hero_id: u64,
        unique: bool,
    },
}
pub const MISSION_COUNT: usize = 60;
pub const MAX_LEVEL: u32 = 30;
const MAX_SAVE_BYTES: u64 = 64 * 1024 * 1024;
pub const MAP_IDS: &[&str] = &[
    "factory",
    "street",
    "canyon",
    "caves",
    "forest",
    "cavesb",
    "cqc",
    "frigate",
    "construction",
    "junkyard",
    "temple",
    "volcano",
    "gorge",
];
pub const MODE_IDS: &[&str] = &["dm", "one", "gg", "tdm", "ctf", "dom", "tgg"];
/// Six simulated normal-rarity level-1 guns; this is not the full original shop.
pub const WEAPON_IDS: &[&str] = &["Xm8a1", "P99", "Tac45", "HoneyBadger", "Ak12", "FalOsw"];
/// Stats_Guns.setGunInfoStats -> UT.getCurvedRange(1, 30, 70, 1000).
/// All supported guns currently use level-1 stats, independent of player level.
pub const WEAPON_PRICE: u64 = 70;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub muted: bool,
    pub music: bool,
    pub sound: bool,
    pub voices: bool,
    pub graph_quality: u8,
    pub graph_lights: bool,
    pub graph_glow: bool,
    pub graph_particles: u8,
    pub screen_shake: bool,
    pub screen_blood: bool,
    pub blood: u8,
    /// Original mapping: 0 reload, 1 killstreak, 2 swap gun.
    pub right_click: u8,
    pub selected_map: String,
    pub selected_mode: String,
    pub selected_mission: usize,
    /// Port addition: music and sound effect volume steps, 0..=10.
    pub music_volume: u8,
    pub sound_volume: u8,
}
impl Settings {
    /// Linear gain for a 0..=10 volume step (squared for an even feel).
    pub fn gain(step: u8) -> f32 {
        let v = step.min(10) as f32 / 10.;
        v * v
    }
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            music_volume: 10,
            sound_volume: 10,
            muted: false,
            music: true,
            sound: true,
            voices: true,
            graph_quality: 1,
            graph_lights: false,
            graph_glow: true,
            graph_particles: 2,
            screen_shake: true,
            screen_blood: false,
            blood: 2,
            right_click: 0,
            selected_map: "factory".into(),
            selected_mode: "tdm".into(),
            selected_mission: 0,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MissionProgress {
    /// Zero means incomplete; original difficulty tiers are 1 through 3.
    pub best_difficulty: u8,
    pub completions: u64,
    pub best_kills: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub version: u32,
    pub settings: Settings,
    pub credits: u64,
    pub owned_weapons: Vec<String>,
    pub equipped_weapon: String,
    /// XP within the current level, as in UnitInfo.exp.
    pub xp: u64,
    pub lifetime_xp: u64,
    pub level: u32,
    pub campaign: Vec<MissionProgress>,
    pub matches_played: u64,
    pub wins: u64,
    pub total_kills: u64,
    pub total_deaths: u64,
    pub heroes: Vec<HeroRecord>,
    /// Captain first; each hero may appear once, with up to five active heroes.
    pub squad: Vec<u64>,
    pub selected_hero: u64,
    pub inventory: Vec<WeaponItem>,
    pub shop: Vec<WeaponItem>,
    pub attachments: Vec<AttachmentItem>,
    pub attachment_shop: Vec<AttachmentItem>,
    pub last_daily: Option<String>,
    pub daily_receipts: BTreeSet<String>,
    pub achievements: BTreeSet<String>,
    pub achievement_counters: BTreeMap<String, u64>,
    pub unlocked_modifiers: BTreeSet<String>,
    pub blueprints: Vec<String>,
    pub built_blueprints: Vec<String>,
    pub unlocked_classes: Vec<String>,
    pub unique_recruits: Vec<String>,
    /// SD.gotAkq: the one-time Knight "Rusty" unique recruit was claimed.
    pub got_akq: bool,
    /// SD.mapItem: rewards shown one GetItem popup at a time on Missions.
    /// The reward itself is already applied; the popup offers Take/Sell.
    pub pending_rewards: Vec<RewardNotice>,
    pub day: u64,
    pub last_hire_day: Option<u64>,
    /// Paid result is persisted before its presentation starts, preventing rerolls.
    pub slot_spin: Option<SlotSpin>,
    /// Source SD.storeItem: remains available until taken or sold.
    pub slot_prize: Option<SlotPrize>,
    next_slot_spin: u64,
    next_item: u64,
    next_hero: u64,
    rng_state: u64,
    store_order: Vec<u8>,
    profile_id: String,
    next_match: u64,
    /// Kept permanently: pruning receipts would allow old matches to pay twice.
    rewarded_matches: BTreeSet<String>,
}
impl Default for Profile {
    fn default() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let mut rng = nanos as u64 | 1;
        let hero = metagame::new_hero(1, "eng", "Wesley", &mut rng);
        let mut profile = Self {
            version: SAVE_VERSION,
            settings: Settings::default(),
            credits: 400,
            owned_weapons: vec!["Xm8a1".into(), "P99".into()],
            equipped_weapon: "Xm8a1".into(),
            xp: 0,
            lifetime_xp: 0,
            level: 1,
            campaign: vec![MissionProgress::default(); MISSION_COUNT],
            matches_played: 0,
            wins: 0,
            total_kills: 0,
            total_deaths: 0,
            heroes: vec![hero],
            squad: vec![1],
            selected_hero: 1,
            inventory: Vec::new(),
            shop: Vec::new(),
            attachments: Vec::new(),
            attachment_shop: Vec::new(),
            last_daily: None,
            daily_receipts: BTreeSet::new(),
            achievements: BTreeSet::new(),
            achievement_counters: BTreeMap::from([("classes".into(), 1)]),
            unlocked_modifiers: BTreeSet::new(),
            blueprints: Vec::new(),
            built_blueprints: weapon_catalog()
                .iter()
                .filter(|w| w.starter)
                .map(|w| w.id.clone())
                .collect(),
            unlocked_classes: vec!["eng".into()],
            unique_recruits: Vec::new(),
            got_akq: false,
            pending_rewards: Vec::new(),
            day: 1,
            last_hire_day: None,
            slot_spin: None,
            slot_prize: None,
            next_slot_spin: 0,
            next_item: 0,
            next_hero: 1,
            rng_state: rng,
            store_order: Vec::new(),
            profile_id: format!("{nanos:x}-{:x}", std::process::id()),
            next_match: 0,
            rewarded_matches: BTreeSet::new(),
        };
        profile.refresh_shop();
        profile
    }
}
impl Profile {
    pub fn hero(&self, id: u64) -> Option<&HeroRecord> {
        self.heroes.iter().find(|h| h.id == id)
    }
    pub fn item(&self, id: u64) -> Option<&WeaponItem> {
        self.inventory.iter().find(|w| w.id == id)
    }
    pub fn attachment(&self, id: u64) -> Option<&AttachmentItem> {
        self.attachments.iter().find(|item| item.id == id)
    }
    pub fn daily_completed(&self, date: &str) -> bool {
        daily_descriptor(date).is_ok_and(|daily| self.daily_receipts.contains(&daily.date))
    }
    pub fn achievement_progress(&self, id: &str) -> u64 {
        self.achievement_counters.get(id).copied().unwrap_or(0)
    }
    pub fn hire_price(&self) -> u64 {
        if self.heroes.len() == 1 {
            0
        } else {
            150 + self.heroes.len() as u64 * 50
        }
    }
    pub fn blueprint_price(&self, id: &str) -> Option<u64> {
        weapon_definition(id).map(|w| (150.0 * w.cost_mod) as u64)
    }
    pub fn highest_level(&self) -> u32 {
        self.heroes.iter().map(|h| h.level).max().unwrap_or(1)
    }
    fn next_weapon(
        &mut self,
        id: &str,
        level: u32,
        rarity: u8,
        random_upgrades: bool,
    ) -> WeaponItem {
        let item_id = self.next_item_id();
        let mut upgrades = 0;
        if random_upgrades {
            for bit in 0..5 {
                if metagame::random(&mut self.rng_state) < 0.1 {
                    upgrades |= 1 << bit;
                }
            }
        }
        WeaponItem {
            id: item_id,
            weapon_id: source_weapon_id(id).into(),
            level: level.clamp(1, 31),
            rarity: rarity.min(5),
            upgrades,
        }
    }
    fn next_item_id(&mut self) -> u64 {
        loop {
            self.next_item = self.next_item.wrapping_add(1).max(1);
            if !self
                .inventory
                .iter()
                .chain(&self.shop)
                .any(|item| item.id == self.next_item)
                && !self
                    .attachments
                    .iter()
                    .chain(&self.attachment_shop)
                    .any(|item| item.id == self.next_item)
            {
                return self.next_item;
            }
        }
    }
    fn next_attachment(&mut self, perk_id: &str) -> AttachmentItem {
        AttachmentItem {
            id: self.next_item_id(),
            perk_id: perk_id.into(),
        }
    }
    fn random_weapon(&mut self, high: bool, level: u32) -> Option<WeaponItem> {
        let pool: Vec<_> = weapon_catalog()
            .iter()
            .filter(|w| self.built_blueprints.contains(&w.id))
            .collect();
        if pool.is_empty() {
            return None;
        }
        let id = pool[(metagame::random(&mut self.rng_state) * pool.len() as f64) as usize]
            .id
            .clone();
        let roll = metagame::random(&mut self.rng_state);
        let rarity = if high {
            // SD.randHighRarity: 8x1, 4x2, 1x3 (13 entries).
            if roll < 8.0 / 13.0 {
                1
            } else if roll < 12.0 / 13.0 {
                2
            } else {
                3
            }
        } else if roll < 13.0 / 59.0 {
            4
        } else if roll < 43.0 / 59.0 {
            0
        } else if roll < 53.0 / 59.0 {
            1
        } else if roll < 58.0 / 59.0 {
            2
        } else {
            3
        };
        Some(self.next_weapon(&id, level, rarity, true))
    }
    fn refresh_shop(&mut self) {
        // SD.nextStoreRow changes two of twelve slots after each match.
        if self.shop.len() + self.attachment_shop.len() >= 12 {
            let mut ids = self
                .shop
                .iter()
                .map(|i| i.id)
                .chain(self.attachment_shop.iter().map(|i| i.id))
                .collect::<Vec<_>>();
            ids.sort_unstable();
            let old = &ids[..ids.len().min(2)];
            self.shop.retain(|i| !old.contains(&i.id));
            self.attachment_shop.retain(|i| !old.contains(&i.id));
        }
        let highest = self.highest_level();
        // SD.createStoreRow always pushes one offer per draw and reshuffles
        // storeOrder when it runs out (SD.as:546-554), so a category with no
        // built blueprint skips that draw instead of ending the row.
        let mut skipped = 0;
        while self.shop.len() + self.attachment_shop.len() < 12 {
            if self.store_order.is_empty() {
                self.store_order = (0..13).collect();
                // SD rotates all eleven gun categories and both mod categories.
                for index in (1..self.store_order.len()).rev() {
                    let other =
                        (metagame::random(&mut self.rng_state) * (index + 1) as f64) as usize;
                    self.store_order.swap(index, other);
                }
            }
            let kind = self.store_order.pop().unwrap();
            if kind >= 11 {
                let pool = attachment_catalog()
                    .iter()
                    .filter(|a| a.armor == (kind == 12))
                    .collect::<Vec<_>>();
                let perk =
                    &pool[(metagame::random(&mut self.rng_state) * pool.len() as f64) as usize].id;
                let item = self.next_attachment(perk);
                self.attachment_shop.push(item);
                skipped = 0;
                continue;
            }
            let pool: Vec<_> = weapon_catalog()
                .iter()
                .filter(|w| w.weapon_type == kind && self.built_blueprints.contains(&w.id))
                .collect();
            if pool.is_empty() {
                // Stats_Guns.getRandomGunId only returns built blueprints. When
                // a category is empty the source keeps drawing; stopping here
                // would leave the store permanently short of twelve offers.
                // Empty draws can run across a reshuffle (the tail of one
                // 13-draw cycle plus the head of the next), so 13 was too
                // short and left a time-seeded store at 9..11 offers. Any 25
                // consecutive draws contain a whole cycle, whose kinds 11/12
                // always stock a mod, so this guard only stops a broken catalog.
                skipped += 1;
                if skipped >= 26 {
                    break;
                }
                continue;
            }
            skipped = 0;
            let id = pool[(metagame::random(&mut self.rng_state) * pool.len() as f64) as usize]
                .id
                .clone();
            let level = highest
                .saturating_sub((metagame::random(&mut self.rng_state) * 5.0) as u32)
                .max(1);
            let roll = (metagame::random(&mut self.rng_state) * 55.0) as u32;
            let rarity = match roll {
                0..=8 => 4,
                9..=33 => 0,
                34..=45 => 1,
                46..=52 => 2,
                _ => 3,
            };
            let item = self.next_weapon(&id, level, rarity, true);
            self.shop.push(item);
        }
    }
    pub fn owns_weapon(&self, weapon: &str) -> bool {
        WEAPON_IDS.contains(&weapon) && self.owned_weapons.iter().any(|owned| owned == weapon)
    }
    pub fn next_exp(&self) -> u64 {
        next_level_exp(self.level)
    }
    /// Unequipped guns of a Stats_Guns type (SD.items[type].length).
    pub fn stored_of_type(&self, weapon_type: u8) -> usize {
        self.inventory
            .iter()
            .filter(|w| {
                weapon_definition(&w.weapon_id).is_some_and(|d| d.weapon_type == weapon_type)
            })
            .filter(|w| {
                !self
                    .heroes
                    .iter()
                    .any(|h| h.primary_item == Some(w.id) || h.secondary_item == Some(w.id))
            })
            .count()
    }
    pub fn type_full(&self, weapon_id: &str) -> Option<u8> {
        let kind = weapon_definition(weapon_id)?.weapon_type;
        (self.stored_of_type(kind) >= ITEM_TYPE_CAP).then_some(kind)
    }
    /// Menu.as `SD.bpBuilt.length == 11`: only the starter blueprints are built.
    pub fn only_starter_blueprints(&self) -> bool {
        self.built_blueprints.len() == weapon_catalog().iter().filter(|w| w.starter).count()
    }
    /// Menu.as menu tutorial frame for a page (`this.tutorial.gotoAndStop`).
    /// `stages.length` is completed missions + 1.
    pub fn menu_tutorial(&self, page: &str, mission: usize) -> Option<u8> {
        let done = self.completed_missions();
        let fresh_bp = done == 2 && self.only_starter_blueprints();
        match page {
            "missions" if done == 0 => Some(1),
            "missions" if done == 1 && self.heroes.len() == 1 => Some(2),
            "heroes" if done == 1 && self.heroes.len() == 1 => Some(3),
            "missions" | "heroes" if fresh_bp => Some(4),
            "workshop" if fresh_bp => Some(5),
            "deploy" if done == 1 && self.squad.len() < 2 && mission == 1 => Some(6),
            _ => None,
        }
    }
    pub fn completed_missions(&self) -> usize {
        self.campaign
            .iter()
            .filter(|m| m.best_difficulty > 0)
            .count()
    }
    pub fn mission_unlocked(&self, mission: usize) -> bool {
        if mission >= MISSION_COUNT {
            return false;
        }
        // Challenges are optional branches; completing the preceding ordinary
        // mission unlocks both its challenge and the next ordinary mission.
        (0..mission)
            .rev()
            .find(|index| {
                !metagame::mission_rewards()
                    .get(*index)
                    .is_some_and(|m| m.challenge)
            })
            .is_none_or(|previous| {
                self.campaign
                    .get(previous)
                    .is_some_and(|m| m.best_difficulty > 0)
            })
    }
    /// The source's `SD.stages.length - 1`: the newest stage on the map.
    pub fn latest_mission(&self) -> usize {
        (0..MISSION_COUNT)
            .rfind(|mission| self.mission_unlocked(*mission))
            .unwrap_or(0)
    }
    fn validate(&mut self) {
        self.version = SAVE_VERSION;
        self.owned_weapons
            .retain(|weapon| WEAPON_IDS.contains(&weapon.as_str()));
        self.owned_weapons.sort();
        self.owned_weapons.dedup();
        for starter in ["Xm8a1", "P99"] {
            if !self.owns_weapon(starter) {
                self.owned_weapons.push(starter.into());
            }
        }
        if !self.owns_weapon(&self.equipped_weapon) {
            self.equipped_weapon = "Xm8a1".into();
        }
        if !MAP_IDS.contains(&self.settings.selected_map.as_str()) {
            self.settings.selected_map = "factory".into();
        }
        if !MODE_IDS.contains(&self.settings.selected_mode.as_str()) {
            self.settings.selected_mode = "tdm".into();
        }
        self.settings.graph_quality = self.settings.graph_quality.min(2);
        self.settings.graph_particles = self.settings.graph_particles.min(2);
        self.settings.blood = self.settings.blood.min(2);
        self.settings.right_click = self.settings.right_click.min(2);
        self.campaign
            .resize(MISSION_COUNT, MissionProgress::default());
        self.campaign.truncate(MISSION_COUNT);
        for mission in &mut self.campaign {
            mission.best_difficulty = mission.best_difficulty.min(3);
            if mission.best_difficulty > 0 {
                mission.completions = mission.completions.max(1);
            }
        }
        self.settings.selected_mission = self.settings.selected_mission.min(MISSION_COUNT - 1);
        if !self.mission_unlocked(self.settings.selected_mission) {
            self.settings.selected_mission = 0;
        }
        self.level = self.level.clamp(1, MAX_LEVEL);
        self.xp = self.xp.min(next_level_exp(self.level));
        self.wins = self.wins.min(self.matches_played);
        self.validate_metagame();
        // Receipt IDs are never removed or normalized: that could pay twice.
        if !valid_id(&self.profile_id) {
            self.profile_id = Profile::default().profile_id;
        }
    }
    fn validate_metagame(&mut self) {
        let mut hero_ids = BTreeSet::new();
        self.heroes.retain(|h| {
            h.id > 0
                && (CLASS_IDS.contains(&h.class_id.as_str()) || h.class_id == "akq")
                && hero_ids.insert(h.id)
        });
        self.heroes.truncate(15);
        if self.heroes.is_empty() {
            self.heroes
                .push(metagame::new_hero(1, "eng", "Wesley", &mut self.rng_state));
        }
        // Unreadable gear is dropped, but a duplicate id is only renumbered: the
        // source keeps ids per list (SD.saveList), so a save written by an older
        // build must not lose its whole store because two lists reused an id.
        let mut next_id = self
            .inventory
            .iter()
            .chain(&self.shop)
            .map(|w| w.id)
            .chain(
                self.attachments
                    .iter()
                    .chain(&self.attachment_shop)
                    .map(|a| a.id),
            )
            .max()
            .unwrap_or(0)
            .max(self.next_item);
        let mut item_ids = BTreeSet::new();
        let mut repaired = false;
        for items in [&mut self.inventory, &mut self.shop] {
            let mut seen = BTreeSet::new();
            let before = items.len();
            items.retain(|w| {
                w.id > 0 && weapon_definition(&w.weapon_id).is_some() && seen.insert(w.id)
            });
            repaired |= items.len() != before;
            for item in items.iter_mut() {
                item.weapon_id = source_weapon_id(&item.weapon_id).into();
                item.level = item.level.clamp(1, 31);
                item.rarity = item.rarity.min(5);
                item.upgrades &= 31;
                if !item_ids.insert(item.id) {
                    next_id += 1;
                    item.id = next_id;
                    item_ids.insert(next_id);
                }
            }
        }
        for (offers, items) in [
            (false, &mut self.attachments),
            (true, &mut self.attachment_shop),
        ] {
            let mut seen = BTreeSet::new();
            let before = items.len();
            // A perk id outside the store/slot catalogs (a killstreak id left by
            // an older catalog) cannot be equipped, priced or rendered.
            // Store offers are stricter: SD.createStoreRow only stocks
            // `Stats_Perks.weapAr`/`armorAr` (SD.as:564-571). A hero-only skill
            // from `perkAr` with no armor name (e.g. "theif" Scavenger) can be
            // owned through the slot machine (SlotMachine.as:280), but it
            // resolves only via that fallback and is never store stock.
            items.retain(|item| {
                item.id > 0
                    && if offers {
                        attachment_catalog().iter().any(|a| a.id == item.perk_id)
                    } else {
                        attachment_definition(&item.perk_id).is_some()
                    }
                    && seen.insert(item.id)
            });
            repaired |= items.len() != before;
            for item in items.iter_mut() {
                if !item_ids.insert(item.id) {
                    next_id += 1;
                    item.id = next_id;
                    item_ids.insert(next_id);
                }
            }
        }
        let mut equipped = BTreeSet::new();
        for hero in &mut self.heroes {
            hero.level = hero.level.clamp(1, 30);
            hero.xp = hero.xp.max(0.0).min(next_level_exp(hero.level) as f64);
            hero.status = hero.status.min(400);
            hero.name = hero.name.chars().take(32).collect();
            if !hero.appearance().valid_for(hero) {
                // Missing fields in versions1..3 receive deterministic source
                // cosmetics without consuming progression/shop randomness.
                let specific = if hero.id == 1 {
                    "starter1".to_string()
                } else if hero.name == "Sanchez" {
                    "starter2".to_string()
                } else {
                    let unique = format!("${}", hero.class_id);
                    if source_hero_template(&hero.class_id, &unique, "", 1, hero.id)
                        .is_ok_and(|template| template.hero.name == hero.name)
                    {
                        unique
                    } else {
                        String::new()
                    }
                };
                if let Ok(template) = source_hero_template(
                    &hero.class_id,
                    &specific,
                    &hero.name,
                    hero.level,
                    hero.id.wrapping_mul(0x9e3779b97f4a7c15),
                ) {
                    hero.apply_appearance(template.hero.appearance());
                    hero.unique_costume = template.hero.unique_costume;
                }
            }
            for (secondary, slot) in [
                (false, &mut hero.primary_item),
                (true, &mut hero.secondary_item),
            ] {
                if let Some(id) = *slot {
                    let valid = self.inventory.iter().find(|w| w.id == id).is_some_and(|w| {
                        w.required_level() <= hero.level
                            && weapon_definition(&w.weapon_id).is_some_and(|def| {
                                class_weapon_types(&hero.class_id, secondary)
                                    .contains(&def.weapon_type)
                            })
                    });
                    if !valid || !equipped.insert(id) {
                        *slot = None;
                    }
                }
            }
            hero.selected_perks
                .iter_mut()
                .for_each(|s| *s = (*s).min(2));
            hero.rebuild_skills();
            for (armor, slot) in [(false, &mut hero.weapon_mod), (true, &mut hero.armor_mod)] {
                if let Some(id) = *slot {
                    let attachment = self
                        .attachments
                        .iter()
                        .find(|a| a.id == id && a.is_armor() == armor);
                    if attachment.is_none() || !equipped.insert(id) {
                        *slot = None;
                    } else if let Some(item) = attachment
                        && !hero.skills.contains(&item.perk_id)
                    {
                        hero.skills.push(item.perk_id.clone());
                    }
                }
            }
        }
        let mut squad_ids = BTreeSet::new();
        self.squad
            .retain(|id| self.heroes.iter().any(|h| h.id == *id) && squad_ids.insert(*id));
        self.squad.truncate(5);
        if self.squad.is_empty() {
            self.squad.push(self.heroes[0].id);
        }
        if !self.heroes.iter().any(|h| h.id == self.selected_hero) {
            self.selected_hero = self.squad[0];
        }
        for list in [&mut self.blueprints, &mut self.built_blueprints] {
            list.retain(|id| weapon_definition(id).is_some());
            list.sort();
            list.dedup();
        }
        for starter in weapon_catalog().iter().filter(|w| w.starter) {
            if !self.built_blueprints.contains(&starter.id) {
                self.built_blueprints.push(starter.id.clone());
            }
        }
        self.blueprints
            .retain(|id| !self.built_blueprints.contains(id));
        self.unlocked_classes
            .retain(|id| CLASS_IDS.contains(&id.as_str()));
        if !self.unlocked_classes.iter().any(|id| id == "eng") {
            self.unlocked_classes.push("eng".into());
        }
        self.next_hero = self
            .next_hero
            .max(self.heroes.iter().map(|h| h.id).max().unwrap_or(1));
        self.next_item = self.next_item.max(
            self.inventory
                .iter()
                .chain(&self.shop)
                .map(|w| w.id)
                .chain(
                    self.attachments
                        .iter()
                        .chain(&self.attachment_shop)
                        .map(|a| a.id),
                )
                .max()
                .unwrap_or(0),
        );
        self.next_item = self.next_item.max(next_id);
        self.day = self.day.max(1);
        let mut order = BTreeSet::new();
        self.store_order
            .retain(|kind| *kind <= 12 && order.insert(*kind));
        if let Some(date) = &self.last_daily
            && let Ok(daily) = daily_descriptor(date)
        {
            self.daily_receipts.insert(daily.date);
        }
        // SD.nextStoreRow always refills the store to twelve offers. A save that
        // lost an unreadable offer keeps no dead slot: refill it instead of
        // showing an empty grid until the next win.
        if repaired && self.shop.len() + self.attachment_shop.len() < 12 {
            self.refresh_shop();
        }
        self.update_achievements();
    }

    fn add_achievement_counter(&mut self, id: &str, amount: u64) {
        let count = self.achievement_counters.entry(id.into()).or_default();
        *count = count.saturating_add(amount);
    }
    fn update_achievements(&mut self) {
        // Menu.setFunds clamps SD.funds to 0..999 999.
        self.credits = self.credits.min(MAX_FUNDS);
        let unique_classes = self.unlocked_classes.iter().collect::<BTreeSet<_>>().len() as u64;
        self.achievement_counters
            .insert("classes".into(), unique_classes);
        if self.heroes.iter().any(|h| h.level >= MAX_LEVEL) {
            self.achievements.insert("levelmax".into());
        }
        let source = metagame::mission_rewards();
        if self.campaign.len() == MISSION_COUNT {
            if self
                .campaign
                .iter()
                .enumerate()
                .filter(|(i, _)| !source[*i].challenge)
                .all(|(_, m)| m.best_difficulty >= 1)
            {
                self.achievements.insert("campaign".into());
            }
            if self
                .campaign
                .iter()
                .enumerate()
                .filter(|(i, _)| source[*i].challenge)
                .all(|(_, m)| m.best_difficulty >= 1)
            {
                self.achievements.insert("challenges".into());
            }
            if self.campaign.iter().all(|m| m.best_difficulty >= 2) {
                self.achievements.insert("hard".into());
            }
            if self.campaign.iter().all(|m| m.best_difficulty >= 3) {
                self.achievements.insert("insane".into());
            }
        }
        for definition in achievement_catalog() {
            if definition
                .target
                .is_some_and(|target| self.achievement_progress(&definition.id) >= target)
            {
                self.achievements.insert(definition.id.clone());
            }
            if self.achievements.contains(&definition.id)
                && let Some(unlock) = &definition.unlock
            {
                self.unlocked_modifiers.insert(unlock.clone());
            }
        }
    }
}

/// Stats_Classes.getNextExp returns uint, truncating the half point at odd levels.
pub fn next_level_exp(level: u32) -> u64 {
    let level = level.clamp(1, MAX_LEVEL) as u64;
    level * level * 9 / 2 + 40
}

/// Preview the source milestone rewards without drawing loot or consuming RNG.
pub fn preview_mission_reward(profile: &Profile, mission: usize, difficulty: u8) -> String {
    let Some(rewards) = metagame::mission_rewards().get(mission) else {
        return "Unknown mission".into();
    };
    let difficulty = difficulty.clamp(1, 3);
    let previous = profile
        .campaign
        .get(mission)
        .map_or(0, |p| p.best_difficulty);
    if previous >= difficulty {
        return "Random weapon (standard loot pool)".into();
    }
    (previous..difficulty)
        .map(|tier| {
            let reward = &rewards.rewards[tier as usize];
            if reward == "random2" {
                "High-rarity weapon".into()
            } else if reward == "-1" {
                format!(
                    "${}",
                    100 + u64::from(mission_level(mission, tier + 1)) * 25
                )
            } else if let Ok(funds) = reward.parse::<u64>() {
                format!("${funds}")
            } else if CLASS_IDS.contains(&reward.as_str()) {
                let name = match reward.as_str() {
                    "eng" => "Engineer",
                    "jug" => "Juggernaut",
                    "med" => "Medic",
                    "gun" => "Gunslinger",
                    "eli" => "Elite",
                    "mer" => "Mercenary",
                    "sni" => "Sniper",
                    "nin" => "Ninja",
                    _ => reward,
                };
                format!("{name} class blueprint")
            } else if reward.starts_with('$') {
                let name = source_hero_template("eng", reward, "", 1, 0)
                    .map(|template| template.hero.name)
                    .unwrap_or_else(|_| reward.clone());
                format!("{name} recruit unlocked")
            } else if weapon_definition(reward).is_some() {
                format!("{reward} blueprint")
            } else if reward == "features" {
                "Features unlocked".into()
            } else {
                reward.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

#[derive(Clone, Copy, Debug)]
pub struct MatchResult {
    pub won: bool,
    pub kills: u32,
    pub deaths: u32,
    /// Zero-based campaign mission; None is a custom match.
    pub mission: Option<usize>,
    pub difficulty: u8,
}
impl Default for MatchResult {
    fn default() -> Self {
        Self {
            won: false,
            kills: 0,
            deaths: 0,
            mission: None,
            difficulty: 1,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MatchReward {
    pub credits: u64,
    pub xp: u64,
    pub level_before: u32,
    pub level_after: u32,
    pub mission_completed: bool,
}

/// UnitInfo.earnedExp before PostGame's skill modifiers and 60% squad sharing.
#[derive(Clone, Copy, Debug, Default)]
pub struct HeroMatchResult {
    pub hero_id: u64,
    pub raw_xp: u64,
    /// Recorded with the result; no rule reads it yet.
    #[allow(dead_code)]
    pub deaths: u32,
}

/// Original achievement event IDs. Combat counters describe the human captain,
/// as in Unit.die/Status.damage; allies do not increment these achievements.
#[derive(Clone, Debug, Default)]
pub struct MatchAchievementStats {
    pub counters: BTreeMap<String, u64>,
    pub secrets: Vec<String>,
}

/// Why the save on disk is not the profile in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveProblem {
    /// The save was unreadable or gone, and the backup was loaded.
    Restored { missing: bool },
    /// Neither the save nor its backup could be read.
    Damaged,
    /// A newer build wrote it, so this build must not touch it.
    NewerVersion,
}

#[derive(Debug)]
pub struct ProfileStore {
    pub profile: Profile,
    pub problem: Option<SaveProblem>,
    /// Recovery/read failures are surfaced to the app instead of crashing startup.
    pub warning: Option<String>,
    path: PathBuf,
    read_only: bool,
    preserve_corrupt: bool,
    /// Optimistic concurrency token. A save from another running instance must
    /// never be silently replaced by this instance's older in-memory profile.
    expected_bytes: Option<Vec<u8>>,
}
impl ProfileStore {
    pub fn set_appearance(&mut self, hero_id: u64, appearance: HeroAppearance) -> io::Result<()> {
        let hero = self
            .profile
            .hero(hero_id)
            .ok_or_else(|| invalid("Hero does not exist"))?;
        if !appearance.valid_for(hero) {
            return Err(invalid(
                "Appearance is outside the original hero's color, face, skin, hair or costume range",
            ));
        }
        let mut candidate = self.profile.clone();
        let hero = candidate
            .heroes
            .iter_mut()
            .find(|h| h.id == hero_id)
            .unwrap();
        hero.apply_appearance(appearance);
        self.commit(candidate)
    }
    pub fn buy_attachment(&mut self, item_id: u64) -> io::Result<u64> {
        let item = self
            .profile
            .attachment_shop
            .iter()
            .find(|a| a.id == item_id)
            .ok_or_else(|| invalid("Attachment offer is no longer available"))?;
        let armor = item.is_armor();
        let cost = item.price();
        if self.profile.credits < cost {
            return Err(invalid("Not enough credits"));
        }
        let unequipped = self
            .profile
            .attachments
            .iter()
            .filter(|a| {
                a.is_armor() == armor
                    && !self
                        .profile
                        .heroes
                        .iter()
                        .any(|h| h.weapon_mod == Some(a.id) || h.armor_mod == Some(a.id))
            })
            .count();
        if unequipped >= 24 {
            return Err(invalid(
                "This attachment inventory category is full (24 items)",
            ));
        }
        let mut candidate = self.profile.clone();
        candidate.credits -= cost;
        candidate.add_achievement_counter("buy", cost);
        let index = candidate
            .attachment_shop
            .iter()
            .position(|a| a.id == item_id)
            .unwrap();
        let item = candidate.attachment_shop.remove(index);
        candidate.attachments.push(item);
        self.commit(candidate)?;
        Ok(item_id)
    }
    pub fn sell_attachment(&mut self, item_id: u64) -> io::Result<u64> {
        let item = self
            .profile
            .attachment(item_id)
            .ok_or_else(|| invalid("Attachment is not owned"))?;
        if self
            .profile
            .heroes
            .iter()
            .any(|h| h.weapon_mod == Some(item_id) || h.armor_mod == Some(item_id))
        {
            return Err(invalid("Unequip this attachment before selling"));
        }
        let price = item.sell_price();
        let mut candidate = self.profile.clone();
        candidate.attachments.retain(|a| a.id != item_id);
        candidate.credits = candidate.credits.saturating_add(price);
        candidate.add_achievement_counter("sell", price);
        self.commit(candidate)?;
        Ok(price)
    }
    pub fn equip_attachment(&mut self, hero_id: u64, item_id: u64) -> io::Result<()> {
        if self.profile.hero(hero_id).is_none() {
            return Err(invalid("Hero does not exist"));
        }
        let armor = self
            .profile
            .attachment(item_id)
            .ok_or_else(|| invalid("Attachment is not owned"))?
            .is_armor();
        let mut candidate = self.profile.clone();
        for hero in &mut candidate.heroes {
            if hero.weapon_mod == Some(item_id) {
                hero.weapon_mod = None;
            }
            if hero.armor_mod == Some(item_id) {
                hero.armor_mod = None;
            }
            if hero.id == hero_id {
                if armor {
                    hero.armor_mod = Some(item_id);
                } else {
                    hero.weapon_mod = Some(item_id);
                }
            }
        }
        self.commit(candidate)
    }
    pub fn unequip_attachment(&mut self, hero_id: u64, armor: bool) -> io::Result<()> {
        let mut candidate = self.profile.clone();
        let hero = candidate
            .heroes
            .iter_mut()
            .find(|h| h.id == hero_id)
            .ok_or_else(|| invalid("Hero does not exist"))?;
        if armor {
            hero.armor_mod = None;
        } else {
            hero.weapon_mod = None;
        }
        self.commit(candidate)
    }
    pub fn select_hero(&mut self, hero_id: u64) -> io::Result<()> {
        if self.profile.hero(hero_id).is_none() {
            return Err(invalid("Hero does not exist"));
        }
        let mut candidate = self.profile.clone();
        candidate.selected_hero = hero_id;
        self.commit(candidate)
    }
    /// Menu.as:890,1600: txt_name restricted to "A-Z a-z 0-9", saved as typed.
    pub fn rename_hero(&mut self, hero_id: u64, name: &str) -> io::Result<()> {
        let name: String = name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == ' ')
            .take(HERO_NAME_MAX)
            .collect();
        if name.trim().is_empty() {
            return Err(invalid("Hero name cannot be empty"));
        }
        let mut candidate = self.profile.clone();
        candidate
            .heroes
            .iter_mut()
            .find(|h| h.id == hero_id)
            .ok_or_else(|| invalid("Hero does not exist"))?
            .name = name;
        self.commit(candidate)
    }
    /// GetItem bt_okay/Take keeps the reward; Sell sells a weapon reward.
    pub fn dismiss_reward(&mut self, sell: bool) -> io::Result<()> {
        let Some(notice) = self.profile.pending_rewards.first().cloned() else {
            return Ok(());
        };
        if let (true, RewardNotice::Item { item_id }) = (sell, &notice)
            && self.profile.item(*item_id).is_some()
        {
            self.sell_item(*item_id)?;
        }
        let mut candidate = self.profile.clone();
        if let RewardNotice::HeldItem { item } = &notice {
            if sell {
                let price = item.sell_price();
                candidate.credits = candidate.credits.saturating_add(price);
                candidate.add_achievement_counter("sell", price);
            } else if let Some(kind) = candidate.type_full(&item.weapon_id) {
                return Err(full_error(kind));
            } else {
                candidate.inventory.push(item.clone());
            }
        }
        candidate.pending_rewards.remove(0);
        self.commit(candidate)
    }
    pub fn reset_progress(&mut self) -> io::Result<()> {
        self.commit(Profile::default())
    }
    /// Menu.as bt_akqhero: SD.gotAkq = true and "$akq" queued as a unique
    /// recruit (GetItem.InitUniqueClass), given by the next hire.
    #[cfg(test)]
    pub fn claim_knight(&mut self) -> io::Result<()> {
        if self.profile.got_akq {
            return Err(invalid("Knight already claimed"));
        }
        let mut candidate = self.profile.clone();
        candidate.got_akq = true;
        candidate.unique_recruits.push("$akq".into());
        candidate.pending_rewards.push(RewardNotice::UniqueClass {
            class_id: "akq".into(),
        });
        self.commit(candidate)
    }
    /// UI hire is random from unlocked classes and may be used once each game day.
    pub fn hire_random_hero(&mut self) -> io::Result<u64> {
        if self.profile.last_hire_day == Some(self.profile.day) {
            return Err(invalid("You can only hire 1 hero per day"));
        }
        self.recruit_hero_impl("", "", true)
    }
    #[cfg(test)]
    pub fn recruit_hero(&mut self, class_id: &str, name: &str) -> io::Result<u64> {
        self.recruit_hero_impl(class_id, name, false)
    }
    fn recruit_hero_impl(&mut self, class_id: &str, name: &str, day_hire: bool) -> io::Result<u64> {
        if self.profile.heroes.len() >= 15 {
            return Err(invalid("The roster is full (15 heroes)"));
        }
        if !day_hire
            && !self
                .profile
                .unlocked_classes
                .iter()
                .any(|id| id == class_id)
        {
            return Err(invalid("Class blueprint is locked"));
        }
        let cost = self.profile.hire_price();
        if self.profile.credits < cost {
            return Err(invalid("Not enough credits"));
        }
        let mut candidate = self.profile.clone();
        candidate.credits -= cost;
        candidate.add_achievement_counter("buy", cost);
        candidate.next_hero = candidate
            .next_hero
            .checked_add(1)
            .ok_or_else(|| invalid("Hero counter exhausted"))?;
        let id = candidate.next_hero;
        let starter = candidate.heroes.len() == 1
            && (0..MISSION_COUNT)
                .filter(|index| candidate.mission_unlocked(*index))
                .count()
                == 2;
        let queued = (!starter)
            .then(|| candidate.unique_recruits.first().cloned())
            .flatten();
        let class = if starter {
            "eng".into()
        } else if let Some(ref queued) = queued {
            if queued.starts_with('$') {
                "eng".into()
            } else {
                queued.clone()
            }
        } else if day_hire {
            // GetItem.as consumes one randEl for its trace, then another for
            // the actual unlocked class. Advance the SAME saved RNG used by
            // newHero; the old local seed discarded the class draw.
            metagame::random(&mut candidate.rng_state);
            let pick = (metagame::random(&mut candidate.rng_state)
                * candidate.unlocked_classes.len() as f64) as usize;
            candidate
                .unlocked_classes
                .get(pick)
                .cloned()
                .unwrap_or_else(|| "eng".into())
        } else {
            class_id.into()
        };
        let mut hero = if starter || queued.as_ref().is_some_and(|id| id.starts_with('$')) {
            metagame::new_fixed_recruit(id, &mut candidate.rng_state)
        } else {
            metagame::new_hero(id, &class, name, &mut candidate.rng_state)
        };
        let mut unique = false;
        // GetItem's starter2 is intentionally Sanchez with Critical Boost.
        if starter {
            hero.name = "Sanchez".into();
            hero.class_id = "gun".into();
            hero.trait_id = "inspire".into();
            hero.flaw = "regen0".into();
            hero.streak = "critboost".into();
            hero.perk_choices = [
                ["exp1".into(), "tired1".into()],
                ["status1".into(), "luck1".into()],
                ["tired1".into(), "length1".into()],
            ];
            hero.apply_appearance(HeroAppearance {
                color: 1,
                head: 51,
                body: 51,
                face: 1,
                skin: 4,
                hair: 1,
            });
        } else if let Some(unique_id) = queued {
            // GetItem bt_hire: SD.uniqueClasses.shift() holds "$id" unique
            // heroes and newly unlocked class ids, in reward order.
            candidate.unique_recruits.remove(0);
            if unique_id.starts_with('$') {
                metagame::apply_unique_hero(&mut hero, &unique_id);
                unique = true;
            }
        }
        if day_hire {
            candidate.last_hire_day = Some(candidate.day);
            // GetItem bt_hire calls InitItem(unitInfo) at once instead of
            // queueing in SD.mapItem, so the popup leads the queue.
            candidate.pending_rewards.insert(
                0,
                RewardNotice::Hired {
                    hero_id: id,
                    unique,
                },
            );
        }
        candidate.heroes.push(hero);
        candidate.selected_hero = id;
        self.commit(candidate)?;
        Ok(id)
    }
    pub fn dismiss_hero(&mut self, hero_id: u64) -> io::Result<()> {
        if self.profile.heroes.len() <= 1 || self.profile.hero(hero_id).is_none() {
            return Err(invalid("Must retain at least one hero"));
        }
        let mut candidate = self.profile.clone();
        // GetItem "fire": "This hero and their equipment will be gone forever".
        let hero = candidate.hero(hero_id).cloned().unwrap();
        let items = [hero.primary_item, hero.secondary_item];
        let mods = [hero.weapon_mod, hero.armor_mod];
        candidate.inventory.retain(|w| !items.contains(&Some(w.id)));
        candidate
            .attachments
            .retain(|a| !mods.contains(&Some(a.id)));
        candidate.heroes.retain(|h| h.id != hero_id);
        candidate.squad.retain(|id| *id != hero_id);
        self.commit(candidate)
    }
    pub fn set_squad(&mut self, heroes: Vec<u64>) -> io::Result<()> {
        let unique: BTreeSet<_> = heroes.iter().copied().collect();
        if heroes.is_empty()
            || heroes.len() > 5
            || unique.len() != heroes.len()
            || heroes.iter().any(|id| self.profile.hero(*id).is_none())
        {
            return Err(invalid("Choose one to five distinct roster heroes"));
        }
        let mut candidate = self.profile.clone();
        candidate.squad = heroes;
        self.commit(candidate)
    }
    pub fn equip_item(&mut self, hero_id: u64, item_id: u64, secondary: bool) -> io::Result<()> {
        let hero = self
            .profile
            .hero(hero_id)
            .ok_or_else(|| invalid("Hero does not exist"))?;
        let item = self
            .profile
            .item(item_id)
            .ok_or_else(|| invalid("Item is not owned"))?;
        let def = weapon_definition(&item.weapon_id).ok_or_else(|| invalid("Unknown weapon"))?;
        if !class_weapon_types(&hero.class_id, secondary).contains(&def.weapon_type) {
            return Err(invalid(
                "Weapon type is not available for this class and slot",
            ));
        }
        if item.required_level() > hero.level {
            return Err(invalid("Hero level is too low"));
        }
        // Menu.as:2291-2299: a replacement returns the old gun to its
        // category. A same-category swap frees its own inventory slot first.
        let previous = if secondary {
            hero.secondary_item
        } else {
            hero.primary_item
        };
        if let Some(kind) = previous
            .filter(|id| *id != item_id)
            .and_then(|id| self.profile.item(id))
            .and_then(|old| self.profile.type_full(&old.weapon_id))
            .filter(|kind| *kind != def.weapon_type)
        {
            return Err(full_error(kind));
        }
        let mut candidate = self.profile.clone();
        // Equipping moves the unique item from its previous owner or slot.
        for hero in &mut candidate.heroes {
            if hero.primary_item == Some(item_id) {
                hero.primary_item = None;
            }
            if hero.secondary_item == Some(item_id) {
                hero.secondary_item = None;
            }
            if hero.id == hero_id {
                if secondary {
                    hero.secondary_item = Some(item_id);
                } else {
                    hero.primary_item = Some(item_id);
                }
            }
        }
        self.commit(candidate)
    }
    pub fn unequip_item(&mut self, hero_id: u64, secondary: bool) -> io::Result<()> {
        // GetItem.InitFullInventory: "Cannot Unequip!" into a full category.
        let equipped = self.profile.hero(hero_id).and_then(|h| {
            if secondary {
                h.secondary_item
            } else {
                h.primary_item
            }
        });
        if let Some(kind) = equipped
            .and_then(|id| self.profile.item(id))
            .and_then(|item| self.profile.type_full(&item.weapon_id))
        {
            return Err(full_error(kind));
        }
        let mut candidate = self.profile.clone();
        let hero = candidate
            .heroes
            .iter_mut()
            .find(|h| h.id == hero_id)
            .ok_or_else(|| invalid("Hero does not exist"))?;
        if secondary {
            hero.secondary_item = None;
        } else {
            hero.primary_item = None;
        }
        self.commit(candidate)
    }
    pub fn select_perk(&mut self, hero_id: u64, tier: usize, choice: usize) -> io::Result<()> {
        if tier >= 3 || !(1..=2).contains(&choice) {
            return Err(invalid("Invalid perk selection"));
        }
        let mut candidate = self.profile.clone();
        let hero = candidate
            .heroes
            .iter_mut()
            .find(|h| h.id == hero_id)
            .ok_or_else(|| invalid("Hero does not exist"))?;
        if hero.level < (tier as u32 + 1) * 5 {
            return Err(invalid("Perk tier is locked until level 5, 10 or 15"));
        }
        hero.selected_perks[tier] = choice as u8;
        hero.rebuild_skills();
        self.commit(candidate)
    }
    pub fn buy_shop_item(&mut self, item_id: u64) -> io::Result<u64> {
        let index = self
            .profile
            .shop
            .iter()
            .position(|w| w.id == item_id)
            .ok_or_else(|| invalid("Shop offer is no longer available"))?;
        let cost = self.profile.shop[index].price();
        if self.profile.credits < cost {
            return Err(invalid("Not enough credits"));
        }
        if let Some(kind) = self.profile.type_full(&self.profile.shop[index].weapon_id) {
            return Err(full_error(kind));
        }
        let mut candidate = self.profile.clone();
        candidate.credits -= cost;
        candidate.add_achievement_counter("buy", cost);
        let item = candidate.shop.remove(index);
        candidate.inventory.push(item);
        self.commit(candidate)?;
        Ok(item_id)
    }
    pub fn sell_item(&mut self, item_id: u64) -> io::Result<u64> {
        let item = self
            .profile
            .item(item_id)
            .ok_or_else(|| invalid("Item is not owned"))?;
        if self
            .profile
            .heroes
            .iter()
            .any(|h| h.primary_item == Some(item_id) || h.secondary_item == Some(item_id))
        {
            return Err(invalid("Unequip this item before selling"));
        }
        let price = item.sell_price();
        let mut candidate = self.profile.clone();
        candidate.inventory.retain(|w| w.id != item_id);
        candidate.credits = candidate.credits.saturating_add(price);
        candidate.add_achievement_counter("sell", price);
        self.commit(candidate)?;
        Ok(price)
    }
    pub fn upgrade_item(&mut self, item_id: u64) -> io::Result<bool> {
        let item = self
            .profile
            .item(item_id)
            .ok_or_else(|| invalid("Item is not owned"))?;
        if item.stars() == 5 {
            return Err(invalid("All five upgrades are installed"));
        }
        let cost = item.upgrade_cost();
        if self.profile.credits < cost {
            return Err(invalid("Not enough credits"));
        }
        let mut candidate = self.profile.clone();
        candidate.credits -= cost;
        candidate.add_achievement_counter("buy", cost);
        let success = metagame::random(&mut candidate.rng_state) < item.upgrade_chance();
        let mut priority = Vec::new();
        if success {
            if metagame::random(&mut candidate.rng_state) < 0.6 {
                priority.extend([8, 4]);
            } else {
                priority.extend([4, 8]);
            }
            priority.push(2);
            if metagame::random(&mut candidate.rng_state) < 0.6 {
                priority.extend([16, 1]);
            } else {
                priority.extend([1, 16]);
            }
        } else if metagame::random(&mut candidate.rng_state) < 0.3 {
            if metagame::random(&mut candidate.rng_state) < 0.6 {
                priority.extend([1, 16]);
            } else {
                priority.extend([16, 1]);
            }
            priority.push(2);
            if metagame::random(&mut candidate.rng_state) < 0.6 {
                priority.extend([4, 8]);
            } else {
                priority.extend([8, 4]);
            }
        }
        let gun = candidate
            .inventory
            .iter_mut()
            .find(|w| w.id == item_id)
            .unwrap();
        if let Some(bit) = priority.into_iter().find(|bit| {
            if success {
                gun.upgrades & bit == 0
            } else {
                gun.upgrades & bit != 0
            }
        }) {
            gun.upgrades ^= bit;
        }
        // Stats_Guns.as:893-898: only an upgrade that completes all 31 bits.
        if success && gun.upgrades == 31 {
            candidate.achievements.insert("upgrade".into());
        }
        self.commit(candidate)?;
        Ok(success)
    }
    pub fn build_blueprint(&mut self, weapon_id: &str) -> io::Result<u64> {
        let weapon_id = source_weapon_id(weapon_id);
        if !self.profile.blueprints.iter().any(|id| id == weapon_id) {
            return Err(invalid("Blueprint is not owned or already built"));
        }
        let cost = self
            .profile
            .blueprint_price(weapon_id)
            .ok_or_else(|| invalid("Unknown blueprint"))?;
        if self.profile.credits < cost {
            return Err(invalid("Not enough credits"));
        }
        let mut candidate = self.profile.clone();
        candidate.credits -= cost;
        candidate.add_achievement_counter("buy", cost);
        candidate.blueprints.retain(|id| id != weapon_id);
        candidate.built_blueprints.push(weapon_id.into());
        let item = candidate.next_weapon(weapon_id, 1, 5, true);
        let id = item.id;
        candidate.inventory.push(item);
        self.commit(candidate)?;
        Ok(id)
    }
    pub fn load() -> Self {
        Self::load_at(default_path())
    }
    pub fn load_at(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let expected_bytes = read_snapshot(&path).ok().flatten();
        match read_profile(&path) {
            Ok(profile) => Self {
                profile,
                problem: None,
                warning: None,
                path,
                read_only: false,
                preserve_corrupt: false,
                expected_bytes,
            },
            Err(error) => {
                let future_version = error.kind() == io::ErrorKind::Unsupported;
                let backup = path.with_extension("json.bak");
                // Never replace a save written by a newer build with defaults.
                if future_version {
                    return Self {
                        profile: Profile::default(),
                        problem: Some(SaveProblem::NewerVersion),
                        warning: Some(format!("{}: {error}", path.display())),
                        path,
                        read_only: true,
                        preserve_corrupt: false,
                        expected_bytes,
                    };
                }
                let missing = error.kind() == io::ErrorKind::NotFound;
                let backup_result = read_profile(&backup);
                if backup_result
                    .as_ref()
                    .is_err_and(|error| error.kind() == io::ErrorKind::Unsupported)
                {
                    return Self {
                        profile: Profile::default(),
                        problem: Some(SaveProblem::NewerVersion),
                        warning: Some(format!(
                            "{} contains a profile from a newer build; recovery is read-only",
                            backup.display()
                        )),
                        path,
                        read_only: true,
                        preserve_corrupt: false,
                        expected_bytes,
                    };
                }
                let recovered = backup_result.ok();
                let problem = if recovered.is_some() {
                    Some(SaveProblem::Restored { missing })
                } else {
                    (!missing).then_some(SaveProblem::Damaged)
                };
                let warning = if recovered.is_some() {
                    Some(format!(
                        "Recovered profile from {} after {error}",
                        backup.display()
                    ))
                } else if !missing {
                    Some(format!(
                        "Could not load {}: {error}; using a new profile",
                        path.display()
                    ))
                } else {
                    None
                };
                Self {
                    profile: recovered.unwrap_or_default(),
                    problem,
                    warning,
                    path,
                    read_only: false,
                    preserve_corrupt: !missing,
                    expected_bytes,
                }
            }
        }
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// Title and text telling the player what happened to the save file.
    pub fn problem_message(&self) -> Option<(String, String)> {
        let folder = self.path.parent().unwrap_or(&self.path).display();
        let kept = format!("A copy of the damaged file will be kept in this folder:\n{folder}");
        let (title, body) = match self.problem? {
            SaveProblem::Restored { missing: true } => (
                "Backup save loaded",
                "Your save file was missing, so the last backup was loaded. Your most recent progress may be lost.".into(),
            ),
            SaveProblem::Restored { missing: false } => (
                "Backup save loaded",
                format!("Your save file could not be read, so the last backup was loaded. Your most recent progress may be lost.\n \n{kept}"),
            ),
            SaveProblem::Damaged => (
                "Save file damaged",
                format!("Your save file could not be read and there is no usable backup, so the game started a new profile.\n \n{kept}"),
            ),
            SaveProblem::NewerVersion => (
                "Save from a newer version",
                format!("Update the game to use this save. Until then you cannot start a match or save progress, and the file stays unchanged.\n \nFolder:\n{folder}"),
            ),
        };
        Some((title.into(), body))
    }
    #[cfg(test)]
    pub fn save(&mut self) -> io::Result<()> {
        let mut candidate = self.profile.clone();
        candidate.validate();
        self.persist(&candidate)?;
        self.profile = candidate;
        Ok(())
    }
    pub fn set_muted(&mut self, muted: bool) -> io::Result<()> {
        let mut candidate = self.profile.clone();
        candidate.settings.muted = muted;
        self.commit(candidate)
    }
    #[cfg(test)]
    pub fn set_audio(&mut self, music: bool, sound: bool, voices: bool) -> io::Result<()> {
        let mut candidate = self.profile.clone();
        candidate.settings.music = music;
        candidate.settings.sound = sound;
        candidate.settings.voices = voices;
        self.commit(candidate)
    }
    pub fn set_settings(&mut self, settings: Settings) -> io::Result<()> {
        let mut candidate = self.profile.clone();
        candidate.settings = settings;
        self.commit(candidate)
    }
    /// Requisition one of the supported normal level-1 guns at its source cost.
    /// Ownership is permanent; purchasing an owned gun never charges again.
    #[cfg(test)]
    pub fn purchase_weapon(&mut self, weapon: &str) -> io::Result<()> {
        if !WEAPON_IDS.contains(&weapon) {
            return Err(invalid("Unsupported weapon"));
        }
        if self.profile.owns_weapon(weapon) {
            return Ok(());
        }
        if self.profile.credits < WEAPON_PRICE {
            return Err(invalid("Not enough credits"));
        }
        let mut candidate = self.profile.clone();
        candidate.credits -= WEAPON_PRICE;
        candidate.add_achievement_counter("buy", WEAPON_PRICE);
        candidate.owned_weapons.push(weapon.into());
        let item = candidate.next_weapon(weapon, 1, 0, false);
        candidate.inventory.push(item);
        self.commit(candidate)
    }
    #[cfg(test)]
    pub fn equip_weapon(&mut self, weapon: &str) -> io::Result<()> {
        if !self.profile.owns_weapon(weapon) {
            return Err(invalid("Weapon is not owned or supported"));
        }
        if self.profile.equipped_weapon == weapon {
            return Ok(());
        }
        let mut candidate = self.profile.clone();
        candidate.equipped_weapon = weapon.into();
        if let Some(item) = candidate
            .inventory
            .iter()
            .find(|item| item.weapon_id == source_weapon_id(weapon))
        {
            let item_id = item.id;
            if let Some(hero) = candidate
                .heroes
                .iter_mut()
                .find(|hero| hero.id == candidate.squad[0])
                && weapon_definition(weapon).is_some_and(|def| {
                    class_weapon_types(&hero.class_id, false).contains(&def.weapon_type)
                })
            {
                hero.primary_item = Some(item_id);
            }
        }
        self.commit(candidate)
    }
    pub fn set_selection(&mut self, map: &str, mode: &str) -> io::Result<()> {
        let mut candidate = self.profile.clone();
        candidate.settings.selected_map = map.into();
        candidate.settings.selected_mode = mode.into();
        self.commit(candidate)
    }
    pub fn set_mission(&mut self, mission: usize) -> io::Result<()> {
        if !self.profile.mission_unlocked(mission) {
            return Err(invalid("Mission is locked or out of range"));
        }
        let mut candidate = self.profile.clone();
        candidate.settings.selected_mission = mission;
        self.commit(candidate)
    }
    /// Reserve before starting a match. A persisted counter prevents restart collisions.
    pub fn allocate_match_id(&mut self) -> io::Result<String> {
        let mut candidate = self.profile.clone();
        candidate.next_match = candidate
            .next_match
            .checked_add(1)
            .ok_or_else(|| invalid("Match counter exhausted"))?;
        let id = format!("{}:{}", candidate.profile_id, candidate.next_match);
        self.commit(candidate)?;
        Ok(id)
    }
    /// Both the reward and receipt are saved in one transaction. Failed saves do
    /// not mutate memory; retrying a successful ID returns None, including reloads.
    #[cfg(test)]
    pub fn record_match(
        &mut self,
        match_id: &str,
        result: MatchResult,
    ) -> io::Result<Option<MatchReward>> {
        self.record_match_inner(match_id, result, None, None, None)
    }
    #[cfg(test)]
    pub fn record_squad_match(
        &mut self,
        match_id: &str,
        result: MatchResult,
        heroes: &[HeroMatchResult],
    ) -> io::Result<Option<MatchReward>> {
        self.record_match_inner(match_id, result, Some(heroes), None, None)
    }
    /// Quitting mid-match: SD.achOb counters were already raised live in the
    /// source and saved with the next SD.saveGame; rewards are not paid.
    pub fn record_quit_counters(
        &mut self,
        match_id: &str,
        stats: &MatchAchievementStats,
    ) -> io::Result<()> {
        let receipt = format!("quit:{match_id}");
        if self.profile.rewarded_matches.contains(match_id)
            || self.profile.rewarded_matches.contains(&receipt)
            || !valid_id(&receipt)
        {
            return Ok(());
        }
        let mut candidate = self.profile.clone();
        for (id, amount) in &stats.counters {
            if matches!(
                id.as_str(),
                "enemies" | "eng" | "mer" | "gun" | "sni" | "jug" | "eli" | "med" | "nin"
            ) {
                candidate.add_achievement_counter(id, *amount);
            }
        }
        for id in &stats.secrets {
            if matches!(id.as_str(), "secret1" | "secret2" | "secret3") {
                candidate.achievements.insert(id.clone());
            }
        }
        candidate.rewarded_matches.insert(receipt);
        self.commit(candidate)
    }
    pub fn record_squad_match_with_stats(
        &mut self,
        match_id: &str,
        result: MatchResult,
        heroes: &[HeroMatchResult],
        stats: &MatchAchievementStats,
    ) -> io::Result<Option<MatchReward>> {
        self.record_match_inner(match_id, result, Some(heroes), Some(stats), None)
    }
    #[cfg(test)]
    pub fn record_daily_match(
        &mut self,
        match_id: &str,
        result: MatchResult,
        heroes: &[HeroMatchResult],
        date: &str,
    ) -> io::Result<Option<MatchReward>> {
        self.record_match_inner(match_id, result, Some(heroes), None, Some(date))
    }
    pub fn record_daily_match_with_stats(
        &mut self,
        match_id: &str,
        result: MatchResult,
        heroes: &[HeroMatchResult],
        date: &str,
        stats: &MatchAchievementStats,
    ) -> io::Result<Option<MatchReward>> {
        self.record_match_inner(match_id, result, Some(heroes), Some(stats), Some(date))
    }
    fn record_match_inner(
        &mut self,
        match_id: &str,
        result: MatchResult,
        heroes: Option<&[HeroMatchResult]>,
        stats: Option<&MatchAchievementStats>,
        daily_date: Option<&str>,
    ) -> io::Result<Option<MatchReward>> {
        if !valid_id(match_id) {
            return Err(invalid("Invalid match ID"));
        }
        if self.profile.rewarded_matches.contains(match_id) {
            return Ok(None);
        }
        let daily = daily_date.map(daily_descriptor).transpose()?;
        if let Some(daily) = &daily {
            if result.mission.is_some() {
                return Err(invalid(
                    "Daily matches cannot also complete campaign missions",
                ));
            }
            if self.profile.daily_receipts.contains(&daily.date) {
                return Ok(None);
            }
        }
        if let Some(stats) = stats
            && (stats.counters.keys().any(|key| {
                !matches!(
                    key.as_str(),
                    "enemies" | "eng" | "mer" | "gun" | "sni" | "jug" | "eli" | "med" | "nin"
                )
            }) || stats
                .secrets
                .iter()
                .any(|id| !matches!(id.as_str(), "secret1" | "secret2" | "secret3")))
        {
            return Err(invalid("Unsupported original achievement event"));
        }
        if let Some(heroes) = heroes {
            let ids: BTreeSet<_> = heroes.iter().map(|h| h.hero_id).collect();
            if ids.len() != heroes.len()
                || heroes
                    .iter()
                    .any(|h| !self.profile.squad.contains(&h.hero_id))
            {
                return Err(invalid(
                    "Match result contains duplicate or inactive heroes",
                ));
            }
        }
        if let Some(mission) = result.mission
            && !self.profile.mission_unlocked(mission)
        {
            return Err(invalid("Mission is locked or out of range"));
        }
        let mut candidate = self.profile.clone();
        candidate.validate();
        let level_before = candidate.level;
        // Stats_Classes.getUnitExp = uint(4 + level * 1.4). Enemy levels are
        // currently estimated at the player's level; no invented win bonus.
        let raw_exp = u64::from(result.kills) * (4 + u64::from(level_before) * 14 / 10);
        let campaign_slots = daily
            .is_none()
            .then_some(result.mission)
            .flatten()
            .and_then(|mission| metagame::mission_rewards().get(mission))
            .map(|mission| mission.team1);
        // Game.as destroy(): only a won match reaches PostGame, which is where
        // XP, funds, fatigue, ++SD.day and the store rotation happen.
        let credits = if result.won {
            apply_hero_rewards(&mut candidate, heroes, raw_exp, campaign_slots)
        } else {
            0
        };
        let earned_xp = if result.won {
            raw_exp.min(candidate.next_exp())
        } else {
            0
        };
        candidate.credits = candidate.credits.saturating_add(credits);
        candidate.lifetime_xp = candidate.lifetime_xp.saturating_add(earned_xp);
        candidate.xp = candidate.xp.saturating_add(earned_xp);
        while candidate.level < MAX_LEVEL && candidate.xp >= candidate.next_exp() {
            candidate.xp -= candidate.next_exp();
            candidate.level += 1;
        }
        if candidate.level == MAX_LEVEL {
            candidate.xp = candidate.xp.min(candidate.next_exp());
        }
        candidate.matches_played = candidate.matches_played.saturating_add(1);
        candidate.wins = candidate.wins.saturating_add(u64::from(result.won));
        candidate.total_kills = candidate
            .total_kills
            .saturating_add(u64::from(result.kills));
        candidate.total_deaths = candidate
            .total_deaths
            .saturating_add(u64::from(result.deaths));
        let mission_completed = result.won && result.mission.is_some();
        if let Some(index) = result.mission.filter(|_| result.won) {
            let newest = index == candidate.latest_mission();
            let previous = candidate.campaign[index].best_difficulty;
            award_mission_items(
                &mut candidate,
                index,
                previous,
                result.difficulty.clamp(1, 3),
            );
            let mission = &mut candidate.campaign[index];
            mission.best_difficulty = mission.best_difficulty.max(result.difficulty.clamp(1, 3));
            mission.completions = mission.completions.saturating_add(1);
            mission.best_kills = mission.best_kills.max(result.kills);
            // PostGame.as:345-360: winning the newest stage selects the next.
            if newest {
                candidate.settings.selected_mission = candidate.latest_mission();
            }
        }
        if let Some(daily) = daily.filter(|_| result.won) {
            let offset = (metagame::random(&mut candidate.rng_state) * 6.0) as i32 - 3;
            let level = (mission_level(candidate.settings.selected_mission, result.difficulty)
                as i32
                + offset)
                .clamp(1, 31) as u32;
            if let Some(item) = candidate.random_weapon(true, level) {
                candidate
                    .pending_rewards
                    .push(RewardNotice::HeldItem { item });
            }
            candidate.last_daily = Some(daily.date.clone());
            candidate.daily_receipts.insert(daily.date);
        }
        if let Some(stats) = stats {
            for (id, amount) in &stats.counters {
                candidate.add_achievement_counter(id, *amount);
            }
            for id in &stats.secrets {
                candidate.achievements.insert(id.clone());
            }
        }
        if !stats.is_some_and(|stats| stats.counters.contains_key("enemies")) {
            candidate.add_achievement_counter("enemies", u64::from(result.kills));
        }
        candidate.rewarded_matches.insert(match_id.to_string());
        if result.won {
            candidate.day = candidate.day.saturating_add(1);
            candidate.refresh_shop();
        }
        let reward = MatchReward {
            credits,
            xp: earned_xp,
            level_before,
            level_after: candidate.level,
            mission_completed,
        };
        self.commit(candidate)?;
        Ok(Some(reward))
    }
    fn commit(&mut self, mut candidate: Profile) -> io::Result<()> {
        candidate.validate();
        self.persist(&candidate)?;
        self.profile = candidate;
        Ok(())
    }
    fn persist(&mut self, candidate: &Profile) -> io::Result<()> {
        if self.read_only {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "A newer profile version is protected from overwrite",
            ));
        }
        let bytes = serde_json::to_vec_pretty(candidate).map_err(io::Error::other)?;
        if bytes.len() as u64 > MAX_SAVE_BYTES {
            return Err(invalid("Profile exceeds save size limit"));
        }
        if let Some(parent) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        // OS-held advisory lock survives the primary's atomic rename and is
        // released on process exit, including crashes. The sidecar may remain;
        // its existence alone never means that another instance owns the save.
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.path.with_extension("json.lock"))?;
        lock.try_lock().map_err(|error| {
            io::Error::new(
                io::ErrorKind::WouldBlock,
                format!("Another game instance is saving this profile: {error}"),
            )
        })?;
        if read_snapshot(&self.path)? != self.expected_bytes {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "This profile changed in another game instance. Reload the profile before saving to preserve its progress.",
            ));
        }
        if self.preserve_corrupt && self.path.exists() {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            fs::copy(
                &self.path,
                self.path.with_extension(format!("json.corrupt-{stamp}")),
            )?;
            self.preserve_corrupt = false;
        }
        // Keep only a successfully parsed generation as the backup. Never copy
        // corrupt primary data over the valid recovery file.
        if read_profile(&self.path).is_ok() {
            let old = fs::read(&self.path)?;
            atomic_write(&self.path.with_extension("json.bak"), &old)?;
        }
        atomic_write(&self.path, &bytes)?;
        self.expected_bytes = Some(bytes);
        Ok(())
    }
}

fn apply_hero_rewards(
    profile: &mut Profile,
    supplied: Option<&[HeroMatchResult]>,
    fallback: u64,
    campaign_slots: Option<usize>,
) -> u64 {
    let captain = profile.squad.first().copied().unwrap_or(1);
    let mut xp = Vec::new();
    let mut funds = 0.0;
    for hero_id in &profile.squad {
        // A mission can deploy fewer heroes than the saved squad selection.
        // Only actual results participate in PostGame's XP pool and fatigue;
        // selected heroes omitted from this match rest like the other reserves.
        if supplied.is_some_and(|results| !results.iter().any(|r| r.hero_id == *hero_id)) {
            continue;
        }
        let hero = profile.hero(*hero_id).unwrap();
        let raw = supplied
            .map(|results| {
                results
                    .iter()
                    .find(|r| r.hero_id == *hero_id)
                    .map(|r| r.raw_xp)
                    .unwrap_or(0)
            })
            .unwrap_or(if *hero_id == captain { fallback } else { 0 }) as f64;
        let mut earned = raw;
        if hero.has_skill("exp1") {
            earned *= 1.1;
        }
        if hero.has_skill("exp0") {
            earned *= 0.9;
        }
        let mut gold = raw;
        if hero.has_skill("gold1") {
            gold *= 1.15;
        }
        if hero.has_skill("gold0") {
            gold *= 0.85;
        }
        funds += gold;
        xp.push((*hero_id, earned));
    }
    let shared = xp.iter().map(|(_, x)| x * 0.6).sum::<f64>() / xp.len().max(1) as f64;
    let stage_count = (0..MISSION_COUNT)
        .filter(|index| profile.mission_unlocked(*index))
        .count();
    // MatchSettings.setupMatch pads campaign deployment slots with -1, then
    // adds 0.2 to SD.soloTired for each empty slot. Custom and daily keep 1.
    let solo_tired = 1.0 + 0.2 * campaign_slots.unwrap_or(xp.len()).saturating_sub(xp.len()) as f64;
    for hero in &mut profile.heroes {
        if let Some((_, earned)) = xp.iter().find(|(id, _)| *id == hero.id) {
            hero.add_xp(earned * 0.4 + shared);
            let mut fatigue = (15.0 + stage_count as f64 * 0.25) * solo_tired;
            if hero.has_skill("tired1") {
                fatigue *= 0.7;
            }
            if hero.has_skill("tired0") {
                fatigue *= 1.2;
            }
            fatigue *= match hero.status {
                201..=300 => 1.1,
                101..=200 => 1.5,
                0..=100 => 10.0,
                _ => 1.0,
            };
            hero.status = (hero.status as f64 - fatigue).max(0.0) as u32;
        } else {
            hero.status = (hero.status + 50).min(400);
        }
    }
    funds.ceil() as u64
}

fn award_mission_items(profile: &mut Profile, mission: usize, previous: u8, difficulty: u8) {
    let Some(definition) = metagame::mission_rewards().get(mission) else {
        return;
    };
    if difficulty <= previous {
        if let Some(item) = profile.random_weapon(false, mission_level(mission, difficulty)) {
            profile
                .pending_rewards
                .push(RewardNotice::HeldItem { item });
        }
        return;
    }
    for tier in previous..difficulty {
        let reward = &definition.rewards[tier as usize];
        if reward == "random2" {
            let offset = (metagame::random(&mut profile.rng_state) * 6.0) as i32 - 3;
            let level = (mission_level(mission, difficulty) as i32 + offset).clamp(1, 31) as u32;
            if let Some(item) = profile.random_weapon(true, level) {
                profile
                    .pending_rewards
                    .push(RewardNotice::HeldItem { item });
            }
        } else if CLASS_IDS.contains(&reward.as_str()) {
            if !profile.unlocked_classes.contains(reward) {
                profile.unlocked_classes.push(reward.clone());
                // GetItem.InitHeroClass queues every new class except "gun".
                if reward != "gun" {
                    profile.unique_recruits.push(reward.clone());
                }
                profile.pending_rewards.push(RewardNotice::Class {
                    class_id: reward.clone(),
                });
            }
        } else if reward.starts_with('$') {
            if !profile.unique_recruits.contains(reward) {
                profile.unique_recruits.push(reward.clone());
                profile.pending_rewards.push(RewardNotice::UniqueClass {
                    class_id: reward.trim_start_matches('$').into(),
                });
            }
        } else if reward == "features" {
            profile.pending_rewards.push(RewardNotice::Features);
        } else if reward == "-1" {
            let amount = 100 + u64::from(mission_level(mission, tier + 1)) * 25;
            profile.credits = profile.credits.saturating_add(amount);
            profile.pending_rewards.push(RewardNotice::Gold { amount });
        } else if let Ok(funds) = reward.parse::<u64>() {
            profile.credits = profile.credits.saturating_add(funds);
            if funds > 0 {
                profile
                    .pending_rewards
                    .push(RewardNotice::Gold { amount: funds });
            }
        } else if weapon_definition(reward).is_some()
            && !profile.built_blueprints.contains(reward)
            && !profile.blueprints.contains(reward)
        {
            profile.blueprints.push(reward.clone());
            profile.pending_rewards.push(RewardNotice::Blueprint {
                weapon_id: reward.clone(),
            });
        }
    }
}

fn default_path() -> PathBuf {
    data_dir(std::env::consts::OS, |name| std::env::var_os(name))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
        .join("SFH3-Rust/profile.json")
}
/// The per-user data folder each system expects: `%LOCALAPPDATA%`,
/// `~/Library/Application Support`, or `$XDG_DATA_HOME` (`~/.local/share`).
fn data_dir(os: &str, var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    let folder = |name| var(name).filter(|x| !x.is_empty()).map(PathBuf::from);
    match os {
        "windows" => folder("LOCALAPPDATA")
            .or_else(|| folder("USERPROFILE").map(|home| home.join(".local/share"))),
        "macos" => folder("HOME").map(|home| home.join("Library/Application Support")),
        // The XDG specification says to ignore a relative path.
        _ => folder("XDG_DATA_HOME")
            .filter(|path| path.has_root())
            .or_else(|| folder("HOME").map(|home| home.join(".local/share"))),
    }
}
#[cfg(test)]
mod data_dir_tests {
    use super::*;

    #[test]
    fn each_system_uses_its_own_data_folder() {
        let at = |os: &str, vars: &[(&str, &str)]| {
            data_dir(os, |name| {
                let found = vars.iter().find(|(key, _)| *key == name);
                found.map(|(_, value)| value.into())
            })
        };
        let windows = [("LOCALAPPDATA", "C:/Local"), ("USERPROFILE", "C:/Me")];
        assert_eq!(at("windows", &windows), Some("C:/Local".into()));
        assert_eq!(
            at("windows", &windows[1..]),
            Some("C:/Me/.local/share".into())
        );
        let home = ("HOME", "/me");
        assert_eq!(
            at("macos", &[home, ("XDG_DATA_HOME", "/data")]),
            Some("/me/Library/Application Support".into())
        );
        assert_eq!(
            at("linux", &[home, ("XDG_DATA_HOME", "/data")]),
            Some("/data".into())
        );
        for unusable in ["", "relative"] {
            assert_eq!(
                at("linux", &[home, ("XDG_DATA_HOME", unusable)]),
                Some("/me/.local/share".into())
            );
        }
        assert_eq!(at("linux", &[]), None);
    }
}
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 160
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':' | b'.'))
}
fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
fn read_profile(path: &Path) -> io::Result<Profile> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_SAVE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_SAVE_BYTES {
        return Err(invalid("Profile exceeds save size limit"));
    }
    let value: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|e| invalid(&e.to_string()))?;
    let version = value
        .get("version")
        .and_then(|x| x.as_u64())
        .ok_or_else(|| invalid("Profile has no valid version"))?;
    if version > u64::from(SAVE_VERSION) {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Profile was written by a newer build",
        ));
    }
    if version != 1 && version != 2 && version != 3 && version != u64::from(SAVE_VERSION) {
        return Err(invalid("Unsupported profile version"));
    }
    let mut profile: Profile =
        serde_json::from_value(value).map_err(|e| invalid(&e.to_string()))?;
    if version == 1 {
        // Old aggregate XP belongs to the original captain. Legacy owned guns
        // become unique normal level-1 inventory items exactly once.
        profile.inventory.clear();
        for weapon in profile.owned_weapons.clone() {
            if weapon_definition(&weapon).is_some() {
                let item = profile.next_weapon(&weapon, 1, 0, false);
                let id = item.id;
                if weapon == profile.equipped_weapon {
                    profile.heroes[0].primary_item = Some(id);
                }
                profile.inventory.push(item);
            }
        }
        profile.heroes[0].level = profile.level;
        profile.heroes[0].xp = profile.xp as f64;
        profile.heroes[0].lifetime_xp = profile.lifetime_xp as f64;
    }
    profile.validate();
    Ok(profile)
}

fn read_snapshot(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut bytes = Vec::new();
    file.take(MAX_SAVE_BYTES + 1).read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}
fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp = path.with_extension(format!("tmp-{}-{stamp}", std::process::id()));
    let result = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        // Same-directory rename is atomic; std uses replacement semantics on
        // Windows as well. A failed rename leaves the previous save intact.
        fs::rename(&temp, path)?;
        // Rename is the commit point. A directory-flush failure must not report
        // an uncommitted transaction after the primary has already changed.
        #[cfg(unix)]
        if let Some(parent) = path.parent() {
            let _ = File::open(parent).and_then(|directory| directory.sync_all());
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_three_profiles_keep_names_levels_and_balance_when_opened() {
        let dir = TestDir::new("version-three-hud");
        let mut original = Profile {
            credits: 4321,
            ..Default::default()
        };
        original.heroes[0].name = "Renamed".into();
        original.heroes[0].level = 17;
        let mut document = serde_json::to_value(&original).unwrap();
        document["version"] = serde_json::json!(3);
        fs::write(dir.file(), serde_json::to_vec(&document).unwrap()).unwrap();
        let store = ProfileStore::load_at(dir.file());
        assert!(store.warning.is_none(), "{:?}", store.warning);
        assert_eq!(store.profile.version, SAVE_VERSION);
        assert_eq!(store.profile.credits, original.credits);
        assert_eq!(store.profile.squad, original.squad);
        assert_eq!(
            store
                .profile
                .heroes
                .iter()
                .map(|h| (&h.name, h.level))
                .collect::<Vec<_>>(),
            original
                .heroes
                .iter()
                .map(|h| (&h.name, h.level))
                .collect::<Vec<_>>()
        );
    }
    struct TestDir(PathBuf);
    impl TestDir {
        fn new(name: &str) -> Self {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            // Workspace storage also works in Windows app sandboxes whose
            // redirected TEMP permits creation but denies atomic replacement.
            // Cargo runs package tests from the package directory. Resolve the
            // workspace target explicitly so this never creates a second
            // target tree inside crates/sfh_app or depends on process cwd.
            let workspace = option_env!("CARGO_MANIFEST_DIR")
                .map(|manifest| PathBuf::from(manifest).join("../.."))
                .unwrap_or_else(|| std::env::current_dir().unwrap());
            let path = workspace
                .canonicalize()
                .unwrap()
                .join("target")
                .join(format!(
                    "sfh3-profile-{name}-{}-{stamp}",
                    std::process::id()
                ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn file(&self) -> PathBuf {
            self.0.join("profile.json")
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn settings_rewards_and_receipts_survive_restart() {
        let dir = TestDir::new("restart");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 0;
        store.set_muted(true).unwrap();
        store.set_audio(false, true, false).unwrap();
        store.set_selection("forest", "ctf").unwrap();
        let id = store.allocate_match_id().unwrap();
        let result = MatchResult {
            won: true,
            kills: 10,
            deaths: 2,
            mission: Some(0),
            difficulty: 2,
        };
        let reward = store.record_match(&id, result).unwrap().unwrap();
        assert_eq!(reward.credits, 50);
        assert_eq!(reward.xp, 44);
        assert_eq!(reward.level_after, 2);
        let mut reloaded = ProfileStore::load_at(dir.file());
        assert!(reloaded.profile.settings.muted);
        assert!(!reloaded.profile.settings.music);
        assert!(reloaded.profile.settings.sound);
        assert!(!reloaded.profile.settings.voices);
        assert_eq!(reloaded.profile.settings.selected_map, "forest");
        assert_eq!(reloaded.profile.campaign[0].best_difficulty, 2);
        assert!(reloaded.profile.mission_unlocked(1));
        assert_eq!(reloaded.record_match(&id, result).unwrap(), None);
        assert_eq!(reloaded.profile.credits, 50);
        assert_eq!(reloaded.profile.matches_played, 1);
        assert_ne!(reloaded.allocate_match_id().unwrap(), id);
    }
    #[test]
    fn corrupt_primary_recovers_backup_and_keeps_corrupt_bytes() {
        let dir = TestDir::new("corrupt");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 0;
        store.set_muted(true).unwrap();
        store.set_selection("caves", "dm").unwrap();
        fs::write(dir.file(), b"{broken JSON").unwrap();
        let mut recovered = ProfileStore::load_at(dir.file());
        assert!(recovered.warning.is_some());
        assert!(recovered.profile.settings.muted);
        recovered.save().unwrap();
        assert!(read_profile(&dir.file()).is_ok());
        assert!(fs::read_dir(&dir.0).unwrap().any(|e| {
            e.unwrap()
                .file_name()
                .to_string_lossy()
                .contains(".corrupt-")
        }));
    }
    #[test]
    fn invalid_ids_and_future_versions_are_safe() {
        let dir = TestDir::new("validate");
        let mut profile = Profile::default();
        profile.settings.selected_map = "unknown".into();
        profile.settings.selected_mode = "invalid".into();
        profile.level = 999;
        profile.xp = u64::MAX;
        profile.campaign.resize(70, MissionProgress::default());
        fs::write(dir.file(), serde_json::to_vec(&profile).unwrap()).unwrap();
        let loaded = ProfileStore::load_at(dir.file());
        assert_eq!(loaded.profile.settings.selected_map, "factory");
        assert_eq!(loaded.profile.level, MAX_LEVEL);
        assert_eq!(loaded.profile.campaign.len(), MISSION_COUNT);
        assert!(loaded.profile.xp <= loaded.profile.next_exp());
        let future = br#"{"version":999,"credits":1234}"#;
        fs::write(dir.file(), future).unwrap();
        let mut loaded = ProfileStore::load_at(dir.file());
        assert!(loaded.set_muted(true).is_err());
        assert_eq!(fs::read(dir.file()).unwrap(), future);
    }
    #[test]
    fn failed_transaction_changes_neither_rewards_nor_receipts() {
        let dir = TestDir::new("failed");
        let blocked = dir.0.join("not-a-directory");
        fs::write(&blocked, b"file").unwrap();
        let mut store = ProfileStore::load_at(blocked.join("profile.json"));
        store.profile.credits = 0;
        assert!(
            store
                .record_match(
                    "match-1",
                    MatchResult {
                        kills: 5,
                        ..Default::default()
                    }
                )
                .is_err()
        );
        assert_eq!(store.profile.credits, 0);
        assert_eq!(store.profile.matches_played, 0);
        assert!(!store.profile.rewarded_matches.contains("match-1"));
    }
    #[test]
    fn atomic_replace_preserves_destination_and_cleans_failed_temp() {
        let dir = TestDir::new("atomic");
        let destination = dir.file();
        atomic_write(&destination, b"old").unwrap();
        atomic_write(&destination, b"replacement").unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"replacement");
        let blocked_destination = dir.0.join("directory.json");
        fs::create_dir(&blocked_destination).unwrap();
        fs::write(blocked_destination.join("keep"), b"intact").unwrap();
        assert!(atomic_write(&blocked_destination, b"must not replace directory").is_err());
        assert_eq!(
            fs::read(blocked_destination.join("keep")).unwrap(),
            b"intact"
        );
        assert!(fs::read_dir(&dir.0).unwrap().all(|entry| {
            !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .contains("tmp-")
        }));
    }
    #[test]
    fn every_unusable_save_is_explained_to_the_player() {
        let dir = TestDir::new("problem");
        let load = || ProfileStore::load_at(dir.file());
        assert_eq!(load().problem, None);
        assert!(load().problem_message().is_none());
        fs::write(dir.file(), "{ broken").unwrap();
        assert_eq!(load().problem, Some(SaveProblem::Damaged));
        let good = serde_json::to_vec(&Profile::default()).unwrap();
        let backup = dir.file().with_extension("json.bak");
        fs::write(&backup, &good).unwrap();
        assert_eq!(
            load().problem,
            Some(SaveProblem::Restored { missing: false })
        );
        fs::remove_file(dir.file()).unwrap();
        assert_eq!(
            load().problem,
            Some(SaveProblem::Restored { missing: true })
        );
        fs::write(dir.file(), br#"{"version":999}"#).unwrap();
        assert_eq!(load().problem, Some(SaveProblem::NewerVersion));
        let (_, body) = load().problem_message().unwrap();
        assert!(body.contains(&dir.file().parent().unwrap().display().to_string()));
    }
    #[test]
    fn missing_primary_does_not_overwrite_a_future_version_backup() {
        let dir = TestDir::new("future-backup");
        let backup = dir.file().with_extension("json.bak");
        let future = br#"{"version":999,"credits":1234}"#;
        fs::write(&backup, future).unwrap();
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 0;
        assert!(store.warning.is_some());
        assert!(store.set_muted(true).is_err());
        assert_eq!(fs::read(&backup).unwrap(), future);
        assert!(!dir.file().exists());
    }
    #[test]
    fn lost_match_pays_nothing_and_keeps_day_and_shop() {
        let dir = TestDir::new("loss");
        let mut store = ProfileStore::load_at(dir.file());
        let before = store.profile.clone();
        store
            .record_match(
                "lost",
                MatchResult {
                    kills: 30,
                    ..Default::default()
                },
            )
            .unwrap();
        let after = &store.profile;
        assert_eq!(after.credits, before.credits);
        assert_eq!(after.xp, before.xp);
        assert_eq!(after.day, before.day);
        assert_eq!(after.shop, before.shop);
        assert_eq!(after.heroes[0].status, before.heroes[0].status);
        assert!(after.pending_rewards.is_empty());
    }
    #[test]
    fn mission_team_sizes_include_the_ffa_rotation_override() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/derived/scripts/missions.json");
        let catalog: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        let expected: Vec<usize> = catalog["missions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["team1"].as_u64().unwrap() as usize)
            .collect();
        let actual: Vec<usize> = metagame::mission_rewards()
            .iter()
            .map(|m| m.team1)
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(actual[10], 1, "Gun Game rotation deploys one hero");
    }
    #[test]
    fn held_rewards_respect_the_24_per_type_cap_and_can_be_sold() {
        let dir = TestDir::new("cap");
        let mut store = ProfileStore::load_at(dir.file());
        let item = store.profile.random_weapon(true, 5).unwrap();
        let kind = weapon_definition(&item.weapon_id).unwrap().weapon_type;
        let mut candidate = store.profile.clone();
        for n in 0..ITEM_TYPE_CAP {
            let mut copy = item.clone();
            copy.id = 10_000 + n as u64;
            candidate.inventory.push(copy);
        }
        candidate.pending_rewards = vec![RewardNotice::HeldItem { item: item.clone() }; 2];
        store.commit(candidate).unwrap();
        assert_eq!(store.profile.stored_of_type(kind), ITEM_TYPE_CAP);
        assert!(store.dismiss_reward(false).is_err(), "Take needs room");
        assert_eq!(store.profile.pending_rewards.len(), 2);
        let credits = store.profile.credits;
        store.dismiss_reward(true).unwrap();
        assert_eq!(store.profile.credits, credits + item.sell_price());
        store.sell_item(10_000).unwrap();
        store.dismiss_reward(false).unwrap();
        assert_eq!(store.profile.stored_of_type(kind), ITEM_TYPE_CAP);
        assert!(store.profile.pending_rewards.is_empty());
    }
    #[test]
    fn rename_filters_source_characters_and_rejects_empty_names() {
        let dir = TestDir::new("rename");
        let mut store = ProfileStore::load_at(dir.file());
        let id = store.profile.selected_hero;
        store.rename_hero(id, "Ace-Of_Spades 9!").unwrap();
        assert_eq!(store.profile.hero(id).unwrap().name, "AceOfSpades 9");
        assert!(store.rename_hero(id, "!!!").is_err());
        let reloaded = ProfileStore::load_at(dir.file());
        assert_eq!(reloaded.profile.hero(id).unwrap().name, "AceOfSpades 9");
    }
    #[test]
    fn knight_claim_is_once_and_queues_a_unique_hero_popup() {
        let dir = TestDir::new("knight");
        let mut store = ProfileStore::load_at(dir.file());
        store.claim_knight().unwrap();
        assert!(store.claim_knight().is_err());
        assert_eq!(store.profile.unique_recruits, vec!["$akq".to_string()]);
        assert_eq!(
            store.profile.pending_rewards,
            vec![RewardNotice::UniqueClass {
                class_id: "akq".into()
            }]
        );
        store.dismiss_reward(false).unwrap();
        assert!(store.profile.pending_rewards.is_empty());
        let id = store.recruit_hero("eng", "").unwrap();
        let reloaded = ProfileStore::load_at(dir.file());
        let hero = reloaded
            .profile
            .hero(id)
            .expect("Knight survives validation");
        assert_eq!(hero.class_id, "akq");
        assert_eq!(hero.name, "Rusty");
    }
    #[test]
    fn arsenal_purchase_equipment_and_duplicate_charge_survive_restart() {
        let dir = TestDir::new("arsenal");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 0;
        store
            .record_match(
                "funds",
                MatchResult {
                    won: true,
                    kills: 30,
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(store.profile.credits, 150);
        assert!(store.equip_weapon("HoneyBadger").is_err());
        store.purchase_weapon("HoneyBadger").unwrap();
        assert_eq!(store.profile.credits, 80);
        assert_eq!(store.profile.equipped_weapon, "Xm8a1");
        store.equip_weapon("HoneyBadger").unwrap();
        let mut reloaded = ProfileStore::load_at(dir.file());
        assert!(reloaded.profile.owns_weapon("HoneyBadger"));
        assert_eq!(reloaded.profile.equipped_weapon, "HoneyBadger");
        reloaded.purchase_weapon("HoneyBadger").unwrap();
        assert_eq!(reloaded.profile.credits, 80);
        reloaded.purchase_weapon("Ak12").unwrap();
        assert_eq!(reloaded.profile.credits, 10);
        assert!(reloaded.purchase_weapon("FalOsw").is_err());
        assert!(reloaded.purchase_weapon("UnknownGun").is_err());
        assert_eq!(reloaded.profile.credits, 10);
        assert!(!reloaded.profile.owns_weapon("FalOsw"));
    }
    #[test]
    fn arsenal_write_failures_roll_back_credit_ownership_and_equipment() {
        let dir = TestDir::new("arsenal-failure");
        let blocked = dir.0.join("not-a-directory");
        fs::write(&blocked, b"file").unwrap();
        let mut store = ProfileStore::load_at(blocked.join("profile.json"));
        store.profile.credits = 70;
        assert!(store.purchase_weapon("Tac45").is_err());
        assert_eq!(store.profile.credits, 70);
        assert!(!store.profile.owns_weapon("Tac45"));
        assert!(store.equip_weapon("P99").is_err());
        assert_eq!(store.profile.equipped_weapon, "Xm8a1");
    }
    #[test]
    fn older_profiles_get_starters_and_invalid_arsenal_entries_are_sanitized() {
        let dir = TestDir::new("arsenal-migration");
        let mut document = serde_json::to_value(Profile::default()).unwrap();
        document.as_object_mut().unwrap().remove("owned_weapons");
        document.as_object_mut().unwrap().remove("equipped_weapon");
        fs::write(dir.file(), serde_json::to_vec(&document).unwrap()).unwrap();
        let store = ProfileStore::load_at(dir.file());
        assert!(store.profile.owns_weapon("Xm8a1"));
        assert!(store.profile.owns_weapon("P99"));
        assert_eq!(store.profile.equipped_weapon, "Xm8a1");
        document["owned_weapons"] = serde_json::json!(["UnknownGun", "Ak12", "Ak12"]);
        document["equipped_weapon"] = serde_json::json!("FalOsw");
        fs::write(dir.file(), serde_json::to_vec(&document).unwrap()).unwrap();
        let store = ProfileStore::load_at(dir.file());
        assert_eq!(store.profile.owned_weapons.len(), 3);
        assert!(store.profile.owns_weapon("Ak12"));
        assert!(!store.profile.owns_weapon("UnknownGun"));
        assert_eq!(store.profile.equipped_weapon, "Xm8a1");
    }
    #[test]
    fn losing_and_locked_missions_do_not_unlock_progress() {
        let dir = TestDir::new("campaign");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 0;
        assert!(
            store
                .record_match(
                    "locked",
                    MatchResult {
                        mission: Some(1),
                        won: true,
                        ..Default::default()
                    }
                )
                .is_err()
        );
        store
            .record_match(
                "loss",
                MatchResult {
                    mission: Some(0),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(store.profile.completed_missions(), 0);
        assert!(!store.profile.mission_unlocked(1));
        assert_eq!(store.profile.matches_played, 1);
    }

    #[test]
    fn source_catalog_classes_prices_and_mission_rewards_are_complete() {
        assert_eq!(weapon_catalog().len(), 55);
        assert_eq!(weapon_catalog().iter().filter(|w| w.starter).count(), 11);
        assert_eq!(metagame::mission_rewards().len(), 60);
        assert_eq!(metagame::mission_rewards()[0].rewards[0], "gun");
        assert!(metagame::mission_rewards()[4].challenge);
        assert_eq!(default_weapon_id("eng", false), "Honey Badger");
        assert_eq!(default_weapon_id("eng", true), "TAC 45");
        let mut item = WeaponItem {
            id: 1,
            weapon_id: "XM8A1".into(),
            level: 1,
            rarity: 0,
            upgrades: 0,
        };
        assert_eq!(item.price(), 70);
        assert_eq!(item.sell_price(), 35);
        assert_eq!(item.upgrade_cost(), 28);
        item.level = 30;
        assert_eq!(item.price(), 1000);
        item.level = 1;
        item.rarity = 3;
        item.upgrades = 31;
        assert_eq!(item.price(), 502);
        assert_eq!(item.stars(), 5);
        assert_eq!(item.required_level(), 0);
    }

    #[test]
    fn replacing_a_gun_respects_the_old_category_capacity_and_rolls_back() {
        let dir = TestDir::new("replace-full-category");
        let mut store = ProfileStore::load_at(dir.file());
        let old = store.profile.next_weapon("Honey Badger", 1, 0, false);
        let old_id = old.id;
        store.profile.inventory.push(old);
        store.profile.heroes[0].primary_item = Some(old_id);
        for _ in 0..ITEM_TYPE_CAP {
            let item = store.profile.next_weapon("XM8A1", 1, 0, false);
            store.profile.inventory.push(item);
        }
        let same_id = store.profile.inventory.last().unwrap().id;
        let launcher = store.profile.next_weapon("SMAWG", 1, 0, false);
        let launcher_id = launcher.id;
        store.profile.inventory.push(launcher);
        store.save().unwrap();
        let before = serde_json::to_value(&store.profile).unwrap();
        let disk = fs::read(dir.file()).unwrap();
        assert!(store.equip_item(1, launcher_id, false).is_err());
        assert_eq!(serde_json::to_value(&store.profile).unwrap(), before);
        assert_eq!(fs::read(dir.file()).unwrap(), disk);
        store.equip_item(1, same_id, false).unwrap();
        assert_eq!(store.profile.stored_of_type(3), ITEM_TYPE_CAP);
        assert_eq!(
            ProfileStore::load_at(dir.file()).profile.heroes[0].primary_item,
            Some(same_id)
        );
        assert!(store.unequip_item(1, false).is_err());
    }

    #[test]
    fn roster_squad_shop_equipment_perks_and_economy_survive_restart() {
        let dir = TestDir::new("metagame");
        let mut store = ProfileStore::load_at(dir.file());
        assert_eq!(store.profile.credits, 400);
        assert_eq!(store.profile.heroes[0].name, "Wesley");
        assert_eq!(
            store.profile.shop.len() + store.profile.attachment_shop.len(),
            12
        );
        assert_eq!(store.profile.hire_price(), 0);
        let recruit = store.recruit_hero("eng", "New Engineer").unwrap();
        assert_eq!(store.profile.credits, 400);
        assert_eq!(store.profile.hire_price(), 250);
        store.set_squad(vec![1, recruit]).unwrap();
        assert!(store.set_squad(vec![1, 1]).is_err());
        let offer = store
            .profile
            .shop
            .iter()
            .find(|w| weapon_definition(&w.weapon_id).unwrap().weapon_type == 3)
            .cloned()
            .unwrap_or_else(|| store.profile.next_weapon("Honey Badger", 1, 0, false));
        if !store.profile.shop.iter().any(|w| w.id == offer.id) {
            store.profile.shop.push(offer.clone());
        }
        let before = store.profile.credits;
        let id = store.buy_shop_item(offer.id).unwrap();
        assert_eq!(store.profile.credits, before - offer.price());
        assert!(store.buy_shop_item(offer.id).is_err());
        store.equip_item(1, id, false).unwrap();
        assert!(store.sell_item(id).is_err());
        store.equip_item(recruit, id, false).unwrap();
        assert_eq!(store.profile.hero(1).unwrap().primary_item, None);
        assert_eq!(store.profile.hero(recruit).unwrap().primary_item, Some(id));
        assert!(store.select_perk(1, 0, 1).is_err());
        store.profile.heroes[0].level = 5;
        store.select_perk(1, 0, 1).unwrap();
        assert_eq!(store.profile.hero(1).unwrap().skills, vec!["gold1"]);
        store.unequip_item(recruit, false).unwrap();
        let sold = store.sell_item(id).unwrap();
        assert_eq!(sold, offer.sell_price());
        let reloaded = ProfileStore::load_at(dir.file());
        assert!(reloaded.profile.item(id).is_none());
        assert_eq!(reloaded.profile.squad, vec![1, recruit]);
        assert!(reloaded.profile.hero(1).unwrap().has_skill("gold1"));
    }

    #[test]
    fn per_hero_rewards_share_sixty_percent_and_apply_funds_perks_once() {
        let dir = TestDir::new("squad-rewards");
        let mut store = ProfileStore::load_at(dir.file());
        let b = store.recruit_hero("eng", "Second").unwrap();
        let rest = store.recruit_hero("eng", "Resting").unwrap();
        store.set_squad(vec![1, b]).unwrap();
        for hero in &mut store.profile.heroes {
            hero.status = 250;
            hero.flaw = "detect0".into();
            hero.trait_id = "turret1".into();
        }
        store.profile.heroes[0].level = 5;
        store.select_perk(1, 0, 1).unwrap();
        let credits = store.profile.credits;
        let result = MatchResult {
            won: true,
            kills: 10,
            ..Default::default()
        };
        let inputs = [
            HeroMatchResult {
                hero_id: 1,
                raw_xp: 40,
                deaths: 0,
            },
            HeroMatchResult {
                hero_id: b,
                raw_xp: 0,
                deaths: 0,
            },
        ];
        let reward = store
            .record_squad_match("squad", result, &inputs)
            .unwrap()
            .unwrap();
        assert_eq!(reward.credits, 46);
        assert_eq!(store.profile.credits, credits + 46);
        assert_eq!(store.profile.hero(1).unwrap().xp, 28.0);
        assert_eq!(store.profile.hero(b).unwrap().xp, 12.0);
        assert_eq!(store.profile.hero(rest).unwrap().status, 300);
        assert!(store.profile.hero(1).unwrap().status < 250);
        let mut reloaded = ProfileStore::load_at(dir.file());
        assert_eq!(
            reloaded
                .record_squad_match("squad", result, &inputs)
                .unwrap(),
            None
        );
        assert_eq!(reloaded.profile.hero(b).unwrap().xp, 12.0);
    }

    #[test]
    fn mission_results_share_xp_and_fatigue_only_between_deployed_heroes() {
        let dir = TestDir::new("limited-deployment-rewards");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 10000;
        let second = store.recruit_hero("eng", "Deployed").unwrap();
        let selected_reserve = store.recruit_hero("eng", "Selected reserve").unwrap();
        let reserve = store.recruit_hero("eng", "Reserve").unwrap();
        store.set_squad(vec![1, second, selected_reserve]).unwrap();
        for hero in &mut store.profile.heroes {
            hero.status = 250;
            hero.flaw = "detect0".into();
            hero.trait_id = "turret1".into();
        }
        let inputs = [
            HeroMatchResult {
                hero_id: 1,
                raw_xp: 40,
                deaths: 0,
            },
            HeroMatchResult {
                hero_id: second,
                raw_xp: 0,
                deaths: 0,
            },
        ];
        let result = MatchResult {
            won: true,
            mission: Some(0),
            ..Default::default()
        };
        let reward = store
            .record_squad_match("limited", result, &inputs)
            .unwrap()
            .unwrap();
        assert_eq!(reward.credits, 40);
        assert_eq!(store.profile.hero(1).unwrap().xp, 28.0);
        assert_eq!(store.profile.hero(second).unwrap().xp, 12.0);
        assert_eq!(store.profile.hero(selected_reserve).unwrap().xp, 0.0);
        assert!(store.profile.hero(1).unwrap().status < 250);
        assert!(store.profile.hero(second).unwrap().status < 250);
        assert_eq!(store.profile.hero(selected_reserve).unwrap().status, 300);
        assert_eq!(store.profile.hero(reserve).unwrap().status, 300);
        assert_eq!(store.profile.squad, vec![1, second, selected_reserve]);
        let snapshot = serde_json::to_value(&store.profile).unwrap();
        let mut reloaded = ProfileStore::load_at(dir.file());
        assert_eq!(
            reloaded
                .record_squad_match("limited", result, &inputs)
                .unwrap(),
            None
        );
        assert_eq!(serde_json::to_value(&reloaded.profile).unwrap(), snapshot);
    }

    #[test]
    fn campaign_empty_slots_increase_fatigue_but_not_xp_funds_or_custom_daily_fatigue() {
        let initial_dir = TestDir::new("solo-tired-base");
        let mut initial = ProfileStore::load_at(initial_dir.file());
        let second = initial.recruit_hero("eng", "Second").unwrap();
        initial.set_squad(vec![1, second]).unwrap();
        initial.profile.campaign[0].best_difficulty = 1;
        for hero in &mut initial.profile.heroes {
            hero.status = 250;
            hero.flaw = "detect0".into();
            hero.trait_id = "turret1".into();
        }
        assert_eq!(
            (0..MISSION_COUNT)
                .filter(|i| initial.profile.mission_unlocked(*i))
                .count(),
            2
        );
        assert_eq!(metagame::mission_rewards()[1].team1, 2);
        let captain = HeroMatchResult {
            hero_id: 1,
            raw_xp: 10,
            deaths: 0,
        };
        let partner = HeroMatchResult {
            hero_id: second,
            raw_xp: 0,
            deaths: 0,
        };
        for (name, campaign, daily, full, expected_status) in [
            ("campaign-full", true, false, true, 232),
            ("campaign-sparse", true, false, false, 229),
            ("custom-sparse", false, false, false, 232),
            ("daily-sparse", false, true, false, 232),
        ] {
            let dir = TestDir::new(name);
            let mut store = ProfileStore::load_at(dir.file());
            store.profile = initial.profile.clone();
            let inputs = if full {
                vec![captain, partner]
            } else {
                vec![captain]
            };
            let result = MatchResult {
                won: true,
                mission: campaign.then_some(1),
                ..Default::default()
            };
            let reward = if daily {
                store.record_daily_match(name, result, &inputs, "20261030")
            } else {
                store.record_squad_match(name, result, &inputs)
            }
            .unwrap()
            .unwrap();
            assert_eq!(
                store.profile.hero(1).unwrap().status,
                expected_status,
                "{name}"
            );
            assert_eq!(
                reward.credits, 10,
                "The fatigue penalty cannot change funds: {name}"
            );
            let captain_xp = store.profile.hero(1).unwrap().xp;
            let partner_xp = store.profile.hero(second).unwrap().xp;
            assert_eq!(
                (captain_xp, partner_xp),
                if full { (7.0, 3.0) } else { (10.0, 0.0) },
                "{name}"
            );
            assert_eq!(
                store.profile.hero(second).unwrap().status,
                if full { 232 } else { 300 },
                "{name}"
            );
        }
    }

    #[test]
    fn blueprint_milestones_build_prototypes_and_never_pay_twice() {
        let dir = TestDir::new("blueprint");
        let mut store = ProfileStore::load_at(dir.file());
        store
            .record_match(
                "first",
                MatchResult {
                    won: true,
                    mission: Some(0),
                    difficulty: 2,
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(store.profile.unlocked_classes.contains(&"gun".into()));
        let blueprint = store.profile.blueprints[0].clone();
        let price = store.profile.blueprint_price(&blueprint).unwrap();
        let before = store.profile.credits;
        let id = store.build_blueprint(&blueprint).unwrap();
        assert_eq!(store.profile.credits, before - price);
        assert_eq!(store.profile.item(id).unwrap().rarity, 5);
        assert_eq!(store.profile.item(id).unwrap().level, 1);
        assert!(store.build_blueprint(&blueprint).is_err());
        let mut reloaded = ProfileStore::load_at(dir.file());
        assert!(reloaded.profile.built_blueprints.contains(&blueprint));
        assert_eq!(
            reloaded
                .record_match(
                    "first",
                    MatchResult {
                        won: true,
                        mission: Some(0),
                        difficulty: 2,
                        ..Default::default()
                    }
                )
                .unwrap(),
            None
        );
    }

    #[test]
    fn version_one_migration_preserves_balance_progress_and_equipment_once() {
        let dir = TestDir::new("v1");
        fs::write(dir.file(),br#"{"version":1,"credits":123,"level":7,"xp":12,"lifetime_xp":600,"owned_weapons":["Xm8a1","P99","HoneyBadger"],"equipped_weapon":"HoneyBadger"}"#).unwrap();
        let mut store = ProfileStore::load_at(dir.file());
        assert!(store.warning.is_none());
        assert_eq!(store.profile.credits, 123);
        assert_eq!(store.profile.hero(1).unwrap().level, 7);
        let equipped = store.profile.hero(1).unwrap().primary_item.unwrap();
        assert_eq!(
            store.profile.item(equipped).unwrap().weapon_id,
            "Honey Badger"
        );
        assert_eq!(store.profile.inventory.len(), 3);
        store.save().unwrap();
        assert_eq!(ProfileStore::load_at(dir.file()).profile.inventory.len(), 3);
    }

    #[test]
    fn failed_metagame_transactions_roll_back_inventory_heroes_funds_and_rng() {
        let dir = TestDir::new("meta-failure");
        let blocked = dir.0.join("blocked");
        fs::write(&blocked, b"file").unwrap();
        let mut store = ProfileStore::load_at(blocked.join("profile.json"));
        let before = serde_json::to_value(&store.profile).unwrap();
        assert!(store.recruit_hero("eng", "Fail").is_err());
        assert!(store.buy_shop_item(store.profile.shop[0].id).is_err());
        assert_eq!(serde_json::to_value(&store.profile).unwrap(), before);
        let gun = store.profile.next_weapon("Honey Badger", 1, 0, false);
        let id = gun.id;
        store.profile.inventory.push(gun);
        let before = serde_json::to_value(&store.profile).unwrap();
        assert!(store.upgrade_item(id).is_err());
        assert_eq!(serde_json::to_value(&store.profile).unwrap(), before);
    }

    #[test]
    fn optional_challenges_fractional_xp_and_named_unique_recruits_match_source() {
        let dir = TestDir::new("source-details");
        let mut store = ProfileStore::load_at(dir.file());
        for mission in 0..4 {
            store
                .record_match(
                    &format!("mission-{mission}"),
                    MatchResult {
                        won: true,
                        mission: Some(mission),
                        ..Default::default()
                    },
                )
                .unwrap();
        }
        assert!(store.profile.mission_unlocked(4));
        assert!(store.profile.mission_unlocked(5));
        assert!(!store.profile.mission_unlocked(6));
        let b = store.recruit_hero("eng", "").unwrap();
        store.set_squad(vec![1, b]).unwrap();
        for hero in &mut store.profile.heroes {
            hero.xp = 0.0;
            hero.level = 1;
            hero.trait_id = "turret1".into();
            hero.flaw = "detect0".into();
        }
        store
            .record_squad_match(
                "fraction",
                MatchResult {
                    won: true,
                    ..Default::default()
                },
                &[
                    HeroMatchResult {
                        hero_id: 1,
                        raw_xp: 1,
                        deaths: 0,
                    },
                    HeroMatchResult {
                        hero_id: b,
                        raw_xp: 0,
                        deaths: 0,
                    },
                ],
            )
            .unwrap();
        assert!((store.profile.hero(1).unwrap().xp - 0.7).abs() < 1e-12);
        assert!((store.profile.hero(b).unwrap().xp - 0.3).abs() < 1e-12);
        store.profile.credits = 1000;
        store.profile.unique_recruits.push("$med".into());
        let unique = store.recruit_hero("eng", "").unwrap();
        let hero = store.profile.hero(unique).unwrap();
        assert_eq!(hero.name, "Mayday");
        assert_eq!(hero.class_id, "med");
        assert_eq!(hero.trait_id, "aura");
        assert_eq!(hero.perk_choices[1], ["regen2", "exp1"]);
        assert!(store.profile.unique_recruits.is_empty());
    }

    #[test]
    fn source_attachment_prices_and_armor_variants_are_complete() {
        assert_eq!(attachment_catalog().len(), 32);
        assert_eq!(attachment_catalog().iter().filter(|a| a.armor).count(), 15);
        assert_eq!(attachment_definition("dmg1").unwrap().price(), 422);
        assert_eq!(attachment_definition("detect1").unwrap().price(), 53);
        assert_eq!(attachment_definition("regen2").unwrap().price(), 37);
        assert_eq!(attachment_definition("gold1").unwrap().name, "Credit Card");
        assert_eq!(attachment_definition("dmg1").unwrap().value, 1.05);
        assert!(attachment_definition("turret1").is_none());
        // Stats_Perks.setType tags: attachments are type 5, equipment 0..2, so
        // no card can ever read as KILLSTREAK/FLAW/TRAIT (a hero skill).
        assert_eq!(
            attachment_definition("bice").unwrap().type_name(),
            "ATTACHMENT"
        );
        assert_eq!(attachment_definition("bice").unwrap().type_rgb(), 0x9999ff);
        assert_eq!(
            attachment_definition("dmg1").unwrap().type_name(),
            "ATTACHMENT"
        );
        assert_eq!(
            attachment_definition("detect1").unwrap().type_name(),
            "UTILITY"
        );
        assert_eq!(
            attachment_definition("damage1").unwrap().type_name(),
            "DEFENSIVE"
        );
        assert_eq!(
            attachment_definition("aim1").unwrap().type_name(),
            "OFFENSIVE"
        );
        for definition in attachment_catalog() {
            assert!(
                matches!(
                    definition.type_name(),
                    "UTILITY" | "DEFENSIVE" | "OFFENSIVE" | "ATTACHMENT"
                ),
                "{} must not carry a skill tag: {}",
                definition.id,
                definition.type_name()
            );
        }
        let profile = Profile::default();
        assert_eq!(profile.shop.len() + profile.attachment_shop.len(), 12);
        assert!(!profile.attachment_shop.is_empty());
        let ids = profile
            .shop
            .iter()
            .map(|i| i.id)
            .chain(profile.attachment_shop.iter().map(|i| i.id))
            .collect::<BTreeSet<_>>();
        assert_eq!(ids.len(), 12);
    }

    /// SD.createStoreRow draws guns for idNum 0..10, `weapAr` for 11 and
    /// `armorAr` for 12 (SD.as:555-572). `weapAr` is the type 5 rows and
    /// `armorAr` the rows carrying an armor name (Stats_Perks.as:194-258), so
    /// killstreaks (type 6), traits (4), flaws (3), locked rows (7) and poop (9)
    /// are never stock.
    const SOURCE_WEAPON_MODS: [&str; 17] = [
        "dmg1", "radius", "dmg2", "rof1", "acc1", "ammo1", "ammo2", "ammo3", "range", "auto",
        "burst", "headdmg", "critdmg", "bfire", "bice", "bacid", "bzap",
    ];
    const SOURCE_ARMOR: [&str; 15] = [
        "gold1",
        "exp1",
        "spawn1",
        "streak2",
        "detect1",
        "regen2",
        "burn1",
        "explo1",
        "head1",
        "damage1",
        "adren",
        "aim1",
        "aim3",
        "killsteal",
        "reload",
    ];
    /// Stats_Perks.as:164-178: hero killstreaks, never sold.
    const SOURCE_SKILLS: [&str; 16] = [
        "rockettur",
        "dualtur",
        "firebeam",
        "icebeam",
        "akimbo",
        "betsy",
        "critboost",
        "rofboost",
        "aimbot",
        "wallhack",
        "mirror",
        "element",
        "armor",
        "heal",
        "shuriken",
        "smoke",
    ];

    #[test]
    fn store_pool_is_only_the_source_weapon_mod_and_armor_arrays() {
        let catalog = attachment_catalog()
            .iter()
            .map(|a| a.id.as_str())
            .collect::<BTreeSet<_>>();
        let expected = SOURCE_WEAPON_MODS
            .iter()
            .chain(&SOURCE_ARMOR)
            .copied()
            .collect::<BTreeSet<_>>();
        assert_eq!(catalog, expected);
        assert_eq!(
            attachment_catalog()
                .iter()
                .filter(|a| a.armor)
                .map(|a| a.id.as_str())
                .collect::<BTreeSet<_>>(),
            SOURCE_ARMOR.iter().copied().collect::<BTreeSet<_>>()
        );
        for skill in SOURCE_SKILLS {
            assert!(
                !catalog.contains(skill),
                "{skill} is a hero killstreak, not store stock"
            );
        }
        // Traits and flaws are hero-only too; the store never lists them.
        for other in [
            "stealth", "dodge", "aura", "butter", "aim0", "lock0", "poop",
        ] {
            assert!(!catalog.contains(other), "{other} is not store stock");
        }
    }

    #[test]
    fn every_rolled_store_offer_is_a_weapon_mod_or_armor_never_a_skill() {
        let catalog = attachment_catalog()
            .iter()
            .map(|a| a.id.as_str())
            .collect::<BTreeSet<_>>();
        let mut profile = Profile::default();
        let mut offered = BTreeSet::new();
        for _ in 0..400 {
            profile.shop.clear();
            profile.attachment_shop.clear();
            profile.store_order.clear();
            profile.refresh_shop();
            assert_eq!(profile.shop.len() + profile.attachment_shop.len(), 12);
            for item in &profile.shop {
                assert!(weapon_definition(&item.weapon_id).is_some());
            }
            for item in &profile.attachment_shop {
                assert!(catalog.contains(item.perk_id.as_str()), "{}", item.perk_id);
                assert!(item.definition().is_some());
                offered.insert(item.perk_id.clone());
            }
        }
        // Both source pools stay reachable, so neither offer kind is dead.
        assert!(
            offered
                .iter()
                .any(|id| SOURCE_WEAPON_MODS.contains(&id.as_str()))
        );
        assert!(offered.iter().any(|id| SOURCE_ARMOR.contains(&id.as_str())));
    }

    #[test]
    fn a_category_without_a_built_blueprint_skips_its_draw_instead_of_shorting_the_store() {
        // Fixed seeds: Profile::default is time-seeded, and a run of empty
        // draws across a reshuffle used to end the row early only sometimes.
        for seed in 1..=500u64 {
            let mut profile = Profile {
                rng_state: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15),
                ..Default::default()
            };
            profile.shop.clear();
            profile.attachment_shop.clear();
            profile.store_order.clear();
            profile.built_blueprints = weapon_catalog()
                .iter()
                .filter(|w| w.weapon_type == 3)
                .map(|w| w.id.clone())
                .collect();
            for _ in 0..4 {
                profile.refresh_shop();
                // SD keeps drawing storeOrder until twelve offers exist, so
                // the empty categories only cost their own draw.
                assert_eq!(
                    profile.shop.len() + profile.attachment_shop.len(),
                    12,
                    "seed {seed}"
                );
            }
            assert!(profile.shop.iter().all(|w| {
                weapon_definition(&w.weapon_id)
                    .is_some_and(|definition| definition.weapon_type == 3)
            }));
        }
    }

    #[test]
    fn legacy_skill_offers_are_dropped_and_the_repaired_store_refills_to_twelve() {
        let dir = TestDir::new("legacy-skill-offers");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 5000;
        store.save().unwrap();
        let mut document = serde_json::to_value(&store.profile).unwrap();
        // An older catalog could persist a killstreak id as gear; such an offer
        // has no definition, price or card, so it must not keep a store slot.
        document["attachments"] = serde_json::json!([{"id": 7001, "perk_id": "akimbo"}]);
        document["attachment_shop"] = serde_json::json!([
            {"id": 7002, "perk_id": "heal"},
            {"id": 7003, "perk_id": "icebeam"}
        ]);
        document["shop"] = serde_json::json!([]);
        fs::write(dir.file(), serde_json::to_vec(&document).unwrap()).unwrap();
        let mut reloaded = ProfileStore::load_at(dir.file());
        assert!(reloaded.warning.is_none());
        for list in [
            &reloaded.profile.attachments,
            &reloaded.profile.attachment_shop,
        ] {
            assert!(
                !list
                    .iter()
                    .any(|item| SOURCE_SKILLS.contains(&item.perk_id.as_str()))
            );
        }
        assert!(reloaded.profile.attachments.is_empty());
        assert_eq!(
            reloaded.profile.shop.len() + reloaded.profile.attachment_shop.len(),
            12
        );
        // The repair is persisted and stays stable on the next load.
        reloaded.save().unwrap();
        let again = ProfileStore::load_at(dir.file());
        assert_eq!(
            again.profile.shop.len() + again.profile.attachment_shop.len(),
            12
        );
        assert!(
            !again
                .profile
                .attachment_shop
                .iter()
                .any(|item| SOURCE_SKILLS.contains(&item.perk_id.as_str()))
        );
    }

    #[test]
    fn hero_only_perk_skills_never_survive_as_store_offers_but_armor_does() {
        // "theif" (Scavenger) and "pickup1" (Resourceful) are perkAr hero
        // skills with no armor name (Stats_Perks.as:86,88): the slot machine
        // can award them (SlotMachine.as:280), so they resolve through the slot
        // fallback, but SD.createStoreRow never stocks them. "detect1" carries
        // the armor name "Optic Camo" (Stats_Perks.as:91) and is in armorAr,
        // so it is genuine store stock, like the weapon mod "bice".
        for skill in ["theif", "pickup1"] {
            assert!(attachment_definition(skill).is_some());
            assert!(!attachment_catalog().iter().any(|a| a.id == skill));
        }
        let dir = TestDir::new("hero-skill-offers");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 5000;
        store.save().unwrap();
        let mut document = serde_json::to_value(&store.profile).unwrap();
        document["attachments"] = serde_json::json!([{"id": 8001, "perk_id": "theif"}]);
        document["attachment_shop"] = serde_json::json!([
            {"id": 8002, "perk_id": "theif"},
            {"id": 8003, "perk_id": "pickup1"},
            {"id": 8004, "perk_id": "detect1"},
            {"id": 8005, "perk_id": "bice"}
        ]);
        document["shop"] = serde_json::json!([]);
        fs::write(dir.file(), serde_json::to_vec(&document).unwrap()).unwrap();
        let reloaded = ProfileStore::load_at(dir.file());
        assert!(reloaded.warning.is_none());
        let offers = &reloaded.profile.attachment_shop;
        assert!(
            !offers
                .iter()
                .any(|a| a.perk_id == "theif" || a.perk_id == "pickup1")
        );
        assert!(
            offers
                .iter()
                .any(|a| a.id == 8004 && a.perk_id == "detect1")
        );
        assert!(offers.iter().any(|a| a.id == 8005 && a.perk_id == "bice"));
        for offer in offers {
            assert!(attachment_catalog().iter().any(|a| a.id == offer.perk_id));
        }
        assert_eq!(reloaded.profile.shop.len() + offers.len(), 12);
        // An owned slot prize stays owned; only store stock is restricted.
        assert_eq!(reloaded.profile.attachments.len(), 1);
        assert_eq!(reloaded.profile.attachments[0].perk_id, "theif");
    }

    #[test]
    fn source_escapes_are_decoded_in_store_card_text() {
        // Stats_Perks.as:91 stores `won\'t`; the card must read `won't`.
        let optic = attachment_definition("detect1").unwrap();
        assert_eq!(optic.name, "Optic Camo");
        assert!(optic.armor);
        assert_eq!(
            optic.description,
            "Enemies won't spot you until they are closer."
        );
        assert_eq!(
            attachment_definition("streak2").unwrap().description,
            "Killstreaks aren't lost on death, but are earned 50% slower."
        );
        for definition in attachment_catalog() {
            assert!(!definition.name.contains('\\'), "{}", definition.name);
            assert!(
                !definition.description.contains('\\'),
                "{}",
                definition.description
            );
        }
    }

    #[test]
    fn duplicate_ids_between_saved_lists_are_renumbered_instead_of_deleted() {
        let dir = TestDir::new("duplicate-item-ids");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 5000;
        store.save().unwrap();
        let mut document = serde_json::to_value(&store.profile).unwrap();
        // The source keeps ids per list; a save that reused them must keep both
        // the inventory gun and the store offer it shares an id with.
        document["inventory"] = serde_json::json!([{"id": 7, "weapon_id": "Honey Badger", "level": 3, "rarity": 1, "upgrades": 0}]);
        document["shop"] = serde_json::json!([
            {"id": 7, "weapon_id": "R870", "level": 2, "rarity": 0, "upgrades": 0},
            {"id": 8, "weapon_id": "TAC 45", "level": 2, "rarity": 0, "upgrades": 0}
        ]);
        document["attachments"] = serde_json::json!([]);
        document["attachment_shop"] = serde_json::json!([{"id": 7, "perk_id": "dmg1"}]);
        fs::write(dir.file(), serde_json::to_vec(&document).unwrap()).unwrap();
        let reloaded = ProfileStore::load_at(dir.file());
        assert_eq!(reloaded.profile.inventory.len(), 1);
        assert_eq!(reloaded.profile.shop.len(), 2);
        assert_eq!(reloaded.profile.attachment_shop.len(), 1);
        assert_eq!(reloaded.profile.inventory[0].weapon_id, "Honey Badger");
        assert_eq!(reloaded.profile.shop[0].weapon_id, "R870");
        assert_eq!(reloaded.profile.attachment_shop[0].perk_id, "dmg1");
        // Every offer and owned item now has its own id for card selection.
        let ids = reloaded
            .profile
            .inventory
            .iter()
            .map(|w| w.id)
            .chain(reloaded.profile.shop.iter().map(|w| w.id))
            .chain(reloaded.profile.attachments.iter().map(|a| a.id))
            .chain(reloaded.profile.attachment_shop.iter().map(|a| a.id))
            .collect::<BTreeSet<_>>();
        assert_eq!(ids.len(), 4);
        assert_eq!(
            reloaded.profile.shop.len() + reloaded.profile.attachment_shop.len(),
            3
        );
    }

    #[test]
    fn attachments_move_between_heroes_and_change_persisted_effective_skills() {
        let dir = TestDir::new("attachments");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 10000;
        let other = store.recruit_hero("eng", "Second").unwrap();
        let weapon = store.profile.next_attachment("dmg1");
        let armor = store.profile.next_attachment("gold1");
        let weapon_id = weapon.id;
        let armor_id = armor.id;
        store.profile.attachment_shop.extend([weapon, armor]);
        let before = store.profile.credits;
        store.buy_attachment(weapon_id).unwrap();
        store.buy_attachment(armor_id).unwrap();
        assert_eq!(store.profile.credits, before - 422 - 807);
        assert!(store.buy_attachment(weapon_id).is_err());
        store.equip_attachment(1, weapon_id).unwrap();
        store.equip_attachment(1, armor_id).unwrap();
        assert_eq!(store.profile.hero(1).unwrap().level, 1);
        assert!(store.profile.hero(1).unwrap().has_skill("dmg1"));
        assert!(store.profile.hero(1).unwrap().has_skill("gold1"));
        assert!(store.sell_attachment(armor_id).is_err());
        store.equip_attachment(other, weapon_id).unwrap();
        assert!(!store.profile.hero(1).unwrap().has_skill("dmg1"));
        assert!(store.profile.hero(other).unwrap().has_skill("dmg1"));
        let mut reloaded = ProfileStore::load_at(dir.file());
        assert!(reloaded.profile.hero(1).unwrap().has_skill("gold1"));
        let balance = reloaded.profile.credits;
        reloaded
            .record_squad_match(
                "goldmod",
                MatchResult {
                    won: true,
                    ..Default::default()
                },
                &[HeroMatchResult {
                    hero_id: 1,
                    raw_xp: 20,
                    deaths: 0,
                }],
            )
            .unwrap();
        assert_eq!(reloaded.profile.credits, balance + 23);
        reloaded.unequip_attachment(1, true).unwrap();
        assert!(!reloaded.profile.hero(1).unwrap().has_skill("gold1"));
        assert_eq!(reloaded.sell_attachment(armor_id).unwrap(), 404);
        assert!(reloaded.profile.attachment(armor_id).is_none());
        assert_eq!(reloaded.profile.achievement_progress("buy"), 1229);
        assert_eq!(reloaded.profile.achievement_progress("sell"), 404);
    }

    #[test]
    fn attachment_capacity_and_failed_transactions_preserve_ownership_skills_and_balance() {
        let dir = TestDir::new("attachment-failure");
        let blocked = dir.0.join("blocked");
        fs::write(&blocked, b"file").unwrap();
        let mut store = ProfileStore::load_at(blocked.join("profile.json"));
        store.profile.credits = 10000;
        let offer = store.profile.next_attachment("dmg1");
        let id = offer.id;
        store.profile.attachment_shop.push(offer.clone());
        let before = serde_json::to_value(&store.profile).unwrap();
        assert!(store.buy_attachment(id).is_err());
        assert_eq!(serde_json::to_value(&store.profile).unwrap(), before);
        store.profile.attachments.push(offer);
        let before = serde_json::to_value(&store.profile).unwrap();
        assert!(store.equip_attachment(1, id).is_err());
        assert!(store.sell_attachment(id).is_err());
        assert_eq!(serde_json::to_value(&store.profile).unwrap(), before);
        let dir = TestDir::new("attachment-capacity");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.credits = 10000;
        for _ in 0..24 {
            let item = store.profile.next_attachment("dmg1");
            store.profile.attachments.push(item);
        }
        let offer = store.profile.next_attachment("radius");
        let id = offer.id;
        store.profile.attachment_shop.push(offer);
        assert!(store.buy_attachment(id).is_err());
        assert_eq!(store.profile.attachments.len(), 24);
        assert_eq!(store.profile.credits, 10000);
    }

    #[test]
    fn daily_selection_matches_source_calendar_formula_and_validates_dates() {
        let daily = daily_descriptor("20261029").unwrap();
        assert_eq!(daily.map_id, "gorge");
        assert_eq!(daily.mode_id, "tdm");
        assert_eq!(daily.score, 50);
        assert_eq!((daily.team1, daily.team2), (5, 5));
        let tomorrow = daily_descriptor("2026-10-30").unwrap();
        assert_eq!(tomorrow.map_id, "factory");
        assert_eq!(tomorrow.mode_id, "ctf");
        assert_eq!(tomorrow.score, 10);
        assert_eq!(daily_descriptor("20271029").unwrap().map_id, daily.map_id);
        assert!(daily_descriptor("20240229").is_ok());
        assert!(daily_descriptor("20230229").is_err());
        assert!(daily_descriptor("20261301").is_err());
        assert!(daily_descriptor("00001029").is_err());
    }

    #[test]
    fn daily_rewards_and_receipts_are_atomic_and_once_per_full_calendar_date() {
        let dir = TestDir::new("daily");
        let mut store = ProfileStore::load_at(dir.file());
        let heroes = [HeroMatchResult {
            hero_id: 1,
            raw_xp: 10,
            deaths: 0,
        }];
        let result = MatchResult {
            won: true,
            kills: 2,
            ..Default::default()
        };
        store
            .record_daily_match("daily", result, &heroes, "20261029")
            .unwrap()
            .unwrap();
        assert!(store.profile.daily_completed("2026-10-29"));
        assert_eq!(store.profile.last_daily.as_deref(), Some("20261029"));
        // The prize waits in SD.mapItem until GetItem Take.
        assert!(store.profile.inventory.is_empty());
        store.dismiss_reward(false).unwrap();
        assert_eq!(store.profile.inventory.len(), 1);
        assert!((1..=3).contains(&store.profile.inventory[0].rarity));
        let before = serde_json::to_value(&store.profile).unwrap();
        assert_eq!(
            store
                .record_daily_match("daily-again", result, &heroes, "20261029")
                .unwrap(),
            None
        );
        assert_eq!(serde_json::to_value(&store.profile).unwrap(), before);
        let mut reloaded = ProfileStore::load_at(dir.file());
        assert_eq!(
            reloaded
                .record_daily_match("daily-again", result, &heroes, "20261029")
                .unwrap(),
            None
        );
        reloaded
            .record_daily_match("nextyear", result, &heroes, "20271029")
            .unwrap()
            .unwrap();
        reloaded.dismiss_reward(false).unwrap();
        assert_eq!(reloaded.profile.inventory.len(), 2);
        let blocked = dir.0.join("blocked");
        fs::write(&blocked, b"file").unwrap();
        let mut store = ProfileStore::load_at(blocked.join("profile.json"));
        let before = serde_json::to_value(&store.profile).unwrap();
        assert!(
            store
                .record_daily_match("fail", result, &heroes, "20261029")
                .is_err()
        );
        assert_eq!(serde_json::to_value(&store.profile).unwrap(), before);
    }

    #[test]
    fn losing_daily_does_not_consume_its_win_reward() {
        let dir = TestDir::new("daily-loss");
        let mut store = ProfileStore::load_at(dir.file());
        store
            .record_daily_match("lose", MatchResult::default(), &[], "20261029")
            .unwrap();
        assert!(!store.profile.daily_completed("20261029"));
        assert!(store.profile.inventory.is_empty());
        store
            .record_daily_match(
                "win",
                MatchResult {
                    won: true,
                    ..Default::default()
                },
                &[],
                "20261029",
            )
            .unwrap();
        assert!(store.profile.daily_completed("20261029"));
        store.dismiss_reward(false).unwrap();
        assert_eq!(store.profile.inventory.len(), 1);
    }

    #[test]
    fn original_achievement_counters_and_unlocks_commit_once_with_the_match() {
        assert_eq!(achievement_catalog().len(), 21);
        let dir = TestDir::new("achievements");
        let mut store = ProfileStore::load_at(dir.file());
        let stats = MatchAchievementStats {
            counters: BTreeMap::from([
                ("enemies".into(), 500),
                ("eng".into(), 150),
                ("mer".into(), 200),
                ("gun".into(), 75),
                ("sni".into(), 175),
                ("jug".into(), 100000),
                ("eli".into(), 250),
                ("med".into(), 75),
                ("nin".into(), 175),
            ]),
            secrets: vec!["secret1".into(), "secret2".into(), "secret3".into()],
        };
        store
            .record_squad_match_with_stats("ach", MatchResult::default(), &[], &stats)
            .unwrap();
        for id in [
            "enemies", "eng", "mer", "gun", "sni", "jug", "eli", "med", "nin", "secret1",
            "secret2", "secret3",
        ] {
            assert!(store.profile.achievements.contains(id), "{id}");
        }
        assert_eq!(
            store.profile.unlocked_modifiers,
            BTreeSet::from(["Tin Man".into(), "Wizardry".into(), "Fiesta".into()])
        );
        let mut reloaded = ProfileStore::load_at(dir.file());
        assert_eq!(
            reloaded
                .record_squad_match_with_stats("ach", MatchResult::default(), &[], &stats)
                .unwrap(),
            None
        );
        assert_eq!(reloaded.profile.achievement_progress("jug"), 100000);
        let bad = MatchAchievementStats {
            counters: BTreeMap::from([("made-up".into(), 1)]),
            ..Default::default()
        };
        assert!(
            reloaded
                .record_squad_match_with_stats("bad", MatchResult::default(), &[], &bad)
                .is_err()
        );
    }

    #[test]
    fn career_achievements_and_economy_thresholds_survive_version_two_migration() {
        let dir = TestDir::new("career");
        let mut store = ProfileStore::load_at(dir.file());
        for mission in &mut store.profile.campaign {
            mission.best_difficulty = 3;
        }
        store.profile.unlocked_classes = CLASS_IDS.iter().map(|id| id.to_string()).collect();
        store.profile.heroes[0].level = 30;
        // A pre-rolled 5-star item does not earn "upgrade" (Stats_Guns.as:893-898).
        let mut gun = store.profile.next_weapon("Honey Badger", 1, 0, false);
        gun.upgrades = 31;
        store.profile.inventory.push(gun);
        let mut almost = store.profile.next_weapon("Honey Badger", 1, 0, false);
        almost.upgrades = 31 ^ 16;
        let almost_id = almost.id;
        store.profile.inventory.push(almost);
        store.profile.credits = 100_000;
        store.save().unwrap();
        for id in [
            "campaign",
            "challenges",
            "hard",
            "insane",
            "classes",
            "levelmax",
        ] {
            assert!(store.profile.achievements.contains(id), "{id}");
        }
        assert!(!store.profile.achievements.contains("upgrade"));
        while store.profile.item(almost_id).unwrap().upgrades != 31 {
            store.upgrade_item(almost_id).unwrap();
        }
        assert!(store.profile.achievements.contains("upgrade"));
        store.profile.credits = 10000;
        store
            .profile
            .achievement_counters
            .insert("buy".into(), 750000 - 422);
        store
            .profile
            .achievement_counters
            .insert("sell".into(), 100000 - 211);
        let item = store.profile.next_attachment("dmg1");
        let id = item.id;
        store.profile.attachment_shop.push(item);
        store.buy_attachment(id).unwrap();
        store.sell_attachment(id).unwrap();
        assert!(store.profile.achievements.contains("buy"));
        assert!(store.profile.achievements.contains("sell"));
        let mut document = serde_json::to_value(&store.profile).unwrap();
        document["version"] = serde_json::json!(2);
        for key in [
            "attachments",
            "attachment_shop",
            "last_daily",
            "daily_receipts",
            "achievements",
            "achievement_counters",
            "unlocked_modifiers",
        ] {
            document.as_object_mut().unwrap().remove(key);
        }
        for hero in document["heroes"].as_array_mut().unwrap() {
            hero.as_object_mut().unwrap().remove("weapon_mod");
            hero.as_object_mut().unwrap().remove("armor_mod");
        }
        fs::write(dir.file(), serde_json::to_vec(&document).unwrap()).unwrap();
        let reloaded = ProfileStore::load_at(dir.file());
        assert!(reloaded.warning.is_none());
        assert_eq!(reloaded.profile.version, SAVE_VERSION);
        assert_eq!(reloaded.profile.heroes[0].level, 30);
    }

    #[test]
    fn hero_appearance_uses_source_ranges_and_persists_without_changing_stats() {
        let dir = TestDir::new("appearance");
        let mut store = ProfileStore::load_at(dir.file());
        assert_eq!(
            store.profile.hero(1).unwrap().appearance(),
            HeroAppearance {
                color: 3,
                head: 81,
                body: 81,
                face: 3,
                skin: 2,
                hair: 13
            }
        );
        let selected = HeroAppearance {
            color: 6,
            head: 91,
            body: 81,
            face: 2,
            skin: 8,
            hair: 12,
        };
        let credits = store.profile.credits;
        store.set_appearance(1, selected).unwrap();
        assert_eq!(store.profile.credits, credits);
        assert!(
            store
                .set_appearance(
                    1,
                    HeroAppearance {
                        head: 201,
                        ..selected
                    }
                )
                .is_err()
        );
        assert!(
            store
                .set_appearance(
                    1,
                    HeroAppearance {
                        color: 0,
                        ..selected
                    }
                )
                .is_err()
        );
        assert_eq!(
            ProfileStore::load_at(dir.file())
                .profile
                .hero(1)
                .unwrap()
                .appearance(),
            selected
        );
        let mut document = serde_json::to_value(&store.profile).unwrap();
        for hero in document["heroes"].as_array_mut().unwrap() {
            for key in [
                "color",
                "head",
                "body",
                "face",
                "skin",
                "hair",
                "unique_costume",
            ] {
                hero.as_object_mut().unwrap().remove(key);
            }
        }
        fs::write(dir.file(), serde_json::to_vec(&document).unwrap()).unwrap();
        let migrated = ProfileStore::load_at(dir.file());
        assert!(
            migrated
                .profile
                .hero(1)
                .unwrap()
                .appearance()
                .valid_for(migrated.profile.hero(1).unwrap())
        );
    }

    #[test]
    fn source_enemy_factory_preserves_named_loadouts_traits_colors_and_skills() {
        let justin = source_hero_template("", "justin", "ignored", 23, 123).unwrap();
        assert_eq!(justin.hero.name, "Justin");
        assert_eq!(justin.hero.class_id, "nin");
        assert_eq!(justin.hero.head, 242);
        assert_eq!(justin.hero.color, 1);
        assert_eq!(justin.hero.trait_id, "bomb");
        assert_eq!(justin.hero.streak, "dualtur");
        assert_eq!(
            (
                &justin.primary.weapon_id,
                justin.primary.rarity,
                justin.primary.level
            ),
            (&"Intervention".into(), 3, 23)
        );
        assert_eq!(justin.secondary.weapon_id, "Desert Eagle");
        assert!(justin.weapon_mod.is_some());
        assert!(justin.armor_mod.is_some());
        let mike = source_hero_template("", "mike", "", 30, 321).unwrap();
        assert_eq!(mike.hero.name, "Mike");
        assert_eq!(mike.hero.head, 241);
        assert_eq!(mike.primary.weapon_id, "R870");
        assert_eq!(mike.secondary.weapon_id, "Katana");
        for (specific, class, head, body, color, trait_id, streak) in [
            ("eNin", "nin", 61, 61, 4, "stealth_", "smoke"),
            ("eMed", "med", 1, 11, 6, "aura", "armor"),
            ("eSni", "sni", 101, 101, 4, "magnet", ""),
        ] {
            let template = source_hero_template("", specific, "", 17, 42).unwrap();
            assert_eq!(template.hero.class_id, class);
            assert_eq!(
                (template.hero.head, template.hero.body, template.hero.color),
                (head, body, color)
            );
            assert_eq!(template.hero.trait_id, trait_id);
            if !streak.is_empty() {
                assert_eq!(template.hero.streak, streak);
            }
            if specific == "eMed" {
                for skill in ["regen1", "regen2", "streak_"] {
                    assert!(template.hero.skills.contains(&skill.into()));
                }
            }
            let again = source_hero_template("", specific, "", 17, 42).unwrap();
            assert_eq!(
                serde_json::to_value(&template).unwrap(),
                serde_json::to_value(&again).unwrap()
            );
        }
        for (index, color) in [2, 6, 5, 1, 3].into_iter().enumerate() {
            let template = source_hero_template("", &format!("eEli{index}"), "", 8, 8).unwrap();
            assert_eq!(template.hero.color, color);
            assert_eq!(template.hero.trait_id, "coating_");
            assert_eq!(template.primary.rarity, 0);
            assert_eq!(
                weapon_definition(&template.primary.weapon_id)
                    .unwrap()
                    .weapon_type,
                10
            );
        }
        let unique = source_hero_template("", "$med", "", 1, 9).unwrap();
        assert_eq!(unique.hero.name, "Mayday");
        assert_eq!(unique.hero.head, 201);
        assert_eq!(unique.hero.color, 5);
        assert_eq!(unique.hero.unique_costume, Some(201));
        assert!(unique.hero.available_costumes().contains(&201));
        assert!(source_hero_template("fake", "", "", 1, 0).is_err());
    }

    #[test]
    fn concurrent_instances_cannot_overwrite_newer_profile_or_duplicate_match_rewards() {
        let dir = TestDir::new("concurrent");
        let mut first = ProfileStore::load_at(dir.file());
        let mut stale = ProfileStore::load_at(dir.file());
        first
            .record_match(
                "once",
                MatchResult {
                    kills: 10,
                    ..Default::default()
                },
            )
            .unwrap();
        let bytes = fs::read(dir.file()).unwrap();
        assert!(
            stale
                .record_match(
                    "once",
                    MatchResult {
                        kills: 10,
                        ..Default::default()
                    }
                )
                .is_err()
        );
        assert_eq!(fs::read(dir.file()).unwrap(), bytes);
        assert_eq!(stale.profile.matches_played, 0);
        let mut fresh = ProfileStore::load_at(dir.file());
        assert_eq!(
            fresh.record_match("once", MatchResult::default()).unwrap(),
            None
        );
        fresh.set_muted(true).unwrap();
        assert!(first.set_muted(false).is_err());
        assert!(ProfileStore::load_at(dir.file()).profile.settings.muted);
        let mut fresh = ProfileStore::load_at(dir.file());
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.file().with_extension("json.lock"))
            .unwrap();
        lock.try_lock().unwrap();
        assert!(fresh.set_muted(false).is_err());
        drop(lock);
        fresh.set_muted(false).unwrap();
        assert!(!ProfileStore::load_at(dir.file()).profile.settings.muted);
    }

    #[test]
    fn mission_reward_preview_uses_source_tiers_and_never_consumes_loot_rng() {
        let mut profile = Profile::default();
        let before = serde_json::to_value(&profile).unwrap();
        assert_eq!(
            preview_mission_reward(&profile, 0, 1),
            "Gunslinger class blueprint"
        );
        assert!(preview_mission_reward(&profile, 4, 3).contains("Mayday recruit unlocked"));
        assert!(preview_mission_reward(&profile, 1, 2).contains("$"));
        assert_eq!(serde_json::to_value(&profile).unwrap(), before);
        profile.campaign[0].best_difficulty = 1;
        assert_eq!(
            preview_mission_reward(&profile, 0, 1),
            "Random weapon (standard loot pool)"
        );
        assert_eq!(preview_mission_reward(&profile, 999, 1), "Unknown mission");
    }
    #[test]
    fn daily_random_hire_rejects_same_day_and_allows_next_day_after_reload() {
        let dir = TestDir::new("daily-random-hire");
        let mut store = ProfileStore::load_at(dir.file());
        let id = store.hire_random_hero().unwrap();
        assert_eq!(store.profile.hero(id).unwrap().class_id, "eng");
        let bytes = fs::read(dir.file()).unwrap();
        assert!(store.hire_random_hero().is_err());
        assert_eq!(fs::read(dir.file()).unwrap(), bytes);
        let mut reloaded = ProfileStore::load_at(dir.file());
        assert!(reloaded.hire_random_hero().is_err());
        let mut next = reloaded.profile.clone();
        next.day += 1;
        reloaded.commit(next).unwrap();
        assert!(reloaded.hire_random_hero().is_ok());
    }
    #[test]
    fn unique_hire_consumes_appearance_draws_without_rolling_fixed_perks() {
        let dir = TestDir::new("hire-unique-rng");
        let mut store = ProfileStore::load_at(dir.file());
        store.profile.unique_recruits = vec!["$eng".into()];
        assert_eq!(
            (0..MISSION_COUNT)
                .filter(|i| store.profile.mission_unlocked(*i))
                .count(),
            1
        );
        let mut expected_rng = store.profile.rng_state;
        // Stats_Classes.newHero rolls name/trait/flaw/streak and six appearance
        // fields, then applies Nathan's fixed perks without another draw.
        for _ in 0..10 {
            metagame::random(&mut expected_rng);
        }
        let id = store.hire_random_hero().unwrap();
        assert_eq!(store.profile.rng_state, expected_rng);
        let hero = store.profile.hero(id).unwrap();
        assert_eq!(hero.name, "Nathan");
        assert_eq!(
            hero.perk_choices[0],
            ["aim1".to_string(), "regen1".to_string()]
        );
    }
    #[test]
    fn random_hire_spreads_over_every_unlocked_class() {
        let dir = TestDir::new("hire-spread");
        let mut store = ProfileStore::load_at(dir.file());
        let mut counts = std::collections::BTreeMap::new();
        for day in 0..300u64 {
            let mut next = store.profile.clone();
            next.day = 1000 + day;
            next.credits = 1_000_000;
            next.unlocked_classes = vec!["eng".into(), "gun".into(), "med".into()];
            next.unique_recruits.clear();
            next.pending_rewards.clear();
            next.heroes.truncate(1);
            next.squad = vec![next.heroes[0].id];
            store.commit(next).unwrap();
            let id = store.hire_random_hero().unwrap();
            *counts
                .entry(store.profile.hero(id).unwrap().class_id.clone())
                .or_insert(0) += 1;
        }
        // UT.randEl over SD.bpClasses: each unlocked class about a third.
        for class in ["eng", "gun", "med"] {
            let n = counts.get(class).copied().unwrap_or(0);
            assert!((60..=140).contains(&n), "{counts:?}");
        }
    }
    #[test]
    fn saved_hires_draw_both_source_streaks_for_every_class_and_keep_rng_on_failure() {
        let dir = TestDir::new("hire-streaks");
        let mut store = ProfileStore::load_at(dir.file());
        let mut counts = std::collections::BTreeMap::<(String, String), usize>::new();
        for day in 0..320 {
            let mut next = store.profile.clone();
            next.day = 1000 + day;
            next.credits = 1_000_000;
            next.unlocked_classes = metagame::CLASS_IDS.iter().map(|s| s.to_string()).collect();
            next.unique_recruits.clear();
            next.pending_rewards.clear();
            next.heroes.truncate(1);
            next.squad = vec![next.heroes[0].id];
            store.commit(next).unwrap();
            let id = store.hire_random_hero().unwrap();
            let hero = store.profile.hero(id).unwrap();
            *counts
                .entry((hero.class_id.clone(), hero.streak.clone()))
                .or_default() += 1;
            let saved_rng = store.profile.rng_state;
            assert!(store.hire_random_hero().is_err());
            assert_eq!(
                store.profile.rng_state, saved_rng,
                "rejected hire must not consume the saved RNG"
            );
            store = ProfileStore::load_at(dir.file());
            assert_eq!(store.profile.rng_state, saved_rng);
        }
        for (class, streaks) in [
            ("eng", ["rockettur", "dualtur"]),
            ("jug", ["mirror", "element"]),
            ("med", ["armor", "heal"]),
            ("gun", ["critboost", "rofboost"]),
            ("eli", ["firebeam", "icebeam"]),
            ("mer", ["akimbo", "betsy"]),
            ("sni", ["aimbot", "wallhack"]),
            ("nin", ["shuriken", "smoke"]),
        ] {
            for streak in streaks {
                assert!(
                    counts
                        .get(&(class.into(), streak.into()))
                        .copied()
                        .unwrap_or(0)
                        >= 5,
                    "{class} {streak}: {counts:?}"
                );
            }
        }
        println!("SOURCE_HIRE_STREAK_DISTRIBUTION {counts:?}");
    }
    #[test]
    fn hired_popup_leads_queue_and_is_dismissed_once() {
        let dir = TestDir::new("hired-popup");
        let mut store = ProfileStore::load_at(dir.file());
        let mut candidate = store.profile.clone();
        candidate.pending_rewards = vec![RewardNotice::Gold { amount: 5 }];
        store.commit(candidate).unwrap();
        let id = store.hire_random_hero().unwrap();
        assert_eq!(
            store.profile.pending_rewards.first(),
            Some(&RewardNotice::Hired {
                hero_id: id,
                unique: false
            })
        );
        store.dismiss_reward(false).unwrap();
        let reloaded = ProfileStore::load_at(dir.file());
        assert_eq!(
            reloaded.profile.pending_rewards,
            vec![RewardNotice::Gold { amount: 5 }]
        );
    }
}
