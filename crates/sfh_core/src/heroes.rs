//! Source class ranges: Stats_Classes.Init, UnitInfo.InitStats and prepareForGame.
use crate::WeaponId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClassId {
    #[default]
    Engineer,
    Elite,
    Juggernaut,
    Mercenary,
    Sniper,
    Ninja,
    Medic,
    Gunslinger,
    Knight,
}
impl ClassId {
    pub const ALL: [Self; 9] = [
        Self::Engineer,
        Self::Elite,
        Self::Juggernaut,
        Self::Mercenary,
        Self::Sniper,
        Self::Ninja,
        Self::Medic,
        Self::Gunslinger,
        Self::Knight,
    ];
    pub fn id(self) -> &'static str {
        [
            "eng", "eli", "jug", "mer", "sni", "nin", "med", "gun", "akq",
        ][self as usize]
    }
    pub fn name(self) -> &'static str {
        [
            "Engineer",
            "Elite",
            "Juggernaut",
            "Mercenary",
            "Sniper",
            "Ninja",
            "Medic",
            "Gunslinger",
            "Knight",
        ][self as usize]
    }
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.id() == id)
    }
    pub fn size(self) -> f64 {
        [1., 0.95, 1.1, 1.05, 1., 0.95, 0.95, 0.95, 0.9][self as usize]
    }
    pub fn frames(self) -> [u32; 2] {
        [
            [81, 91],
            [21, 31],
            [121, 131],
            [141, 151],
            [101, 111],
            [61, 71],
            [1, 11],
            [41, 51],
            [41, 51],
        ][self as usize]
    }
    pub fn traits(self) -> [&'static str; 2] {
        [
            ["turret1", "turret2"],
            ["coating", "energy"],
            ["deflect", "bomb"],
            ["proof", "bomb"],
            ["magnet", "assist"],
            ["stealth", "dodge"],
            ["aura", "love"],
            ["gunplay", "inspire"],
            ["gunplay", "inspire"],
        ][self as usize]
    }
    pub fn streaks(self) -> [&'static str; 2] {
        [
            ["rockettur", "dualtur"],
            ["firebeam", "icebeam"],
            ["mirror", "element"],
            ["akimbo", "betsy"],
            ["aimbot", "wallhack"],
            ["shuriken", "smoke"],
            ["armor", "heal"],
            ["critboost", "rofboost"],
            ["critboost", "rofboost"],
        ][self as usize]
    }
    pub fn stats(self, level: u32, status: u32) -> HeroStats {
        let ranges = [
            [[85., 185.], [5., 18.], [4., 8.], [3., 7.], [2., 6.]],
            [[90., 205.], [6., 20.], [3., 7.], [2., 6.], [3., 7.]],
            [[130., 300.], [2., 10.], [1., 5.], [2., 6.], [2., 6.]],
            [[105., 230.], [4., 15.], [2., 6.], [3., 7.], [5., 9.]],
            [[70., 140.], [8., 30.], [5., 9.], [1., 4.], [1., 5.]],
            [[75., 150.], [13., 40.], [2., 6.], [5., 9.], [3., 7.]],
            [[90., 195.], [3., 12.], [4., 8.], [1., 5.], [1., 4.]],
            [[80., 160.], [18., 50.], [1., 4.], [4., 8.], [4., 8.]],
            [[115., 255.], [0., 0.], [1., 1.], [5., 10.], [5., 10.]],
        ][self as usize];
        let t = (level as f64 - 1.) / 29.;
        let modifier = if status > 300 {
            1.
        } else if status > 200 {
            0.8
        } else if status > 100 {
            0.5
        } else {
            0.01
        };
        let value = |r: [f64; 2]| ((r[0] + (r[1] - r[0]) * t) * modifier).ceil();
        HeroStats {
            health: value(ranges[0]),
            armor: value([75., 150.]),
            critical: value(ranges[1]),
            aim: value(ranges[2]),
            mobility: value(ranges[3]),
            aggression: value(ranges[4]),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeroStats {
    pub health: f64,
    pub armor: f64,
    pub critical: f64,
    pub aim: f64,
    pub mobility: f64,
    pub aggression: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeroConfig {
    pub class: ClassId,
    pub level: u32,
    pub name: String,
    pub body_frame: u32,
    pub head_frame: u32,
    pub color: u32,
    pub face: u32,
    pub skin: u32,
    pub hair: u32,
    pub scale_modifier: f64,
    pub primary: WeaponId,
    pub secondary: WeaponId,
    /// Source Stats_Perks IDs. Unknown IDs have no effect.
    pub skills: Vec<String>,
    pub trait_id: Option<String>,
    pub streak: Option<String>,
    /// UnitInfo readiness: >300 healthy, >200 tired, >100 injured, otherwise critical.
    pub status: u32,
    pub captain: bool,
    pub no_shoot: bool,
    pub no_aim: bool,
    /// UnitInfo.extra.kills: Score.setKills at match start.
    pub initial_kills: u32,
    pub dont_stop: bool,
    pub stat_modifier: f64,
    pub permanent_regen: bool,
    pub permanent_reflect: bool,
    pub permanent_wallhack: bool,
    pub permanent_akimbo: bool,
    pub streak_multiplier: f64,
    pub primary_level: u32,
    pub secondary_level: u32,
    pub primary_rarity: u8,
    pub secondary_rarity: u8,
    pub primary_upgrades: u32,
    pub secondary_upgrades: u32,
}
impl Default for HeroConfig {
    fn default() -> Self {
        Self {
            class: ClassId::Engineer,
            level: 1,
            name: String::new(),
            body_frame: 81,
            head_frame: 81,
            color: 1,
            face: 1,
            skin: 1,
            hair: 1,
            scale_modifier: 0.,
            primary: WeaponId::Xm8a1,
            secondary: WeaponId::P99,
            skills: vec![],
            trait_id: None,
            streak: None,
            status: 400,
            captain: false,
            no_shoot: false,
            no_aim: false,
            dont_stop: false,
            initial_kills: 0,
            stat_modifier: 0.,
            permanent_regen: false,
            permanent_reflect: false,
            permanent_wallhack: false,
            permanent_akimbo: false,
            streak_multiplier: 1.,
            primary_level: 1,
            secondary_level: 1,
            primary_rarity: 0,
            secondary_rarity: 0,
            primary_upgrades: 0,
            secondary_upgrades: 0,
        }
    }
}
impl HeroConfig {
    pub fn for_class(class: ClassId) -> Self {
        use WeaponId::*;
        let primary = [
            HoneyBadger,
            IonCannon,
            Tesla,
            Smawg,
            Intervention,
            R870,
            Mk48,
            Bm9,
            Knife,
        ][class as usize];
        // Stats_Classes.getDefaultWeapon: first gun of the class's first
        // secondary type; type 1 (SMG) starts with the Bizon.
        let bizon = WeaponId::from_name("Bizon").expect("source Bizon");
        let secondary = [
            Tac45, Knife, bizon, bizon, Tac45, Knife, bizon, Tac45, Knife,
        ][class as usize];
        Self {
            class,
            body_frame: class.frames()[0],
            head_frame: class.frames()[0],
            primary,
            secondary,
            trait_id: Some(class.traits()[0].into()),
            streak: Some(class.streaks()[0].into()),
            ..Self::default()
        }
    }
    /// Unsupported combat effects are reported explicitly; economy/readiness perks are resolved by the profile layer.
    pub fn unsupported_skills(&self) -> Vec<&str> {
        const SUPPORTED: &[&str] = &[
            "bomb",
            "sacrifice",
            "focus",
            "rage",
            "killsteal",
            "tag",
            "detect0",
            "detect1",
            "butter",
            "reload",
            "head0",
            "head1",
            "self0",
            "self1",
            "explo0",
            "explo1",
            "burn0",
            "burn1",
            "none",
            "gold1",
            "gold0",
            "exp1",
            "exp0",
            "tired1",
            "tired0",
            "streak0",
            "streak1",
            "streak2",
            "streak_",
            "streak__",
            "length0",
            "length1",
            "spawn0",
            "spawn1",
            "pickup0",
            "pickup1",
            "regen0",
            "regen1",
            "regen2",
            "damage0",
            "damage1",
            "will",
            "adren",
            "luck0",
            "luck1",
            "dodge",
            "proof",
            "status0",
            "status1",
            "coating",
            "coating_",
            "energy",
            "gunplay",
            "theif",
            "aura",
            "love",
            "inspire",
            "magnet",
            "assist",
            "deflect",
            "stealth",
            "stealth_",
            "dmg1",
            "dmg2",
            "radius",
            "range",
            "auto",
            "burst",
            "ammo1",
            "ammo2",
            "ammo3",
            "rof1",
            "acc1",
            "aim0",
            "aim1",
            "aim2",
            "aim3",
            "headdmg",
            "critdmg",
            "bfire",
            "bice",
            "bacid",
            "bzap",
            "turret1",
            "turret2",
            "boots",
        ];
        self.skills
            .iter()
            .map(String::as_str)
            .chain(self.trait_id.as_deref())
            .filter(|id| !SUPPORTED.contains(id))
            .collect()
    }
    pub fn has(&self, id: &str) -> bool {
        self.trait_id.as_deref() == Some(id) || self.skills.iter().any(|s| s == id)
    }
    pub fn stats(&self) -> HeroStats {
        let base = self.class.stats(self.level, 400);
        let modifier = (if self.status > 300 {
            if self.captain {
                1.15
            } else {
                1.
            }
        } else if self.status > 200 {
            0.8
        } else if self.status > 100 {
            0.5
        } else {
            0.01
        }) + self.stat_modifier;
        // Apply modifier before rounding as UnitInfo.InitStats does.
        let level = self.level;
        let lo = self.class.stats(1, 400);
        let hi = self.class.stats(30, 400);
        let value = |a: f64, b: f64| {
            ((a + (b - a) * (level as f64 - 1.) / 29.) * modifier)
                .ceil()
                .max(1.)
        };
        HeroStats {
            health: value(lo.health, hi.health),
            armor: value(75., 150.),
            critical: if base.critical == 0. {
                0.
            } else {
                value(lo.critical, hi.critical)
            },
            aim: value(lo.aim, hi.aim),
            mobility: value(lo.mobility, hi.mobility),
            aggression: value(lo.aggression, hi.aggression),
        }
    }
}
pub fn streak_cost(id: &str) -> Option<f64> {
    Some(match id {
        "rockettur" | "dualtur" | "firebeam" | "icebeam" => 5.,
        "akimbo" | "betsy" | "critboost" | "rofboost" | "aimbot" | "wallhack" | "mirror"
        | "element" | "heal" => 4.,
        "armor" | "shuriken" => 3.,
        "smoke" => 2.,
        _ => return None,
    })
}
