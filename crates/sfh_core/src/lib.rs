//! Deterministic, fixed-30-tick gameplay for the internal SFH3 slice.
//! Source controller: SFH3_datas/scripts/Movement.as. No rendering dependencies.

mod ai;
mod catalog;
#[cfg(test)]
mod combat_feedback_tests;
mod heroes;
mod ladders;
mod rays;
#[cfg(test)]
mod rules_tests;
pub use heroes::{streak_cost, ClassId, HeroConfig, HeroStats};
pub use rays::{RayEffect, RayPath};
mod abilities;
pub use abilities::{Projectile, StatusEffects, Turret};

pub const TICK_RATE: u32 = 30;
pub const STEP_SECONDS: f64 = 1.0 / TICK_RATE as f64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GameMode {
    Deathmatch,
    #[default]
    TeamDeathmatch,
    GunGame,
    TeamGunGame,
    OneManArmy,
    CaptureTheFlag,
    Domination,
}
impl GameMode {
    pub const ALL: [Self; 7] = [
        Self::Deathmatch,
        Self::TeamDeathmatch,
        Self::GunGame,
        Self::TeamGunGame,
        Self::OneManArmy,
        Self::CaptureTheFlag,
        Self::Domination,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Deathmatch => "dm",
            Self::TeamDeathmatch => "tdm",
            Self::GunGame => "gg",
            Self::TeamGunGame => "tgg",
            Self::OneManArmy => "one",
            Self::CaptureTheFlag => "ctf",
            Self::Domination => "dom",
        }
    }
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.id() == id)
    }
    /// Stats_Misc.getGameMode(id).desc
    pub fn description(self) -> &'static str {
        match self {
            Self::Deathmatch | Self::TeamDeathmatch => "Kill enemies to reach the score.",
            Self::GunGame => "Kill to upgrade your weapon.",
            Self::TeamGunGame => "Kills upgrade your team weapons.",
            Self::OneManArmy => "Work as a team to kill the One Man Army.",
            Self::CaptureTheFlag => "Capture the enemy's flag.",
            Self::Domination => "Capture and hold zones to gain points.",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Deathmatch => "Deathmatch",
            Self::TeamDeathmatch => "Team Deathmatch",
            Self::GunGame => "Gun Game",
            Self::TeamGunGame => "Team Gun Game",
            Self::OneManArmy => "One Man Army",
            Self::CaptureTheFlag => "Capture the Flag",
            Self::Domination => "Domination",
        }
    }
    pub fn default_score(self) -> u32 {
        match self {
            Self::CaptureTheFlag => 3,
            Self::Domination => 50,
            Self::GunGame => 15,
            Self::TeamDeathmatch | Self::TeamGunGame => 25,
            _ => 10,
        }
    }
    pub fn is_team(self) -> bool {
        matches!(
            self,
            Self::TeamDeathmatch | Self::TeamGunGame | Self::CaptureTheFlag | Self::Domination
        )
    }
    pub fn is_gun_game(self) -> bool {
        matches!(self, Self::GunGame | Self::TeamGunGame)
    }
}

/// Exact source weapon IDs with named variants and an indexed full catalog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WeaponId {
    #[default]
    Xm8a1,
    P99,
    Tac45,
    HoneyBadger,
    Ak12,
    FalOsw,
    Knife,
    Katana,
    Vector,
    Bm9,
    Intervention,
    R870,
    Mk48,
    Smawg,
    Panzer,
    Mk32,
    Tesla,
    FlameThrower,
    IonCannon,
    Betsy,
    Shuriken,
    Source(usize),
}
impl WeaponId {
    pub const ALL: [Self; 21] = [
        Self::Xm8a1,
        Self::P99,
        Self::Tac45,
        Self::HoneyBadger,
        Self::Ak12,
        Self::FalOsw,
        Self::Knife,
        Self::Katana,
        Self::Vector,
        Self::Bm9,
        Self::Intervention,
        Self::R870,
        Self::Mk48,
        Self::Smawg,
        Self::Panzer,
        Self::Mk32,
        Self::Tesla,
        Self::FlameThrower,
        Self::IonCannon,
        Self::Betsy,
        Self::Shuriken,
    ];
    pub fn name(self) -> &'static str {
        self.source().name
    }
    pub fn is_pistol(self) -> bool {
        self.source().family == 0
    }
    pub fn is_melee(self) -> bool {
        self.source().family == 2
    }
    pub fn is_projectile(self) -> bool {
        self.source().projectile.starts_with("Proj_")
    }
    pub fn projectile_kind(self) -> &'static str {
        self.source().projectile
    }
    pub fn projectile_visual(self) -> &'static str {
        self.source().visual
    }
    pub fn family(self) -> u8 {
        self.source().family
    }
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|id| id.name() == name)
            .or_else(|| {
                catalog::SOURCE_GUNS
                    .iter()
                    .position(|g| g.name == name)
                    .map(Self::Source)
            })
    }
    pub fn catalog() -> Vec<Self> {
        catalog::SOURCE_GUNS
            .iter()
            .filter_map(|g| Self::from_name(g.name))
            .collect()
    }
    fn source(self) -> catalog::SourceGun {
        let name = match self {
            Self::Source(i) => {
                return catalog::SOURCE_GUNS
                    .get(i)
                    .copied()
                    .expect("invalid source weapon catalog index");
            }
            Self::Xm8a1 => "XM8A1",
            Self::P99 => "P99",
            Self::Tac45 => "TAC 45",
            Self::HoneyBadger => "Honey Badger",
            Self::Ak12 => "AK12",
            Self::FalOsw => "FAL OSW",
            Self::Knife => "Knife",
            Self::Katana => "Katana",
            Self::Vector => "Vector",
            Self::Bm9 => "BM9",
            Self::Intervention => "Intervention",
            Self::R870 => "R870",
            Self::Mk48 => "MK48",
            Self::Smawg => "SMAWG",
            Self::Panzer => "Panzer",
            Self::Mk32 => "MK32",
            Self::Tesla => "Tesla",
            Self::FlameThrower => "Flame Thrower",
            Self::IonCannon => "Ion Cannon",
            Self::Betsy => "Betsy",
            Self::Shuriken => "Shuriken",
        };
        *catalog::SOURCE_GUNS
            .iter()
            .find(|g| g.name == name)
            .unwrap()
    }
    pub fn stats(self, level: u32, rarity: u8, upgrades: u32) -> WeaponStats {
        WeaponStats::from_source(self.source(), level, rarity, upgrades)
    }
    pub fn capacity(self) -> u32 {
        weapon(self).capacity
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GunGameVariant {
    #[default]
    Standard,
    Reverse,
    Rocket,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}
impl Rect {
    pub fn contains(self, p: Vec2) -> bool {
        p.x >= self.x && p.x <= self.x + self.width && p.y >= self.y && p.y <= self.y + self.height
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapRules {
    pub water: Vec<Rect>,
    pub killboxes: Vec<Rect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponTiming {
    pub weapon: WeaponId,
    pub fire_ticks: u32,
    pub reload_ticks: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchConfig {
    pub mode: GameMode,
    pub score_limit: u32,
    /// Optional desktop quick-match timeout; no source timeout is claimed.
    pub time_limit_ticks: Option<u64>,
    /// Units per team (1..=5), or half the FFA roster.
    pub team_size: usize,
    /// Enemy count: 1..=5 in team modes, up to 9 in FFA (total roster <=10).
    pub enemy_team_size: usize,
    /// Multiplier for bot firing opportunity, clamped to 0.25..=3.
    pub bot_difficulty: f64,
    /// Run every unit as a bot: nobody gets the source's human damage rules
    /// (Status.as:292-310). Simulations need it to compare the two sides.
    pub bots_only: bool,
    /// Allow indirect friendly damage (e.g. explosions), as in Bullet.checkSplash.
    /// Direct bullets and melee always pass through teammates in the source.
    pub friendly_fire: bool,
    pub starting_weapon: WeaponId,
    /// Optional roster overrides in unit order, player first.
    pub heroes: Vec<HeroConfig>,
    pub gun_game_variant: GunGameVariant,
    pub map_rules: MapRules,
    pub weapon_timings: Vec<WeaponTiming>,
    pub custom_modifier: String,
    /// MatchSettings.matchType == 0 (campaign): Status.damage scales bot
    /// damage against the player's team like damage against the player.
    pub campaign: bool,
    /// Match RNG seed; None keeps the fixed replay seed used by tests/audits.
    pub seed: Option<u64>,
    /// Hud.as plays "start" (frame 9) and calls Game.startGame at frame 70.
    /// Until then Movement/AI zero keys, block shooting and capture.
    pub start_delay_ticks: u64,
}
impl Default for MatchConfig {
    fn default() -> Self {
        Self {
            mode: GameMode::TeamDeathmatch,
            score_limit: 10,
            time_limit_ticks: None,
            team_size: 2,
            enemy_team_size: 2,
            bot_difficulty: 1.,
            bots_only: false,
            friendly_fire: true,
            starting_weapon: WeaponId::Xm8a1,
            heroes: vec![],
            gun_game_variant: GunGameVariant::Standard,
            map_rules: MapRules::default(),
            weapon_timings: vec![],
            custom_modifier: String::new(),
            campaign: false,
            seed: None,
            start_delay_ticks: 0,
        }
    }
}
impl MatchConfig {
    pub fn source_warnings(&self) -> Vec<String> {
        let mut warnings = vec![];
        if self.mode.is_gun_game()
            && self.gun_game_variant == GunGameVariant::Standard
            && !matches!(self.score_limit, 10 | 15 | 25 | 50 | 75)
        {
            warnings.push(format!(
                "Gun Game score {} has no source ladder; desktop compatibility sequence is used",
                self.score_limit
            ));
        }
        for (i, hero) in self.heroes.iter().enumerate() {
            for id in hero.unsupported_skills() {
                warnings.push(format!("Hero {i}: unsupported source skill {id}"));
            }
            if let Some(id) = hero.streak.as_deref() {
                if streak_cost(id).is_none() {
                    warnings.push(format!("Hero {i}: unknown source streak {id}"));
                }
            }
        }
        warnings
    }
    pub fn for_mode(mode: GameMode) -> Self {
        Self {
            mode,
            score_limit: mode.default_score(),
            ..Self::default()
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MatchOutcome {
    #[default]
    InProgress,
    Winner {
        team: usize,
        unit: Option<usize>,
    },
    Draw,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Flag {
    pub team: usize,
    pub home: Vec2,
    pub carrier: Option<usize>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct HoldPoint {
    pub pos: Vec2,
    pub owner: Option<usize>,
    /// Original NodeHoldpoint flag y: -65 is fully secured, -10 changes owner.
    pub flag_position: f64,
    pub captured_by: Option<usize>,
}
/// Hud.InitEnd constructs ScoreBar once, while the arena keeps running.
#[derive(Clone, Debug, PartialEq)]
pub struct EndScoreboard {
    pub scores: [u32; 2],
    /// Team, score, kills, deaths and dead-at-construction for each unit.
    pub rows: Vec<(usize, i32, u32, u32, bool)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickupKind {
    Health,
    HealthBig,
    Armor,
    ArmorBig,
    Ammo,
    AmmoBig,
}
impl PickupKind {
    pub const ALL: [Self; 6] = [
        Self::Health,
        Self::HealthBig,
        Self::Armor,
        Self::ArmorBig,
        Self::Ammo,
        Self::AmmoBig,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Health => "health",
            Self::HealthBig => "healthbig",
            Self::Armor => "armor",
            Self::ArmorBig => "armorbig",
            Self::Ammo => "ammo",
            Self::AmmoBig => "ammobig",
        }
    }
    pub fn from_id(id: &str) -> Option<Self> {
        let id = id.strip_prefix('$').unwrap_or(id);
        Self::ALL.into_iter().find(|kind| kind.id() == id)
    }
    fn fraction(self) -> f64 {
        if matches!(self, Self::HealthBig | Self::ArmorBig | Self::AmmoBig) {
            1.
        } else {
            0.5
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Pickup {
    pub pos: Vec2,
    pub kind: PickupKind,
    pub respawn_ticks: u32,
    pub taken_ticks: u32,
    /// NodePickup.yRot: +5 degrees per tick, frozen while taken.
    pub y_rot: u32,
    /// False for "$" node names: NodePickup frame "none" (no pad or rim).
    pub ground: bool,
}
impl Pickup {
    pub fn new(pos: Vec2, kind: PickupKind, respawn_ticks: u32) -> Self {
        Self {
            pos,
            kind,
            respawn_ticks,
            taken_ticks: 0,
            y_rot: 0,
            ground: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}
impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    pub fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub crouch: bool,
    pub fire: bool,
    pub reload: bool,
    pub switch_weapon: bool,
    pub skill: bool,
    pub aim: Vec2,
}

#[derive(Clone, Debug)]
pub struct CollisionMask {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}
impl CollisionMask {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Self {
        assert_eq!(
            pixels.len(),
            width as usize * height as usize * 4,
            "mask must be exact RGBA"
        );
        Self {
            width,
            height,
            pixels,
        }
    }
    pub fn sample(&self, x: f64, y: f64) -> [u8; 4] {
        if !x.is_finite() || !y.is_finite() {
            return [0; 4];
        }
        let (x, y) = (x.trunc() as i64, y.trunc() as i64);
        if x < 0 || y < 0 || x >= self.width as i64 || y >= self.height as i64 {
            return [0; 4];
        }
        let i = (y as usize * self.width as usize + x as usize) * 4;
        self.pixels[i..i + 4].try_into().unwrap()
    }
    pub fn solid(&self, x: f64, y: f64) -> bool {
        let [r, g, b, a] = self.sample(x, y);
        let rgb = (r as u32) << 16 | (g as u32) << 8 | b as u32;
        // Movement.hitTest: alpha ff and RGB hex does not contain "00000".
        a == 255 && rgb > 15 && rgb & 0x0f_ffff != 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct WaypointAction {
    pub pos: Vec2,
    pub size: Vec2,
    pub action: String,
}
#[derive(Clone, Debug, Default)]
pub struct Waypoint {
    pub id: String,
    pub pos: Vec2,
    pub connections: Vec<String>,
    pub actions: Vec<WaypointAction>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Tracer {
    pub from: Vec2,
    pub to: Vec2,
    pub team: usize,
    pub life: u8,
    /// Collision diagnostics retain from/to; only these source dashes are drawn.
    pub segments: Vec<[Vec2; 2]>,
    pub layers: Vec<TracerLayer>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TracerLayer {
    pub width: f64,
    pub color: u32,
    pub alpha: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub enum BulletImpactTarget {
    Unit {
        shielded: bool,
        spawn_protected: bool,
    },
    Wall {
        color: u32,
    },
    Turret,
    /// PhysWorld actor (ragdoll) hit in Bullet.hitTestAll.
    Corpse,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Headshot {
        pos: Vec2,
    },
    /// Bullet constructor position, before movement or equipment can change it.
    Muzzle {
        pos: Vec2,
        weapon: &'static str,
    },
    /// Guns.shoot / Killstreak_Turret createParticle "shell": `rot` in
    /// degrees, `flip` is MC.scaleX (0 for turrets).
    Shell {
        pos: Vec2,
        rot: f64,
        flip: f64,
        weapon: &'static str,
    },
    /// Bullet.doHitEffect samples armor/material before applying damage.
    BulletImpact {
        pos: Vec2,
        effect_pos: Vec2,
        weapon: &'static str,
        target: BulletImpactTarget,
    },
    /// Bullet_Proj_Basic/Follow/Stick/Bounce: Game.createEffect at every
    /// movement-step sample. The effect keeps animating on its own, so these
    /// samples are the rocket/grenade trail. `detail` marks the second call
    /// the source only makes when `SD.graphPart` is non-zero.
    Effect {
        pos: Vec2,
        id: &'static str,
        detail: bool,
    },
    /// Bullet_Proj_Frames: bitscreen.paint of the projectile animation; the
    /// bit screen is cleared every frame, so the paint lasts one tick.
    /// `frame` is the 0-based atlas frame (`BH.getBit` frame - 1).
    Paint {
        pos: Vec2,
        id: &'static str,
        frame: u32,
        detail: bool,
    },
    Shot {
        unit: usize,
        weapon: &'static str,
        /// Guns.shoot only calls playScreenSound when its soundFrames timer is clear.
        play_sound: bool,
    },
    Hit {
        unit: usize,
        attacker: usize,
        damage: f64,
        headshot: bool,
    },
    Death {
        unit: usize,
        attacker: usize,
        impact: CorpseImpact,
    },
    /// Lethal weapon metadata captured at impact, before equipment can change.
    KillFeed {
        unit: usize,
        attacker: usize,
        weapon: Option<&'static str>,
    },
    Respawn {
        unit: usize,
    },
    Reload {
        unit: usize,
    },
    Reloaded {
        unit: usize,
    },
    Victory {
        team: usize,
    },
    FlagTaken {
        unit: usize,
        team: usize,
    },
    FlagReturned {
        team: usize,
    },
    FlagCaptured {
        unit: usize,
        team: usize,
    },
    PointCaptured {
        point: usize,
        team: usize,
    },
    Juggernaut {
        unit: usize,
    },
    MatchDraw,
    Achievement {
        id: &'static str,
        amount: u64,
    },
    Skill {
        unit: usize,
        id: String,
        /// Actor position before a skill mutates it (for teleport departure FX).
        origin: Vec2,
    },
    Explosion {
        pos: Vec2,
        radius: f64,
    },
    Pickup {
        unit: usize,
        pickup: usize,
        kind: PickupKind,
    },
    /// Bullet.hitType "corpse": PhysWorld.hitCorpse impulses for ragdoll `corpse`
    /// (index into World::corpses), pushed away from `from` with `force`.
    CorpseHit {
        corpse: usize,
        pos: Vec2,
        from: Vec2,
        force: f64,
    },
    /// Particle "text"/"slowText" with a symbol4054 bigText frame label.
    BigText {
        pos: Vec2,
        id: &'static str,
    },
    /// A source sound cue (SH.playSound, or Game.playScreenSound when `pos`
    /// is set and the listener decides whether it is on screen).
    Sound {
        id: &'static str,
        pos: Option<Vec2>,
    },
}

/// Impact data from the killing hit, before the shooter can change weapons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CorpseImpact {
    pub force: f64,
    pub break_chance: f64,
    pub explosion: Option<Vec2>,
    pub headshot: bool,
}

/// Numeric source combat stats after GunInfo level, rarity, and upgrade bits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponStats {
    pub name: &'static str,
    pub family: u8,
    pub damage: f64,
    pub capacity: u32,
    pub spare: u32,
    pub range: f64,
    /// Stats_Guns.rps after rarity/upgrades, clamped as in prepareForGame.
    pub rps: f64,
    pub cooldown: u32,
    pub recoil: f64,
    pub muzzle_x: f64,
    pub muzzle_y: f64,
    pub automatic: bool,
    pub infinite_spare: bool,
    pub pellets: u32,
    pub burst: u32,
    pub splash: f64,
    pub splash_multiplier: f64,
    /// PhysWorld's impulse and per-joint break probability; never soldier knockback.
    pub corpse_force: f64,
    pub body_break: f64,
    pub fire: f64,
    pub acid: f64,
    pub ice: f64,
    pub zap: f64,
    pub crit: f64,
    pub head_damage: f64,
    pub crit_damage: f64,
    pub no_head: bool,
    pub no_crit: bool,
    pub no_clip: bool,
    /// GunInfo.noAmmo: shots never consume ammo (Gun Game no-clip guns).
    pub no_ammo: bool,
    pub is_turret: bool,
    pub consume: f64,
    pub reflect_frames: u32,
    pub jam: f64,
    pub loudness: f64,
    pub vision: f64,
    visual: &'static str,
    line_flag: bool,
    pub self_damage: f64,
    projectile: &'static str,
    params: &'static [f64],
}
impl WeaponStats {
    pub fn projectile_kind(self) -> &'static str {
        self.projectile
    }
    pub fn projectile_visual(self) -> &'static str {
        self.visual
    }
    pub fn projectile_parameters(self) -> &'static [f64] {
        self.params
    }
    pub fn is_projectile(self) -> bool {
        self.projectile.starts_with("Proj_")
    }

    fn from_source(g: catalog::SourceGun, level: u32, rarity: u8, upgrades: u32) -> Self {
        let mut damage = g.damage;
        let mut range = g.range;
        let mut aim = g.aim;
        let mut rps = g.rps;
        let mut capacity = g.capacity;
        let mut pellets = g.extra("multiShots", if g.family == 6 { 5. } else { 1. }) as u32;
        let mut burst = g.extra("burst", if g.fire_type == 2 { 3. } else { 0. }) as u32;
        let mut fire = g.extra("fire", 0.);
        let mut acid = g.extra("acid", 0.);
        let mut ice = g.extra("ice", 0.);
        let mut zap = g.extra("zap", 0.);
        let mut head = g.extra("headDmg", 0.);
        let mut crit = g.extra("crit", 0.);
        let mut crit_damage = g.extra("critDmg", 0.);
        if rarity == 3 {
            for &(key, value) in g.perfect {
                match key {
                    "dmg" => damage = value,
                    "range" => range = value * 10.,
                    "aim" => aim = value,
                    "rps" => rps = value,
                    "clipSize" => capacity = value as u32,
                    "multiShots" => pellets = value as u32,
                    "burst" => burst = value as u32,
                    "fire" => fire = value,
                    "acid" => acid = value,
                    "ice" => ice = value,
                    "zap" => zap = value,
                    "crit" => crit = value,
                    "headDmg" => head = value,
                    "critDmg" => crit_damage = value,
                    _ => {}
                }
            }
        }
        let rarity_mult = match rarity {
            1 => 1.03,
            2 => 1.06,
            3 => 1.1,
            4 => 0.9,
            5 => 0.95,
            _ => 1.,
        };
        damage *= rarity_mult;
        range *= rarity_mult;
        aim *= rarity_mult;
        rps *= rarity_mult;
        if upgrades & 1 != 0 {
            damage *= 1.1;
        }
        if upgrades & 2 != 0 {
            rps *= 1.1;
        }
        if upgrades & 4 != 0 {
            aim *= 1.1;
        }
        if upgrades & 8 != 0 {
            capacity = (capacity as f64 * 1.3) as u32;
        }
        damage *= 1. + 1.5 * (level as f64 - 1.) / 29.;
        Self {
            is_turret: false,
            name: g.name,
            family: g.family,
            damage,
            capacity,
            spare: (g.extra("clipSpare", 2.) * capacity as f64) as u32,
            range,
            rps: rps.min(10.),
            cooldown: ((10. - rps.min(10.) + 0.2) * 2. + 0.8) as u32,
            recoil: 10. - aim.min(99.) * 0.1,
            muzzle_x: g.muzzle_x,
            muzzle_y: g.muzzle_y,
            automatic: g.fire_type == 1,
            infinite_spare: matches!(g.family, 0 | 1),
            pellets,
            burst,
            splash: g.extra(
                "splash",
                match g.family {
                    2 => 30.,
                    8 => 100.,
                    9 => 75.,
                    _ => 0.,
                },
            ),
            splash_multiplier: g.extra(
                "splashMult",
                match g.family {
                    2 => 1.,
                    8 => 0.7,
                    9 => 0.8,
                    _ => 0.,
                },
            ),
            corpse_force: g.combat(
                rarity,
                "force",
                match g.family {
                    2 => 10.,
                    3 | 10 => 5.,
                    5 | 6 => 15.,
                    7 => 7.,
                    8 => 25.,
                    9 => 1.,
                    _ => 3.,
                },
            ),
            body_break: g.combat(
                rarity,
                "bodBreak",
                match g.family {
                    0 | 1 | 3 | 4 | 10 => 0.01,
                    2 | 5 | 6 => 0.1,
                    8 => 0.25,
                    _ => 0.,
                },
            ),
            fire,
            acid,
            ice,
            zap,
            crit,
            head_damage: head,
            crit_damage,
            no_head: g.extra("noHead", 0.) != 0.,
            no_crit: g.extra("noCrit", 0.) != 0.,
            no_clip: g.extra("noClip", if matches!(g.family, 9 | 10) { 1. } else { 0. }) != 0.,
            no_ammo: false,
            consume: g.combat(rarity, "consume", 1.),
            reflect_frames: g.combat(rarity, "reflectFrames", 0.) as u32,
            jam: if rarity == 4 && g.family != 2 {
                0.08
            } else {
                0.
            },
            loudness: g.combat(rarity, "loud", 0.),
            vision: g.combat(rarity, "vision", 0.5),
            visual: if rarity == 3 {
                g.perfect_visual.unwrap_or(g.visual)
            } else {
                g.visual
            },
            line_flag: if rarity == 3 {
                g.perfect_line_flag.unwrap_or(g.line_flag)
            } else {
                g.line_flag
            },
            self_damage: g.extra("selfDmg", if g.family == 2 { 0. } else { 1. }),
            projectile: if rarity == 3 {
                g.perfect_projectile.unwrap_or(g.projectile)
            } else {
                g.projectile
            },
            params: if rarity == 3 {
                g.perfect_params.unwrap_or(g.params)
            } else {
                g.params
            },
        }
    }
}
fn weapon(id: WeaponId) -> WeaponStats {
    id.stats(1, 0, 0)
}

#[derive(Clone, Debug)]
pub struct Unit {
    /// Foot origin in original Flash pixels, Y increases downwards.
    pub pos: Vec2,
    pub vel: Vec2,
    pub aim: Vec2,
    pub team: usize,
    pub hp: f64,
    pub armor: f64,
    pub hp_max: f64,
    pub armor_max: f64,
    pub dead: bool,
    pub respawn_ticks: u32,
    pub spawn_ticks: u32,
    pub ammo: u32,
    pub spare_ammo: u32,
    pub reload_ticks: u32,
    pub facing_left: bool,
    pub animation: &'static str,
    pub anim_tick: u32,
    pub grounded: bool,
    pub in_water: bool,
    pub target: Option<usize>,
    pub crouching: bool,
    pub fire_ticks: u32,
    /// Guns.dualFire: isDual weapons (dual pistols, melee) alternate their
    /// arm clip between "<frame>_fire" and "<frame>_fire2" on every shot.
    pub dual_fire: bool,
    /// The current fire clip is "<frame>_fire2" (dualFire was set when fired).
    pub fire_alt: bool,
    pub weapon_slot: usize,
    pub weapon_name: &'static str,
    pub rotation: f64,
    pub kills: u32,
    pub deaths: u32,
    pub score: i32,
    pub suicides: u32,
    pub betrayals: u32,
    pub captures: u32,
    pub headshots: u32,
    pub loadout: [WeaponId; 2],
    pub hero: HeroConfig,
    source_geometry: bool,
    /// Unit.setJug scale bonus (0.3 while the One Man Army).
    pub jug_scale: f64,
    /// Movement.dontStop from conveyor surfaces 999966/666666 this tick.
    pub surface_dont_stop: bool,
    /// MatchSettings gg/tgg: Guns.setGuns uses the Gun Game rules.
    pub gun_game: bool,
    source_weapon_shoulder: Option<Vec2>,
    source_weapon_registration: Option<Vec2>,
    pub critical_chance: f64,
    pub mobility: f64,
    pub streak_charge: f64,
    pub streak_ticks: u32,
    pub status: StatusEffects,
    /// Status.EnterFrame builds its presentation before decrementing timers.
    /// This snapshot never drives damage, input or other simulation decisions.
    pub status_visual: Option<StatusEffects>,
    /// Status.fc advances only while AI.EnterFrame runs the status handler.
    pub status_frame: u64,
    skill_latch: bool,
    saved_loadout: Option<([WeaponId; 2], [[u32; 2]; 2])>,
    /// GunInfo upgrades rolled for the temporary Betsy/Shuriken weapon.
    temp_upgrades: u32,
    cooldown: u32,
    /// Guns.soundFrames is shared across both weapon slots on this unit.
    sound_frames: u32,
    ammo_fraction: f64,
    burst_remaining: u32,
    fire_latch: bool,
    jump_latch: bool,
    switch_latch: bool,
    inventory: [[u32; 2]; 2],
    pub regen_delay: u32,
    fall_ticks: u32,
    climb: i8,
    climb_ticks: u32,
    climb_size: u8,
    jump_climb: bool,
    hard_land_ticks: u32,
    recoil: f64,
    slide: f64,
    nav: Option<usize>,
    nav_ticks: u32,
    ai: ai::BotState,
    /// AI.setDiffStats: the starting weapon had more than 0.5 vision.
    ai_long_view: bool,
    /// Torso of this unit's newest ragdoll; bots keep aiming at it (AI.as:547).
    pub corpse: Option<Vec2>,
}
impl Unit {
    pub fn new(pos: Vec2, team: usize) -> Self {
        Self {
            pos,
            vel: Vec2::default(),
            aim: Vec2::new(pos.x + 200., pos.y - 50.),
            team,
            hp: 85.,
            armor: 75.,
            hp_max: 85.,
            armor_max: 75.,
            dead: false,
            respawn_ticks: 0,
            // UnitMC.spawn frames 31..64; frame64 calls spawned() and clears
            // the otherwise non-decrementing source sSpawn flag.
            spawn_ticks: 34,
            ammo: 30,
            spare_ammo: 60,
            reload_ticks: 0,
            facing_left: false,
            animation: "spawn",
            anim_tick: 0,
            grounded: false,
            in_water: false,
            target: None,
            crouching: false,
            fire_ticks: 0,
            dual_fire: false,
            fire_alt: false,
            weapon_slot: 0,
            weapon_name: "XM8A1",
            rotation: 0.,
            kills: 0,
            deaths: 0,
            score: 0,
            suicides: 0,
            betrayals: 0,
            captures: 0,
            headshots: 0,
            loadout: [WeaponId::Xm8a1, WeaponId::P99],
            source_geometry: false,
            jug_scale: 0.,
            surface_dont_stop: false,
            gun_game: false,
            source_weapon_shoulder: None,
            source_weapon_registration: None,
            hero: HeroConfig::default(),
            critical_chance: 0.05,
            mobility: 3.,
            streak_charge: 0.,
            streak_ticks: 0,
            status: StatusEffects::default(),
            status_visual: None,
            status_frame: 0,
            skill_latch: false,
            ai_long_view: false,
            corpse: None,
            saved_loadout: None,
            temp_upgrades: 0,
            cooldown: 0,
            sound_frames: 0,
            ammo_fraction: 0.,
            burst_remaining: 0,
            fire_latch: false,
            jump_latch: false,
            switch_latch: false,
            inventory: [[30, 60], [10, 0]],
            regen_delay: 0,
            fall_ticks: 0,
            climb: 0,
            climb_ticks: 0,
            climb_size: 0,
            jump_climb: false,
            hard_land_ticks: 0,
            recoil: 3.,
            slide: 0.,
            nav: None,
            nav_ticks: 0,
            ai: ai::BotState::default(),
        }
    }
    /// Guns.swapGuns when a flag is taken (sidearm) or given back (primary).
    /// It returns early while a killstreak weapon is out (curGun.ksWeap).
    fn flag_swap(&mut self, slot: usize) {
        if self.saved_loadout.is_some() {
            return;
        }
        self.inventory[self.weapon_slot] = [self.ammo, self.spare_ammo];
        self.weapon_slot = slot;
        self.dual_fire = false;
        [self.ammo, self.spare_ammo] = self.inventory[slot];
        self.weapon_name = self.loadout[slot].name();
        self.reload_ticks = 0;
        self.burst_remaining = 0;
    }
    pub fn gun_stats(&self) -> WeaponStats {
        let (level, rarity, upgrades) = if self.saved_loadout.is_some() {
            (self.hero.level, 0, self.temp_upgrades)
        } else if self.weapon_slot == 0 {
            (
                self.hero.primary_level,
                self.hero.primary_rarity,
                self.hero.primary_upgrades,
            )
        } else {
            (
                self.hero.secondary_level,
                self.hero.secondary_rarity,
                self.hero.secondary_upgrades,
            )
        };
        let mut g = self.loadout[self.weapon_slot].stats(level, rarity, upgrades);
        let h = &self.hero;
        // Guns.as:61-74: Gun Game skips setGunMods; the primary gets infSpare
        // and noAmmo when it has no clip or no clip spare.
        if self.gun_game {
            if self.weapon_slot == 0 {
                g.infinite_spare = true;
                g.no_ammo = g.no_clip || g.spare == 0;
                g.spare = 0;
            }
            return g;
        }
        if g.family != 2 {
            // Guns.setGunMods changes uint clipSize/clipSpare first, then
            // setAmmoAmount calculates reserves from the final clip size.
            let mut clip_spare = self.loadout[self.weapon_slot]
                .source()
                .extra("clipSpare", 2.) as u32;
            if h.has("dmg1") {
                g.damage *= 1.05;
            }
            for (key, mult) in [
                ("bfire", 0.8),
                ("bice", 0.95),
                ("bacid", 0.85),
                ("bzap", 0.9),
            ] {
                if h.has(key) {
                    g.damage *= mult;
                    match key {
                        "bfire" => g.fire += 0.1,
                        "bice" => g.ice += 0.1,
                        _ => g.acid += 0.1,
                    }
                }
            }
            if h.has("radius") {
                g.splash *= 1.2;
            }
            if h.has("range") {
                g.range *= 1.2;
            }
            if h.has("auto") && self.weapon_slot == 0 {
                g.damage *= 0.8;
                g.automatic = true;
            }
            // Guns.setGunMods: the damage/fireType change is primary-only, but
            // Guns.shoot checks skills.burst for every slot with curGun.burst
            // (Stats_Guns default 3, 5 on some Custom rarities).
            if h.has("burst") {
                if self.weapon_slot == 0 {
                    g.damage *= 0.65;
                    g.automatic = false;
                }
                if g.burst == 0 {
                    g.burst = 3;
                }
            }
            if h.has("ammo1") {
                g.capacity = (g.capacity as f64 * 1.3) as u32;
            }
            if h.has("ammo2") {
                clip_spare *= 2;
            }
            if h.has("ammo3") {
                g.capacity = ((g.capacity * (clip_spare + 1)) as f64 * 0.7) as u32;
                clip_spare = 0;
                g.no_clip = true;
            }
            // Source caps total carried ammunition at 999. Weapons with
            // noClip discard clipSpare before this cap is applied.
            if g.no_clip {
                clip_spare = 0;
            }
            if !g.infinite_spare {
                let total = (g.capacity * (clip_spare + 1)).min(999);
                g.capacity = g.capacity.min(total);
                g.spare = total - g.capacity;
            }
        } else if h.has("dmg2") {
            g.damage *= 1.1;
        }
        if g.no_clip || g.infinite_spare {
            g.spare = 0;
        }
        g
    }
    fn animate(&mut self, name: &'static str) {
        if self.animation != name {
            self.animation = name;
            self.anim_tick = 0
        }
    }
    /// Guns.dynRecoilMod: dynRecoil scaled by crouch / air / movement perks.
    pub fn recoil_upper(&self) -> f64 {
        let recoil = self.recoil;
        if self.crouching {
            recoil * if self.hero.has("aim3") { 0.3 } else { 0.6 }
        } else if self.hero.has("aim0") || !self.hero.has("aim2") {
            let nervous = self.hero.has("aim0");
            recoil
                * if !self.grounded {
                    if nervous {
                        1.4
                    } else {
                        1.2
                    }
                } else if self.vel.x != 0. {
                    if nervous {
                        1.3
                    } else {
                        1.1
                    }
                } else {
                    1.
                }
        } else {
            recoil
        }
    }
    /// Unit.scale: class size + extra.scale, +0.3 while the One Man Army.
    pub fn size_scale(&self) -> f64 {
        (self.hero.class.size() + self.hero.scale_modifier + self.jug_scale).max(0.01)
    }
    fn hit_bounds(&self) -> (Vec2, Vec2, f64) {
        let scale = self.size_scale();
        let (width, height, neck) = if self.source_geometry {
            (
                13. * scale,
                if self.crouching {
                    50. * scale
                } else {
                    78. * scale
                },
                if self.crouching {
                    38. * scale
                } else {
                    64. * scale
                },
            )
        } else {
            (
                15.,
                if self.crouching { 37. } else { 56. },
                if self.crouching { 23. } else { 42. },
            )
        };
        (
            Vec2::new(self.pos.x - width, self.pos.y - height),
            Vec2::new(self.pos.x + width, self.pos.y),
            self.pos.y - neck,
        )
    }
    pub fn shoulder(&self) -> Vec2 {
        if let Some(offset) = self.source_weapon_shoulder {
            return Vec2::new(self.pos.x + offset.x, self.pos.y + offset.y);
        }
        Vec2::new(
            self.pos.x,
            self.pos.y - if self.crouching { 28. } else { 45. },
        )
    }
    /// Source arm1 registration transformed by the active body animation.
    pub fn set_source_weapon_shoulder(&mut self, offset: Option<Vec2>) {
        self.source_weapon_shoulder = offset;
    }
    /// Raw arm1hold local registration, copied to arm1 by UnitMC.EnterFrame.
    pub fn set_source_weapon_registration(&mut self, registration: Option<Vec2>) {
        self.source_weapon_registration = registration;
    }
    fn hit(&self, mask: &CollisionMask, x: f64, y: f64) -> bool {
        mask.solid(self.pos.x + x, self.pos.y + y)
    }
    fn do_jump(&mut self, multiplier: f64) -> bool {
        if self.crouching
            || self.climb != 0
            || self.hard_land_ticks > 0
            || self.spawn_ticks > 0
            || !self.grounded
        {
            return false;
        }
        self.pos.y -= 6.;
        self.vel.y -= 13. * multiplier;
        self.grounded = false;
        self.animate("jump");
        true
    }
    /// Unit.as surface colour under the feet (water reads as 6699ff).
    pub fn surface(&self, mask: &CollisionMask) -> u32 {
        if self.in_water {
            return 0x6699ff;
        }
        let [r, g, b, _] = mask.sample(self.pos.x, self.pos.y + 1.);
        (r as u32) << 16 | (g as u32) << 8 | b as u32
    }
    fn move_tick(&mut self, input: Input, mask: &CollisionMask) {
        let surface = self.surface(mask);
        let (mut max_mod, mut brake_mod, mut jump_mod, mut grav_mod, mut move_mod) =
            (1., 1., 1., 1., 0.);
        // Unit.as:597-600,702-705: conveyors set mov.dontStop for the AI.
        // The 990000 "mechlaser" branch reads a Stats_Guns item that does not
        // exist in the export, so it never deals damage and is not ported.
        self.surface_dont_stop = matches!(surface, 0x999966 | 0x666666);
        match surface {
            0x33cc99 | 0x32cb99 => self.fall_ticks = 0,
            0x999966 => move_mod = 2.,
            0x666666 => move_mod = 5.,
            0x3360ff => jump_mod = 1.15,
            0x3363ff | 0x3262ff => grav_mod = 0.5,
            0x3366ff | 0x3369ff => jump_mod = 1.4,
            0x600060 => {
                self.fall_ticks = 0;
                jump_mod = 0.8;
                grav_mod = 0.5
            }
            0x6600ff => {
                self.fall_ticks = 0;
                jump_mod = 1.4;
                grav_mod = 0.3
            }
            0x620060 => {
                self.fall_ticks = 0;
                jump_mod = 0.75;
                grav_mod = 0.45
            }
            0x6200ff => {
                self.fall_ticks = 0;
                jump_mod = 1.1;
                grav_mod = 0.3
            }
            0x6699ff => {
                max_mod = 0.8;
                brake_mod = 1.8;
                jump_mod = 0.8
            }
            0xffffff => brake_mod = 2.,
            0x00ffff => jump_mod = 1.8,
            0x0066ff | 0x0069ff => {
                self.do_jump(1.);
            }
            0x0077ff | 0x0079ff => {
                self.do_jump(1.4);
            }
            0x0096ff | 0x0099ff => {
                self.do_jump(2.);
            }
            0xff6699 | 0xff6666 => {
                self.do_jump(0.3);
                self.fall_ticks = 0;
                if self.vel.y > -2.4 {
                    self.vel.y -= if surface == 0xff6699 { 1.1 } else { 0.7 }
                }
            }
            _ => {}
        }
        if input.jump && !self.jump_latch {
            self.do_jump(jump_mod);
        }
        self.jump_latch = input.jump;
        self.crouching = (self.grounded && input.crouch && self.hard_land_ticks == 0)
            || (self.crouching && (self.hit(mask, -17., -45.) || self.hit(mask, 17., -45.)));
        let direction = if self.hard_land_ticks > 0 || self.spawn_ticks > 0 {
            0.
        } else if input.left {
            -1.
        } else if input.right {
            1.
        } else {
            0.
        };
        let mut next = "idle";
        if direction != 0. {
            self.vel.x += direction * if self.grounded { 1.8 } else { 1.4 };
            let max = if self.crouching { 4. } else { 9.5 } * max_mod;
            if direction < 0. && self.vel.x < -max {
                self.vel.x = -max
            }
            if direction > 0. && self.vel.x > max {
                self.vel.x = max
            }
            let backward = (direction < 0.) != self.facing_left;
            next = if self.crouching {
                if backward {
                    "duckrunback"
                } else {
                    "duckrun"
                }
            } else if backward {
                "runback1"
            } else {
                "run1"
            };
        } else {
            let brake = if !self.grounded {
                0.4
            } else if self.crouching {
                0.5
            } else {
                1.7
            } * brake_mod;
            // Keep source's two independent checks (not a generic friction lerp).
            if self.vel.x > brake {
                self.vel.x -= brake
            }
            if self.vel.x < -brake {
                self.vel.x += brake
            }
            if self.vel.x > -brake - 0.1 && self.vel.x < brake + 0.1 {
                self.vel.x = 0.
            }
        }
        if self.climb != 0 {
            self.vel.x = self.climb as f64 * 5.
        }
        self.pos.x += self.vel.x + move_mod;
        // No source modSlide is active in the selected baseline loadout.
        self.vel.x += self.slide;
        self.slide = 0.;
        self.pos.y += self.vel.y;
        let floor_offset = if self.climb != 0 {
            if self.jump_climb {
                14.
            } else {
                6.
            }
        } else {
            8.
        };
        let floor_x = if self.climb != 0 && self.jump_climb {
            self.climb as f64 * 5.
        } else {
            0.
        };
        // Source loops have no bound. Limit corrupt-mask escape work to prevent a hang.
        for _ in 0..256 {
            if self.hit(mask, floor_x, floor_offset) && !self.hit(mask, floor_x, -1.) {
                self.pos.y += 0.5
            } else {
                break;
            }
        }
        if self.hit(mask, 0., 1.) {
            if self.fall_ticks >= 39 {
                // UnitMC.landhard frames 459..499; frame499 clears the lock.
                self.hard_land_ticks = 41;
            }
            if self.vel.y > 0. {
                next = if direction < 0. {
                    if self.facing_left {
                        "landrun1"
                    } else {
                        "landrunback1"
                    }
                } else if direction > 0. {
                    if self.facing_left {
                        "landrunback1"
                    } else {
                        "landrun1"
                    }
                } else {
                    "land"
                };
            }
            self.grounded = true;
            self.vel.y = 0.;
            self.fall_ticks = 0;
        } else {
            if self.vel.y > 0. {
                self.fall_ticks += 1
            }
            self.grounded = false;
            next = if self.vel.y < 0. { "jump" } else { "fall" };
            self.vel.y = (self.vel.y + 0.8 * grav_mod).min(20. * grav_mod);
        }
        for _ in 0..256 {
            if self.hit(mask, 0., -50.) {
                self.pos.y += 1.;
                self.vel.y = self.vel.y.max(0.)
            } else {
                break;
            }
        }
        let mut climb_direction = 0;
        for (side, pressed) in [(1, input.right), (-1, input.left)] {
            let sx = side as f64 * 17.;
            if pressed && !self.hit(mask, sx, -55.) {
                if self.hit(mask, sx, -40.) {
                    self.climb_size = 2;
                    climb_direction = side
                } else if self.hit(mask, sx, -20.) {
                    self.climb_size = 1;
                    climb_direction = side
                }
            }
            for _ in 0..256 {
                if self.hit(mask, sx, -20.)
                    || self.hit(mask, sx, -25.)
                    || self.hit(mask, sx, -35.)
                    || (!self.crouching && self.hit(mask, sx, -45.))
                {
                    self.pos.x -= side as f64
                } else {
                    break;
                }
            }
        }
        for _ in 0..256 {
            if self.hit(mask, 0., 0.) {
                self.pos.y -= 0.5
            } else {
                break;
            }
        }
        if climb_direction != 0
            && self.climb == 0
            && !self.crouching
            && self.hard_land_ticks == 0
            && self.spawn_ticks == 0
        {
            self.climb = climb_direction;
            self.jump_climb = !self.grounded;
            self.vel.y = if self.climb_size == 1 { -7. } else { -10. };
            // UnitMC frames 446/458 clear climb: baked metadata can refine duration.
            self.climb_ticks = if self.climb_size == 1 { 5 } else { 12 };
        }
        if self.grounded {
            let mut left = -10.;
            let mut right = -10.;
            for _ in 0..30 {
                if !self.hit(mask, -10., left) {
                    left += 1.
                } else {
                    break;
                }
            }
            for _ in 0..30 {
                if !self.hit(mask, 10., right) {
                    right += 1.
                } else {
                    break;
                }
            }
            // Deliberate deviation from Movement.as: on a bevelled ledge lip
            // the lower probe finds the lip, not a slope, and the source tilts
            // the hero over the drop. Only tilt when the ground keeps going
            // 10px further out on the lower side (a real slope).
            let lower = if right > left { 20. } else { -20. };
            let continues = (-10..30).any(|dy| self.hit(mask, lower, left.max(right) + dy as f64));
            let to = if left < 20. && right < 20. && (left == right || continues) {
                (right - left).atan2(20.).to_degrees()
            } else {
                0.
            };
            self.rotation += (to - self.rotation) * 0.3;
        } else {
            self.rotation *= 0.7
        }
        if self.crouching && direction == 0. {
            next = "duck"
        }
        if self.climb != 0 {
            next = if self.climb_size == 1 {
                "climbsmall"
            } else {
                "climbbig"
            }
        }
        if self.hard_land_ticks > 0 {
            next = "landhard"
        }
        if self.spawn_ticks > 0 {
            next = "spawn"
        }
        self.animate(next);
    }
}

fn next_random(rng: &mut u64) -> f64 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    (*rng >> 11) as f64 / ((1u64 << 53) as f64)
}
/// GunInfo constructor: each of the 5 upgrade bits has a 10% chance.
fn roll_upgrades(rng: &mut u64) -> u32 {
    (0..5).fold(0, |bits, i| {
        if next_random(rng) < 0.1 {
            bits | 1 << i
        } else {
            bits
        }
    })
}

/// All steps are one 1/30 second simulation tick; render time never enters World.
#[derive(Clone)]
pub struct World {
    pub mask: CollisionMask,
    pub units: Vec<Unit>,
    pub tick: u64,
    pub scores: [u32; 2],
    pub winner: Option<usize>,
    pub tracers: Vec<Tracer>,
    pub ray_effects: Vec<RayEffect>,
    pub events: Vec<Event>,
    pub score_limit: u32,
    pub rifle_reload_ticks: u32,
    pub pistol_reload_ticks: u32,
    pub waypoints: Vec<Waypoint>,
    pub spawns: Vec<Vec2>,
    pub config: MatchConfig,
    pub finished: bool,
    pub winning_unit: Option<usize>,
    pub outcome: MatchOutcome,
    pub end_scoreboard: Option<EndScoreboard>,
    pub flags: Vec<Flag>,
    pub holdpoints: Vec<HoldPoint>,
    pub juggernaut: Option<usize>,
    /// Game.beamDelay: ticks before another fire/ice beam may start.
    pub beam_delay: u32,
    /// PhysWorld.actors rdBody positions, refreshed by the ragdoll layer.
    pub corpses: Vec<Vec2>,
    /// Index of the human unit; usize::MAX in a bots-only match.
    pub controlled_unit: usize,
    pub pickups: Vec<Pickup>,
    pub projectiles: Vec<Projectile>,
    pub turrets: Vec<Turret>,
    objective_nodes: Option<([Vec2; 2], Vec<Vec2>)>,
    team_spawns: Option<[Vec<Vec2>; 2]>,
    /// Arena.ctfFlip: CTF swaps flag homes and spawnsT1/T2 half the time.
    pub ctf_flip: bool,
    spawn_waypoints: Vec<(Vec2, String)>,
    rng: u64,
    hit_context: Option<WeaponStats>,
    impact_origin: Option<Vec2>,
    bot_controlled_tick: bool,
    post_match: bool,
}
impl World {
    pub fn new(mask: CollisionMask, spawns: Vec<Vec2>, waypoints: Vec<Waypoint>) -> Self {
        assert!(!spawns.is_empty(), "original map spawn nodes are required");
        let mut world = Self {
            mask,
            units: vec![],
            tick: 0,
            scores: [0, 0],
            winner: None,
            tracers: vec![],
            ray_effects: vec![],
            events: vec![],
            score_limit: 10,
            // arm1_453 frame315..356; frame356 invokes doneReload().
            rifle_reload_ticks: 42,
            // arm1_453 pistol reload frame8..36, doneReload at frame36.
            pistol_reload_ticks: 29,
            waypoints,
            spawns,
            config: MatchConfig::default(),
            finished: false,
            winning_unit: None,
            outcome: MatchOutcome::InProgress,
            end_scoreboard: None,
            flags: vec![],
            holdpoints: vec![],
            juggernaut: None,
            beam_delay: 0,
            corpses: vec![],
            controlled_unit: 0,
            pickups: vec![],
            projectiles: vec![],
            turrets: vec![],
            objective_nodes: None,
            team_spawns: None,
            ctf_flip: false,
            spawn_waypoints: vec![],
            rng: 0x53464833,
            hit_context: None,
            impact_origin: None,
            bot_controlled_tick: false,
            post_match: false,
        };
        world.reset();
        world
    }
    pub fn reset(&mut self) {
        self.tick = 0;
        self.beam_delay = 0;
        self.scores = [0, 0];
        self.winner = None;
        self.finished = false;
        self.winning_unit = None;
        self.outcome = MatchOutcome::InProgress;
        self.end_scoreboard = None;
        self.controlled_unit = if self.config.bots_only { usize::MAX } else { 0 };
        self.juggernaut = None;
        for pickup in &mut self.pickups {
            pickup.taken_ticks = 0;
        }
        self.projectiles.clear();
        self.turrets.clear();
        self.ray_effects.clear();
        self.tracers.clear();
        self.events.clear();
        self.rng = self.config.seed.unwrap_or(0x53464833).max(1);
        self.ctf_flip = self.config.mode == GameMode::CaptureTheFlag
            && self.team_spawns.is_some()
            && self.random() < 0.5;
        let mut ordered = self.spawns.clone();
        ordered.sort_by(|a, b| a.x.total_cmp(&b.x));
        let size = self.config.team_size.clamp(1, 5);
        let enemy_size = self.config.enemy_team_size.clamp(
            1,
            if self.config.mode.is_team() {
                5
            } else {
                10 - size
            },
        );
        // Spawn nodes are marked initialSpawned per pool (CTF team pools are separate).
        let ctf = self.config.mode == GameMode::CaptureTheFlag;
        let team_key = |team: usize| if ctf { team } else { 0 };
        let mut used: [Vec<usize>; 2] = [vec![], vec![]];
        self.units = (0..size + enemy_size)
            .map(|i| {
                let team = if self.config.mode.is_team() {
                    usize::from(i >= size)
                } else {
                    i % 2
                };
                let pool = self.spawn_pool(team);
                let free: Vec<_> = (0..pool.len())
                    .filter(|i| !used[team_key(team)].contains(i))
                    .collect();
                let pick = if free.is_empty() {
                    (self.random() * pool.len() as f64) as usize % pool.len().max(1)
                } else {
                    free[(self.random() * free.len() as f64) as usize % free.len()]
                };
                used[team_key(team)].push(pick);
                let node = pool.get(pick).copied().unwrap_or(ordered[0]);
                let spawn = Vec2::new(node.x + self.random() * 10. - 5., node.y);
                let mut unit = Unit::new(spawn, team);
                unit.nav = self.spawn_waypoint(node);
                Self::equip(&mut unit, self.config.starting_weapon);
                if let Some(hero) = self.config.heroes.get(i) {
                    unit.configure_hero(hero.clone());
                    unit.kills = hero.initial_kills;
                    unit.score = hero.initial_kills as i32;
                }
                unit
            })
            .collect();
        let (homes, positions) = self.objective_nodes.clone().unwrap_or_else(|| {
            let middle = ordered[ordered.len() / 2];
            ([ordered[0], ordered[ordered.len() - 1]], vec![middle])
        });
        let mut homes = homes;
        if self.ctf_flip {
            homes.swap(0, 1);
        }
        self.flags = homes
            .into_iter()
            .enumerate()
            .map(|(team, home)| Flag {
                team,
                home,
                carrier: None,
            })
            .collect();
        self.holdpoints = positions
            .into_iter()
            .map(|pos| HoldPoint {
                pos,
                owner: None,
                flag_position: -65.,
                captured_by: None,
            })
            .collect();
        if self.config.mode == GameMode::OneManArmy {
            let selected = (self.random() * self.units.len() as f64) as usize;
            self.set_juggernaut(selected.min(self.units.len() - 1));
        }
        self.update_gun_game();
        for unit in &mut self.units {
            unit.ai_long_view = unit.gun_stats().vision > 0.5;
        }
    }
    /// Apply quick-match settings and begin a fresh match.
    pub fn configure(&mut self, mut config: MatchConfig) {
        config.score_limit = config.score_limit.max(1);
        config.team_size = config.team_size.clamp(1, 5);
        config.enemy_team_size = config.enemy_team_size.clamp(
            1,
            if config.mode.is_team() {
                5
            } else {
                10 - config.team_size
            },
        );
        config.bot_difficulty = if config.bot_difficulty.is_finite() {
            config.bot_difficulty.clamp(0.25, 3.)
        } else {
            1.
        };
        config.time_limit_ticks = config.time_limit_ticks.map(|t| t.max(1));
        self.score_limit = config.score_limit;
        self.config = config;
        self.reset();
    }
    /// Supply exact objective nodes extracted from the map; resets this match.
    pub fn set_objectives(&mut self, flags: [Vec2; 2], holdpoints: Vec<Vec2>) {
        self.objective_nodes = Some((flags, holdpoints));
        self.reset();
    }
    /// Unit.getSpawnNode: only CTF uses arena.spawnsT1/T2 (flipped with
    /// Arena.ctfFlip); every other mode draws from arena.spawns (team 0).
    fn spawn_pool(&self, team: usize) -> Vec<Vec2> {
        if self.config.mode == GameMode::CaptureTheFlag {
            if let Some(groups) = &self.team_spawns {
                let group = &groups[if self.ctf_flip {
                    1 - team.min(1)
                } else {
                    team.min(1)
                }];
                if !group.is_empty() {
                    return group.clone();
                }
            }
        }
        self.spawns.clone()
    }
    pub fn set_team_spawns(&mut self, spawns: [Vec<Vec2>; 2]) {
        self.team_spawns = Some(spawns);
        self.reset();
    }
    pub fn set_pickups(&mut self, pickups: Vec<Pickup>) {
        self.pickups = pickups;
        self.reset();
    }
    #[cfg(test)]
    fn update_pickups(&mut self) {
        for index in 0..self.units.len() {
            self.collect_pickups(index);
        }
        self.tick_pickups();
    }
    /// Unit.UnitEnterFrame's pickup loop. AI.as:294-297 skips frozen units.
    fn collect_pickups(&mut self, index: usize) {
        if self.finished && !self.post_match {
            return;
        }
        let unit = &mut self.units[index];
        if unit.dead || unit.status.frozen > 0 {
            return;
        }
        for (pickup_index, pickup) in self.pickups.iter_mut().enumerate() {
            if pickup.taken_ticks == 0
                    && !(matches!(pickup.kind, PickupKind::Ammo | PickupKind::AmmoBig)
                    && unit.hero.has("energy"))
                    // Unit.as:739: UT.inBox(x, y, px - 40, py - 80, 80, 150)
                    // excludes the rectangle edges.
                    && (unit.pos.x - pickup.pos.x).abs() < 40.
                    && unit.pos.y > pickup.pos.y - 80.
                    && unit.pos.y < pickup.pos.y + 70.
            {
                let fraction = pickup.kind.fraction()
                    * if unit.hero.has("pickup1") {
                        1.4
                    } else if unit.hero.has("pickup0") {
                        0.7
                    } else {
                        1.
                    };
                match pickup.kind {
                    PickupKind::Health | PickupKind::HealthBig => {
                        unit.hp = (unit.hp + unit.hp_max * fraction).min(unit.hp_max)
                    }
                    PickupKind::Armor | PickupKind::ArmorBig => {
                        unit.armor = (unit.armor + unit.armor_max * fraction).min(unit.armor_max)
                    }
                    PickupKind::Ammo | PickupKind::AmmoBig => {
                        unit.add_ammo(fraction);
                    }
                }
                pickup.taken_ticks = pickup.respawn_ticks;
                self.events.push(Event::Pickup {
                    unit: index,
                    pickup: pickup_index,
                    kind: pickup.kind,
                });
            }
        }
    }
    /// NodePickup.EnterFrame follows unit collection in the source.
    fn tick_pickups(&mut self) {
        if self.finished && !self.post_match {
            return;
        }
        for pickup in &mut self.pickups {
            if pickup.taken_ticks == 0 {
                pickup.y_rot = (pickup.y_rot + 5) % 360;
            }
            pickup.taken_ticks = pickup.taken_ticks.saturating_sub(1);
        }
    }
    pub fn remaining_ticks(&self) -> Option<u64> {
        self.config
            .time_limit_ticks
            .map(|t| t.saturating_sub(self.tick))
    }
    pub fn player_won(&self) -> bool {
        match self.outcome {
            MatchOutcome::Winner {
                team,
                unit: Some(unit),
            } => {
                let _ = team;
                unit == self.controlled_unit
            }
            MatchOutcome::Winner { team, unit: None } => self
                .units
                .get(self.controlled_unit)
                .is_some_and(|u| u.team == team),
            _ => false,
        }
    }
    pub(crate) fn roll_gun_upgrades(&mut self) -> u32 {
        roll_upgrades(&mut self.rng)
    }
    /// Game.gameStarted
    pub fn started(&self) -> bool {
        self.tick >= self.config.start_delay_ticks
    }
    pub fn set_controlled_unit(&mut self, index: usize) -> bool {
        if index >= self.units.len() || self.finished {
            return false;
        }
        self.controlled_unit = index;
        for unit in &mut self.units {
            unit.fire_latch = false;
            unit.jump_latch = false;
            unit.switch_latch = false;
        }
        true
    }
    fn equip(unit: &mut Unit, primary: WeaponId) {
        unit.loadout = [primary, WeaponId::P99];
        unit.inventory = [[primary.capacity(), primary.capacity() * 2], [10, 0]];
        unit.weapon_slot = 0;
        unit.dual_fire = false;
        unit.weapon_name = primary.name();
        [unit.ammo, unit.spare_ammo] = unit.inventory[0];
        unit.cooldown = 0;
        unit.reload_ticks = 0;
        // Unit.setGunGameWeapon -> setGuns(..., swapToo) -> swapGuns clears the burst.
        unit.burst_remaining = 0;
        unit.recoil = weapon(primary).recoil;
    }
    fn is_stealthed(&self, index: usize, viewer: usize) -> bool {
        let u = &self.units[index];
        let _ = viewer;
        u.status.stealth > 0 || u.status.invisibility >= 1.
    }
    fn enemies(&self, a: usize, b: usize) -> bool {
        a != b
            && if self.config.mode.is_team() || self.config.mode == GameMode::OneManArmy {
                self.units[a].team != self.units[b].team
            } else {
                true
            }
    }
    fn set_juggernaut(&mut self, index: usize) {
        // Unit.setJug: everyone returns to oscale, the new Jug grows +0.3.
        for (i, unit) in self.units.iter_mut().enumerate() {
            unit.team = usize::from(i == index);
            unit.jug_scale = if i == index { 0.3 } else { 0. };
        }
        self.units[index].hp = self.units[index].hp_max;
        self.juggernaut = Some(index);
        self.events.push(Event::Juggernaut { unit: index });
    }
    /// Signed source score; the legacy HUD totals remain clamped to zero.
    pub fn team_score(&self, team: usize) -> i32 {
        self.units
            .iter()
            .filter(|u| u.team == team)
            .map(|u| u.score)
            .sum()
    }
    fn refresh_scores(&mut self) {
        self.scores = [
            self.team_score(0).max(0) as u32,
            self.team_score(1).max(0) as u32,
        ];
    }
    fn finish(&mut self, winner: Option<(usize, Option<usize>)>) {
        if self.finished {
            return;
        }
        self.finished = true;
        self.end_scoreboard = Some(EndScoreboard {
            scores: self.scores.map(|score| score.min(self.score_limit)),
            rows: self
                .units
                .iter()
                .map(|u| (u.team, u.score, u.kills, u.deaths, u.dead))
                .collect(),
        });
        if let Some((team, unit)) = winner {
            self.winner = Some(team);
            self.winning_unit = unit;
            self.outcome = MatchOutcome::Winner { team, unit };
            self.events.push(Event::Victory { team });
        } else {
            self.outcome = MatchOutcome::Draw;
            self.events.push(Event::MatchDraw);
        }
    }
    fn check_match_end(&mut self) {
        if self.finished {
            if self.post_match {
                self.refresh_scores();
                self.scores = self.scores.map(|score| score.min(self.score_limit));
            }
            return;
        }
        self.refresh_scores();
        if self.config.mode.is_team() {
            if let Some(team) =
                (0..2).find(|&team| self.team_score(team) >= self.score_limit as i32)
            {
                self.finish(Some((team, None)));
                return;
            }
        } else if let Some((index, unit)) = self
            .units
            .iter()
            .enumerate()
            .find(|(_, u)| u.score >= self.score_limit as i32)
        {
            self.finish(Some((unit.team, Some(index))));
            return;
        }
        if self
            .config
            .time_limit_ticks
            .is_some_and(|limit| self.tick >= limit)
        {
            if self.config.mode.is_team() {
                let a = self.team_score(0);
                let b = self.team_score(1);
                self.finish(if a == b {
                    None
                } else {
                    Some((usize::from(b > a), None))
                });
            } else {
                let best = self.units.iter().map(|u| u.score).max().unwrap_or(0);
                let leaders: Vec<_> = self
                    .units
                    .iter()
                    .enumerate()
                    .filter(|(_, u)| u.score == best)
                    .map(|(i, u)| (u.team, Some(i)))
                    .collect();
                self.finish(if leaders.len() == 1 {
                    Some(leaders[0])
                } else {
                    None
                });
            }
        }
    }
    fn update_gun_game(&mut self) {
        if !self.config.mode.is_gun_game() {
            return;
        }
        let source_ladder = match self.config.gun_game_variant {
            GunGameVariant::Reverse => Some(ladders::REVERSE),
            GunGameVariant::Rocket => Some(ladders::ROCKET),
            GunGameVariant::Standard => match self.score_limit {
                10 => Some(ladders::STANDARD_10),
                15 => Some(ladders::STANDARD_15),
                25 => Some(ladders::STANDARD_25),
                50 => Some(ladders::STANDARD_50),
                75 => Some(ladders::STANDARD_75),
                _ => None,
            },
        };
        const LEGACY: [WeaponId; 6] = [
            WeaponId::Tac45,
            WeaponId::P99,
            WeaponId::HoneyBadger,
            WeaponId::Xm8a1,
            WeaponId::Ak12,
            WeaponId::FalOsw,
        ];
        let totals = [self.team_score(0), self.team_score(1)];
        for unit in &mut self.units {
            unit.gun_game = true;
            let score = if self.config.mode.is_team() {
                totals[unit.team]
            } else {
                unit.score
            };
            let (next, rarity) = if let Some(ladder) = source_ladder {
                let entry = ladder[(score.max(0) as usize).min(ladder.len() - 1)];
                let perfect = entry.starts_with('$');
                (
                    WeaponId::from_name(entry.trim_start_matches('$'))
                        .expect("source Gun Game weapon must exist"),
                    if perfect { 3 } else { 0 },
                )
            } else {
                let stage = (score.max(0) as usize * LEGACY.len()
                    / self.score_limit.max(1) as usize)
                    .min(LEGACY.len() - 1);
                (LEGACY[stage], 0)
            };
            if unit.loadout[0] != next || unit.hero.primary_rarity != rarity {
                Self::equip(unit, next);
                unit.hero.primary_rarity = rarity;
                if source_ladder.is_some() {
                    // Unit.setGuns: a new GunInfo at the unit's level.
                    unit.hero.primary_level = unit.hero.level;
                    unit.hero.primary_upgrades = roll_upgrades(&mut self.rng);
                }
                let gun = unit.gun_stats();
                unit.ammo = gun.capacity;
                unit.spare_ammo = gun.spare;
                unit.inventory[0] = [unit.ammo, unit.spare_ammo];
            }
        }
    }
    fn objective_destination(&self, index: usize) -> Option<Vec2> {
        let unit = &self.units[index];
        match self.config.mode {
            GameMode::CaptureTheFlag => {
                if self.flags.iter().any(|f| f.carrier == Some(index)) {
                    return self
                        .flags
                        .iter()
                        .find(|f| f.team == unit.team)
                        .map(|f| f.home);
                }
                // AI.shrugUppityHose: only a committed flag run paths to the
                // enemy flag node; otherwise bots wander the waypoint graph.
                let enemy_flag = self.flags.iter().find(|f| f.team != unit.team)?;
                unit.ai.flag_run.then_some(enemy_flag.home)
            }
            // Source DOM bots never path to holdpoints; they roam and stop
            // while standing in one (AI.as:347-367).
            _ => None,
        }
    }
    #[cfg(test)]
    fn update_objectives(&mut self) {
        for index in 0..self.units.len() {
            self.touch_objectives(index);
        }
        self.score_holdpoints();
    }
    /// Unit.UnitEnterFrame's holdpoint and flag loops. AI.as:294-297 skips
    /// frozen units; Unit.as:747-764 requires gameStarted, not !sSpawn.
    fn touch_objectives(&mut self, index: usize) {
        if (self.finished && !self.post_match)
            || self.units[index].dead
            || self.units[index].status.frozen > 0
            || !self.started()
        {
            return;
        }
        if self.config.mode == GameMode::CaptureTheFlag {
            let (pos, team) = (self.units[index].pos, self.units[index].team);
            let carrying = self.flags.iter().position(|f| f.carrier == Some(index));
            if let Some(flag) = carrying {
                // Unit.as:760: strict UT.inBox(x, y, fx - 40, fy - 70, 80, 95).
                if self.flags.iter().any(|f| {
                    f.team == team
                        && (pos.x - f.home.x).abs() < 40.
                        && pos.y > f.home.y - 70.
                        && pos.y < f.home.y + 25.
                }) {
                    self.flags[flag].carrier = None;
                    // NodeCtfFlag.reset -> Guns.swapGuns.
                    self.units[index].flag_swap(0);
                    self.units[index].score += 1;
                    self.units[index].captures += 1;
                    self.events.push(Event::FlagCaptured { unit: index, team });
                    self.check_match_end();
                }
            } else if let Some(flag) = self.flags.iter().position(|f| {
                f.team != team
                    && f.carrier.is_none()
                    && (pos.x - f.home.x).abs() < 40.
                    && pos.y > f.home.y - 70.
                    && pos.y < f.home.y + 25.
            }) {
                self.flags[flag].carrier = Some(index);
                let unit = &mut self.units[index];
                // NodeCtfFlag.as:49: taking the flag ends invisibility.
                unit.status.invisibility = 0.;
                // NodeCtfFlag.capture -> Guns.swapGuns.
                unit.flag_swap(1);
                self.events.push(Event::FlagTaken {
                    unit: index,
                    team: self.flags[flag].team,
                });
            }
        } else if self.config.mode == GameMode::Domination {
            // Match the source's ordered per-unit capture calls, including contested zones.
            let unit = &mut self.units[index];
            for (point_index, point) in self.holdpoints.iter_mut().enumerate() {
                // Unit.as:750: strict UT.inBox(x, y, hx - 120, hy - 100, 240, 200).
                if (unit.pos.x - point.pos.x).abs() >= 120.
                    || (unit.pos.y - point.pos.y).abs() >= 100.
                {
                    continue;
                }
                if point.owner == Some(unit.team) {
                    point.flag_position = (point.flag_position - 1.).max(-65.);
                } else {
                    point.flag_position += 1.;
                    if point.flag_position >= -10. {
                        point.owner = Some(unit.team);
                        point.captured_by = Some(index);
                        point.flag_position = -15.;
                        unit.captures += 1;
                        self.events.push(Event::PointCaptured {
                            point: point_index,
                            team: unit.team,
                        });
                    }
                }
            }
        }
    }
    /// Game.EnterFrame scores the holdpoints after every unit has moved.
    fn score_holdpoints(&mut self) {
        if self.finished && !self.post_match {
            return;
        }
        if self.config.mode == GameMode::Domination {
            for point in &self.holdpoints {
                if self.tick.is_multiple_of(90) {
                    if let Some(capturer) = point.captured_by {
                        self.units[capturer].score += 1;
                    }
                }
            }
        }
        self.check_match_end();
    }
    pub fn set_seed(&mut self, seed: u64) {
        self.rng = seed.max(1);
    }
    fn random(&mut self) -> f64 {
        next_random(&mut self.rng)
    }
    pub fn line_clear(&self, from: Vec2, to: Vec2) -> bool {
        self.wall_endpoint(from, to).distance(to) < 0.01
    }
    fn wall_endpoint(&self, from: Vec2, to: Vec2) -> Vec2 {
        let distance = from.distance(to);
        let steps = distance.ceil().max(1.) as usize;
        for s in 0..=steps {
            let t = s as f64 / steps as f64;
            let p = Vec2::new(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
            if self.mask.solid(p.x, p.y) {
                return p;
            }
        }
        to
    }
    fn nearest_waypoint(&self, pos: Vec2) -> Option<usize> {
        // The native controller does not reproduce Flash's exact waypoint
        // arrival/collision ordering. Keep a distance-weighted graph entry so
        // crossing a ledge can rejoin a nearby transition instead of choosing
        // a far-away same-height node and circling with a captured flag.
        // Source action boxes and graph connections still govern each route.
        self.waypoints
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let cost = |p: Vec2| (p.x - pos.x).abs() + (p.y - pos.y).abs() * 2.;
                cost(a.pos).total_cmp(&cost(b.pos))
            })
            .map(|(i, _)| i)
    }
    fn approach_waypoint(&self, pos: Vec2) -> Option<usize> {
        self.waypoints
            .iter()
            .enumerate()
            .filter(|(_, node)| {
                self.line_clear(
                    Vec2::new(node.pos.x, node.pos.y - 40.),
                    Vec2::new(pos.x, pos.y - 40.),
                )
            })
            .min_by(|(_, a), (_, b)| {
                let cost = |p: Vec2| (p.x - pos.x).abs() + (p.y - pos.y).abs() * 2.;
                cost(a.pos).total_cmp(&cost(b.pos))
            })
            .map(|(index, _)| index)
            .or_else(|| self.nearest_waypoint(pos))
    }
    fn route_step(&self, start: usize, end: usize) -> usize {
        use std::collections::VecDeque;
        if start == end {
            return end;
        }
        let mut previous = vec![usize::MAX; self.waypoints.len()];
        let mut queue = VecDeque::new();
        previous[start] = start;
        queue.push_back(start);
        while let Some(current) = queue.pop_front() {
            for connection in &self.waypoints[current].connections {
                if let Some(next) = self.waypoints.iter().position(|w| &w.id == connection) {
                    if previous[next] != usize::MAX {
                        continue;
                    }
                    previous[next] = current;
                    if next == end {
                        let mut step = end;
                        while previous[step] != start {
                            step = previous[step]
                        }
                        return step;
                    }
                    queue.push_back(next);
                }
            }
        }
        start
    }
    /// Advances exactly one gameplay tick. Events are replaced each tick.
    /// Run all roster members through the same objective-aware AI for attract
    /// mode or deterministic headless map audits.
    pub fn step_bots(&mut self) {
        if self.finished {
            return;
        }
        let input = if self.controlled_unit < self.units.len() {
            self.bot_input(self.controlled_unit)
        } else {
            Input::default()
        };
        self.step_internal(input, true);
    }
    /// Advances exactly one gameplay tick. Events are replaced each tick.
    pub fn step(&mut self, input: Input) {
        self.step_internal(input, false);
    }
    /// Hud "end" frames 101-251: Game.EnterFrame keeps running after
    /// gameEnded. Combat and corpses continue; Unit.die freezes score/XP.
    pub fn step_after_end(&mut self, input: Input) {
        if !self.finished {
            return self.step(input);
        }
        self.post_match = true;
        self.step_internal(input, false);
        self.post_match = false;
    }
    fn is_human(&self, index: usize) -> bool {
        index == self.controlled_unit && !self.bot_controlled_tick
    }
    fn step_internal(&mut self, input: Input, all_bots: bool) {
        self.bot_controlled_tick = all_bots;
        self.events.clear();
        if (self.finished || self.winner.is_some()) && !self.post_match {
            return;
        }
        self.tick += 1;
        if self.beam_delay > 0 {
            self.beam_delay -= 1;
            if self.beam_delay == 45 {
                self.events.push(Event::Sound {
                    id: "S_Karthus",
                    pos: None,
                });
            }
        }
        for tracer in &mut self.tracers {
            tracer.life = tracer.life.saturating_sub(1)
        }
        self.tracers.retain(|t| t.life > 0);
        self.update_turrets();
        for index in 0..self.units.len() {
            if self.units[index].dead {
                // AI.as:242-276: the frame after the timer reached 0 spawns.
                if self.units[index].respawn_ticks > 0 {
                    self.units[index].respawn_ticks -= 1;
                } else {
                    self.respawn(index)
                }
                continue;
            }
            // Environmental water updates are independent of AI.EnterFrame.
            let unit = &mut self.units[index];
            unit.in_water = self
                .config
                .map_rules
                .water
                .iter()
                .any(|r| r.contains(unit.pos));
            if unit.in_water || unit.surface(&self.mask) == 0x6699ff {
                unit.status.fire = 0;
                unit.status.acid = 0;
                unit.fall_ticks = 0;
            }
            // AI.as:294-297 returns before aim, movement, gun/animation and
            // player actions. Status.EnterFrame still runs below for every
            // living unit, including thawing, damage over time and healing.
            if self.units[index].status.frozen > 0 {
                // Explicit synthetic map regions remain world hazards; the
                // supplied source maps have no active named killbox regions.
                if self
                    .config
                    .map_rules
                    .killboxes
                    .iter()
                    .any(|r| r.contains(self.units[index].pos))
                {
                    self.kill(index, index);
                }
                self.update_status(index);
                continue;
            }
            let is_human = self.is_human(index);
            let mut controls =
                if !self.started() || (!is_human && self.units[index].spawn_ticks > 0) {
                    // AI.EnterFrame keeps aiming through the intro. Only the
                    // action inputs are suppressed until the countdown ends.
                    Input {
                        aim: if is_human {
                            input.aim
                        } else {
                            self.bot_intro_aim(index)
                        },
                        ..Input::default()
                    }
                } else if index == self.controlled_unit {
                    input
                } else {
                    self.bot_input(index)
                };
            if controls.skill
                && !self.units[index].skill_latch
                && self.units[index].spawn_ticks == 0
            {
                self.activate_skill(index);
            }
            self.units[index].skill_latch = controls.skill;
            let jam_reload = self.units[index].status.frozen == 0
                && self.units[index].reload_ticks == 1
                && self.units[index].hero.has("butter")
                && self.random() < 0.07;
            let timing_id = self.units[index].loadout[self.units[index].weapon_slot];
            let reload_duration = self.reload_duration(timing_id);
            let unit = &mut self.units[index];
            // AI.as:294-297: frozen units skip UnitEnterFrame (gun timers,
            // animation), only Status.EnterFrame keeps running.
            if unit.status.frozen == 0 {
                unit.anim_tick += 1;
                unit.fire_ticks = unit.fire_ticks.saturating_sub(1);
                unit.cooldown = unit.cooldown.saturating_sub(1);
                unit.sound_frames = unit.sound_frames.saturating_sub(1);
            }
            unit.climb_ticks = unit.climb_ticks.saturating_sub(1);
            if unit.climb_ticks == 0 {
                unit.climb = 0
            }
            unit.hard_land_ticks = unit.hard_land_ticks.saturating_sub(1);
            unit.spawn_ticks = unit.spawn_ticks.saturating_sub(1);
            if unit.spawn_ticks > 0 {
                controls = Input {
                    aim: controls.aim,
                    ..Input::default()
                }
            }
            if unit.status.frozen > 0 {
                controls.left = false;
                controls.right = false;
                controls.jump = false;
                controls.fire = false;
                controls.reload = false;
                controls.switch_weapon = false;
            }
            if unit.hero.no_shoot {
                controls.fire = false;
            }
            if unit.hero.no_aim && is_human {
                controls.aim = if controls.left || controls.right {
                    Vec2::new(
                        unit.pos.x + if controls.left { -200. } else { 200. },
                        unit.pos.y,
                    )
                } else {
                    unit.aim
                };
            }
            if !controls.aim.x.is_finite() || !controls.aim.y.is_finite() {
                controls.aim = unit.aim
            }
            let aim_speed = if is_human {
                if unit.hero.no_aim {
                    1.
                } else {
                    0.5
                }
            } else {
                if unit.target.is_some() || unit.ai.turret_target.is_some() {
                    0.09 + (unit.hero.stats().aim - 1.) / 8. * 0.81
                } else {
                    0.4
                }
            };
            let aim_speed_y =
                if !is_human && unit.target.is_none() && unit.ai.turret_target.is_none() {
                    0.3
                } else {
                    aim_speed
                };
            unit.aim.x += (controls.aim.x - unit.aim.x) * aim_speed;
            unit.aim.y += (controls.aim.y - unit.aim.y) * aim_speed_y;
            unit.facing_left = unit.aim.x < unit.pos.x;
            // Guns.EnterFrame: Foregrip (acc1) and Aim Assist only change the
            // floor dynRecoil decays to; shots use dynRecoil unscaled.
            let base_recoil = unit.gun_stats().recoil
                * if unit.hero.has("acc1") { 1.5 } else { 1. }
                * if unit.hero.has("assist") { 0.5 } else { 1. };
            if unit.recoil > base_recoil {
                unit.recoil -= 0.05;
            }
            if unit.reload_ticks > 0 && unit.status.frozen == 0 {
                unit.reload_ticks -= 1;
                if unit.reload_ticks == 0 && jam_reload {
                    unit.reload_ticks = reload_duration;
                    self.events.push(Event::Reload { unit: index });
                } else if unit.reload_ticks == 0 {
                    let gun = unit.gun_stats();
                    let fill = (gun.capacity - unit.ammo).min(if gun.infinite_spare {
                        gun.capacity
                    } else {
                        unit.spare_ammo
                    });
                    unit.ammo += fill;
                    if !gun.infinite_spare && self.config.custom_modifier != "clips" {
                        unit.spare_ammo -= fill
                    }
                    if unit.hero.has("reload") {
                        unit.status.rage_ticks = 60;
                    }
                    self.events.push(Event::Reloaded { unit: index });
                }
            }
            if controls.switch_weapon
                && !unit.switch_latch
                && unit.spawn_ticks == 0
                && !self.config.mode.is_gun_game()
                && !self.flags.iter().any(|f| f.carrier == Some(index))
            {
                unit.inventory[unit.weapon_slot] = [unit.ammo, unit.spare_ammo];
                unit.weapon_slot = 1 - unit.weapon_slot;
                unit.dual_fire = false;
                [unit.ammo, unit.spare_ammo] = unit.inventory[unit.weapon_slot];
                unit.weapon_name = weapon(unit.loadout[unit.weapon_slot]).name;
                unit.reload_ticks = 0;
                // Guns.as:266-267: swapGuns also clears burstCount/burstTimer,
                // so a pending burst never continues with the other weapon.
                unit.burst_remaining = 0;
                // Guns.swapGuns cancels reload without introducing a new delay.
                // It latches a held mouse until release, even for automatic guns.
                unit.fire_latch = controls.fire;
                unit.recoil = weapon(unit.loadout[unit.weapon_slot]).recoil;
            }
            unit.switch_latch = controls.switch_weapon;
            // Guns.shoot applies the semiautomatic shotPressed latch only to
            // human input; bots call shoot() for every AI firing opportunity.
            if !is_human {
                unit.fire_latch = false;
                // AI calls Movement.doJump directly and retries blocked jumps.
                unit.jump_latch = false;
            }
            if !controls.fire {
                unit.fire_latch = false;
            }
            let gun = unit.gun_stats();
            // Guns.manualReload waits for shootDelay, but checkReload (called
            // by shoot/swapGuns/addAmmo on an empty clip) does not.
            if ((controls.reload && unit.cooldown == 0) || unit.ammo == 0)
                && unit.reload_ticks == 0
                && unit.ammo < gun.capacity
                && (unit.spare_ammo > 0 || gun.infinite_spare)
                && !gun.no_ammo
                && unit.status.frozen == 0
                && unit.spawn_ticks == 0
            {
                unit.reload_ticks = self
                    .config
                    .weapon_timings
                    .iter()
                    .find(|t| t.weapon == unit.loadout[unit.weapon_slot])
                    .map(|t| t.reload_ticks.max(1))
                    .unwrap_or(if unit.loadout[unit.weapon_slot].is_pistol() {
                        self.pistol_reload_ticks
                    } else {
                        self.rifle_reload_ticks
                    });
                self.events.push(Event::Reload { unit: index });
            }
            let shot_position = unit.pos;
            let shot_rotation = unit.rotation;
            if unit.status.frozen == 0 {
                unit.move_tick(controls, &self.mask);
            }
            if matches!(unit.surface(&self.mask), 0xff9900 | 0xff9800 | 0xff9700) {
                self.events.push(Event::Achievement {
                    id: "secret2",
                    amount: 1,
                });
            }
            let out = unit.pos.x < 0.
                || unit.pos.x > self.mask.width as f64
                || unit.pos.y < 0.
                || unit.pos.y > self.mask.height as f64;
            let hazard = matches!(
                unit.surface(&self.mask),
                0x330000
                    | 0x320000
                    | 0x2c0000
                    | 0x2a0000
                    | 0x2e0000
                    | 0x2b0000
                    | 0x2f0000
                    | 0x2d0000
            );
            let fire = (controls.fire || unit.burst_remaining > 0)
                && unit.spawn_ticks == 0
                && !unit.hero.no_shoot
                && unit.status.frozen == 0
                && unit.cooldown == 0
                && unit.reload_ticks == 0
                && (!unit.fire_latch || unit.burst_remaining > 0)
                && (unit.ammo > 0 || unit.loadout[unit.weapon_slot].is_melee());
            let killbox = self
                .config
                .map_rules
                .killboxes
                .iter()
                .any(|r| r.contains(unit.pos));
            // Guns.shoot: an empty clip only plays S_GunClick on screen.
            let dry = controls.fire
                && !unit.fire_latch
                && unit.ammo == 0
                && unit.cooldown == 0
                && unit.reload_ticks == 0
                && unit.spawn_ticks == 0
                && !unit.loadout[unit.weapon_slot].is_melee();
            let unit_pos = unit.pos;
            if dry {
                self.events.push(Event::Sound {
                    id: "S_GunClick",
                    pos: Some(unit_pos),
                });
            }
            if out || hazard || killbox {
                self.kill(index, index)
            } else if fire {
                self.fire_from(index, shot_position, shot_rotation)
            }
            // Unit.UnitEnterFrame: status, then pickups, points and flags.
            // A unit frozen by this very status tick still finishes its frame.
            self.update_status(index);
            let frozen = std::mem::take(&mut self.units[index].status.frozen);
            self.collect_pickups(index);
            self.touch_objectives(index);
            self.units[index].status.frozen = frozen;
            // Status.as:845-850: S_Ice when a unit becomes frozen.
            if frozen > 0 && !self.units[index].dead {
                let pos = self.units[index].pos;
                self.events.push(Event::Sound {
                    id: "S_Ice",
                    pos: Some(pos),
                });
            }
            if self.finished && !self.post_match {
                break;
            }
        }
        self.tick_pickups();
        self.update_ray_effects();
        self.update_projectiles();
        self.score_holdpoints();
        self.bot_controlled_tick = false;
    }
    pub fn weapon_timing(&self, id: WeaponId) -> WeaponTiming {
        self.config
            .weapon_timings
            .iter()
            .find(|timing| timing.weapon == id)
            .copied()
            .map(|mut t| {
                t.fire_ticks = t.fire_ticks.max(1);
                t.reload_ticks = t.reload_ticks.max(1);
                t
            })
            .unwrap_or(WeaponTiming {
                weapon: id,
                fire_ticks: if id.is_pistol() { 6 } else { 3 },
                reload_ticks: if id.is_pistol() {
                    self.pistol_reload_ticks
                } else {
                    self.rifle_reload_ticks
                },
            })
    }
    fn reload_duration(&self, id: WeaponId) -> u32 {
        self.weapon_timing(id).reload_ticks
    }
    #[cfg(test)]
    fn fire(&mut self, index: usize) {
        self.fire_from(index, self.units[index].pos, self.units[index].rotation)
    }
    fn fire_from(&mut self, index: usize, shot_position: Vec2, shot_rotation: f64) {
        let id = self.units[index].loadout[self.units[index].weapon_slot];
        let gun = self.units[index].gun_stats();
        if gun.reflect_frames > 0 {
            self.units[index].status.reflect = gun.reflect_frames;
        }
        if self.config.custom_modifier != "ammo" && gun.jam > 0. && self.random() < gun.jam {
            let pos = Vec2::new(self.units[index].pos.x, self.units[index].pos.y - 52.);
            self.events.push(Event::BigText { pos, id: "jam" });
            let duration = self.reload_duration(id);
            let u = &mut self.units[index];
            u.ammo_fraction += gun.consume;
            let used = u.ammo_fraction.floor() as u32;
            u.ammo_fraction -= used as f64;
            u.ammo = u.ammo.saturating_sub(used);
            u.cooldown = gun.cooldown;
            // Guns.as:552-566 reveal the shooter and arm the burst before the
            // jam roll; manualReload(true) then makes the forced shots fail.
            u.status.stealth_delay = 10;
            u.status.stealth = 0;
            u.burst_remaining = 0;
            if !gun.automatic {
                u.fire_latch = true;
            }
            if u.spare_ammo > 0 || gun.infinite_spare {
                u.reload_ticks = duration;
                self.events.push(Event::Reload { unit: index });
            }
            return;
        }
        let (origin, aim_pivot) =
            if let Some(registration) = self.units[index].source_weapon_registration {
                // Guns.makeBullet omits arm1.x from the bullet origin, while
                // UnitEnterFrame uses it for the aim pivot. Neither scales y.
                let origin = Vec2::new(
                    shot_position.x + shot_rotation * 1.2,
                    shot_position.y + registration.y,
                );
                (origin, Vec2::new(origin.x + registration.x, origin.y))
            } else {
                let offset = self.units[index].shoulder();
                let origin = Vec2::new(
                    offset.x - self.units[index].pos.x + shot_position.x,
                    offset.y - self.units[index].pos.y + shot_position.y,
                );
                (origin, origin)
            };
        let aim = self.units[index].aim;
        let recoil = self.units[index].recoil;
        let recoil_upper = self.units[index].recoil_upper();
        let angle = (aim.y - aim_pivot.y).atan2(aim.x - aim_pivot.x);
        let shots = gun.pellets.max(1);
        let damage = gun.damage / shots as f64;
        // Guns.as:575-581: one casing per shoot call, 28px along the aim.
        self.events.push(Event::Shell {
            pos: Vec2::new(
                aim_pivot.x + angle.cos() * 28.,
                aim_pivot.y + angle.sin() * 28.,
            ),
            rot: angle.to_degrees(),
            flip: if self.units[index].facing_left {
                -1.
            } else {
                1.
            },
            weapon: gun.name,
        });
        // Guns.shoot: Ghost Weapon adds one extra makeBullet (even for
        // shotguns) when the clip still holds 2x consume after the first use.
        let unlimited = self.config.custom_modifier == "ammo";
        let after_first = self.units[index].ammo as f64 - if unlimited { 0. } else { gun.consume };
        let akimbo = self.units[index].status.akimbo > 0
            && !id.is_melee()
            && after_first >= gun.consume * 2.;
        for volley in 0..if akimbo { 2 } else { 1 } {
            for _ in 0..if volley == 0 { shots } else { 1 } {
                // Guns.makeBullet deliberately uses asymmetric bounds:
                // UT.rand(-dynRecoil, dynRecoilMod), even when crouched.
                let spread = -recoil + self.random() * (recoil + recoil_upper);
                let angle = angle + spread.to_radians();
                let origin = self.bullet_origin(index, gun, origin, angle);
                self.events.push(Event::Muzzle {
                    pos: origin,
                    weapon: gun.name,
                });
                let range = (gun.range + ((self.random() * 7.).floor() - 3.) * 10.).max(0.);
                if gun.is_projectile() {
                    let muzzle_distance =
                        (gun.muzzle_x * self.units[index].size_scale()).floor() * 5.;
                    let speed = if gun.projectile == "Proj_Frames" {
                        10.
                    } else {
                        5.
                    };
                    self.projectiles.push(Projectile {
                        pos: origin,
                        velocity: Vec2::new(angle.cos() * speed, angle.sin() * speed),
                        owner: index,
                        weapon: id,
                        distance: muzzle_distance,
                        travel: Vec2::new(
                            angle.cos().abs() * muzzle_distance,
                            angle.sin().abs() * muzzle_distance,
                        ),
                        remaining: range - muzzle_distance,
                        damage,
                        stats: gun,
                        visual_id: gun.projectile_visual(),
                        age_ticks: 0,
                        frame: 1,
                        stuck: false,
                        stuck_to: None,
                        stuck_offset: Vec2::default(),
                        fuse_ticks: 0,
                        reflected: false,
                    });
                } else {
                    self.fire_ray(index, id, origin, angle, range, damage);
                }
            }
        }
        let fire_duration = self.weapon_timing(id).fire_ticks;
        let reload_duration = self.reload_duration(id);
        let is_human = self.is_human(index);
        let u = &mut self.units[index];
        if !id.is_melee() && self.config.custom_modifier != "ammo" && !gun.no_ammo {
            u.ammo_fraction += gun.consume * if akimbo { 2. } else { 1. };
            let used = u.ammo_fraction.floor() as u32;
            u.ammo_fraction -= used as f64;
            u.ammo = u.ammo.saturating_sub(used);
        }
        if gun.burst > 0 && u.burst_remaining == 0 {
            u.burst_remaining = gun.burst;
        }
        u.burst_remaining = u.burst_remaining.saturating_sub(1);
        // Guns.as:657: shoot() ends with checkReload(), so the shot that empties
        // the clip starts the reload at once instead of after shootDelay.
        let reload_now = u.ammo == 0
            && !id.is_melee()
            && !gun.no_ammo
            && u.reload_ticks == 0
            && u.saved_loadout.is_none()
            && (u.spare_ammo > 0 || gun.infinite_spare);
        if reload_now {
            u.reload_ticks = reload_duration;
            // Reloading blocks the forced burst shots (Guns.as:539), so the rest
            // of the burst is lost rather than resumed after the reload.
            u.burst_remaining = 0;
        }
        if !gun.automatic && u.burst_remaining == 0 {
            u.fire_latch = true;
        }
        // Guns.shootDelay is a uint: each multiplier truncates in source order.
        let mut delay = gun.cooldown;
        if u.status.rage_ticks > 0 || u.hero.has("boots") && u.hp / u.hp_max < 0.4 {
            delay = (delay as f64 * 0.75) as u32;
        }
        if u.status.aim_boost > 0 {
            delay = (delay as f64 * 0.6) as u32;
        }
        if u.hero.has("rof1") {
            delay = (delay as f64 * 0.85) as u32;
        }
        u.cooldown = if u.burst_remaining > 0 { 3 } else { delay };
        u.status.focus_ticks = 0;
        u.status.stealth_delay = 10;
        u.status.stealth = 0;
        u.fire_ticks = fire_duration;
        // Guns.as:627-642: elemental shots continue every tick, but their
        // soundFrames timer suppresses repeated playback for nine frames.
        let sound_interval = id.source().extra("soundFrames", 0.) as u32;
        let play_sound = sound_interval == 0 || u.sound_frames == 0;
        if play_sound && sound_interval > 0 {
            u.sound_frames = sound_interval;
        }
        // Guns.shoot: setFrame("fire") appends "2" while dualFire is set, then
        // isDual weapons flip dualFire, so melee stabs/slashes alternate.
        u.fire_alt = u.dual_fire;
        if id.source().extra("isDual", 0.) > 0. {
            u.dual_fire = !u.dual_fire;
        }
        if is_human && !u.hero.has("aim1") && u.recoil < gun.recoil * 1.7 {
            u.recoil += 0.3;
        }
        self.events.push(Event::Shot {
            unit: index,
            weapon: gun.name,
            play_sound,
        });
        if reload_now {
            self.events.push(Event::Reload { unit: index });
        }
    }
    fn fire_ray(
        &mut self,
        index: usize,
        id: WeaponId,
        origin: Vec2,
        angle: f64,
        range: f64,
        damage: f64,
    ) {
        let gun = if self.units[index].loadout[self.units[index].weapon_slot] == id {
            self.units[index].gun_stats()
        } else {
            id.stats(self.units[index].hero.level, 0, 0)
        };
        self.trace_ray(index, id, gun, origin, angle, range, damage, false);
    }
    // `id` names the weapon at every call site.
    #[expect(clippy::only_used_in_recursion)]
    fn trace_ray(
        &mut self,
        index: usize,
        id: WeaponId,
        gun: WeaponStats,
        origin: Vec2,
        angle: f64,
        range: f64,
        damage: f64,
        reflected: bool,
    ) {
        // Bullet_Line_* advances in 10px source samples (wall first,
        // then actors in unit order, then shootable killstreaks).
        let dir = Vec2::new(angle.cos(), angle.sin());
        let mut endpoint = origin;
        let mut hit = None;
        let mut turret_hit = None;
        let mut wall_hit = false;
        let mut corpse_hit = None;
        for _ in 0..(range / 10.).floor() as u32 {
            endpoint.x += dir.x * 10.;
            endpoint.y += dir.y * 10.;
            let collision = self.bullet_collision(index, endpoint);
            hit = collision.0;
            turret_hit = collision.1;
            wall_hit = collision.2;
            if hit.is_some() || turret_hit.is_some() || wall_hit {
                break;
            }
            if let Some(corpse) = self.corpse_at(endpoint) {
                corpse_hit = Some(corpse);
                break;
            }
        }
        if let Some(corpse) = corpse_hit {
            let shooter = self.units[index].pos;
            self.corpse_impact(corpse, endpoint, shooter, gun);
        }
        // Bullet.doHitEffect backs basic/melee up one 10px step, other
        // line classes half a step on actor hits and none on wall hits.
        let retreat = if hit.is_some() || turret_hit.is_some() || wall_hit {
            if matches!(gun.projectile, "Line_Basic" | "Melee_Basic") {
                10.
            } else if hit.is_some() || turret_hit.is_some() {
                5.
            } else {
                0.
            }
        } else {
            0.
        };
        let visual_endpoint = Vec2::new(endpoint.x - dir.x * retreat, endpoint.y - dir.y * retreat);
        self.record_bullet_impact(
            endpoint,
            visual_endpoint,
            gun,
            hit.map(|h| h.0),
            turret_hit,
            wall_hit,
        );
        self.add_basic_tracer(index, gun, origin, visual_endpoint);
        if let Some(i) = turret_hit {
            self.turrets[i].health -= damage;
        }
        if wall_hit {
            self.record_wall_hit(index, endpoint, gun);
        }
        self.add_ray_effect(
            index,
            gun,
            origin,
            if matches!(gun.projectile, "Line_Laser" | "Line_Zapper") {
                endpoint
            } else {
                visual_endpoint
            },
            hit.is_some() || turret_hit.is_some() || wall_hit,
            range,
        );
        if let Some((victim, headshot)) = hit {
            if let Some(bounce) = self.reflection_angle(
                victim,
                endpoint,
                Vec2::new(angle.cos() * 10., angle.sin() * 10.),
                gun,
            ) {
                if reflected {
                    return;
                }
                self.events.push(Event::Muzzle {
                    pos: endpoint,
                    weapon: gun.name,
                });
                self.trace_ray(victim, id, gun, endpoint, bounce, range, damage, true);
            }
            self.weapon_hit_at(victim, index, gun, damage, headshot, endpoint);
            if gun.splash > 0. {
                self.explode(endpoint, index, damage, gun, Some(victim));
            }
        } else if gun.splash > 0. && (turret_hit.is_some() || wall_hit) {
            // Bullet.doHitEffect also calls checkSplash for wall/turret hits.
            self.explode(endpoint, index, damage, gun, None);
        }
    }
    fn weapon_hit_at(
        &mut self,
        victim: usize,
        attacker: usize,
        gun: WeaponStats,
        damage: f64,
        headshot: bool,
        origin: Vec2,
    ) {
        let previous =
            std::mem::replace(&mut self.impact_origin, (gun.splash > 0.).then_some(origin));
        self.weapon_hit(victim, attacker, gun, damage, headshot);
        self.impact_origin = previous;
    }
    fn weapon_hit(
        &mut self,
        victim: usize,
        index: usize,
        gun: WeaponStats,
        mut damage: f64,
        mut headshot: bool,
    ) {
        // Status.damage rejects spawn protection before traits, RNG and statuses.
        // The projectile still collides with this enemy in Bullet.hitTestAll.
        if self.units[victim].dead || self.units[victim].spawn_ticks > 0 {
            return;
        }
        if self.units[index].hero.level == 0 {
            damage *= 0.5;
        }
        let no_head = gun.no_head;
        if self.units[index].status.aimbot > 0 && self.random() < 0.7 {
            headshot = true;
        }
        // The original magnet check is on the victim's trait.
        if self.units[victim].hero.has("magnet") && self.random() < 0.1 {
            headshot = true;
        }
        // _extra.headMult: the head perks and the headshot count read this flag
        // even when noHead or a self hit denies the headshot multiplier.
        let head_mult = headshot;
        headshot &= !no_head && victim != index;
        // Unit.diff is a uint: level / 30 truncates to 0 below level 30.
        let difficulty = (self.units[index].hero.level / 30) as f64;
        if victim == index {
            damage *= gun.self_damage;
            if index != self.controlled_unit {
                damage *= if gun.family == 9 { 0. } else { 0.3 };
            }
            if self.units[victim].hero.has("self0") {
                damage *= 1.25;
            }
            if self.units[victim].hero.has("self1") {
                damage *= 0.6;
            }
            // Status.as:311-314: a bot hurting its own team (team > 0). Unit.setJug
            // puts every One Man Army unit on team 1 or 2, so it applies there too.
            if index != self.controlled_unit
                && (self.config.mode.is_team() || self.config.mode == GameMode::OneManArmy)
            {
                damage *= 0.3;
            }
        } else if victim == self.controlled_unit {
            damage *= 0.6 + difficulty * 0.4;
        } else if index != self.controlled_unit {
            // Status.as:296-305 tests source team 1, which is team 0 here.
            let team_one = (self.config.mode.is_team() || self.config.mode == GameMode::OneManArmy)
                && self.units[victim].team == 0;
            damage *= if self.config.campaign && team_one {
                0.6 + difficulty * 0.4
            } else {
                0.7 + difficulty * 0.3
            };
        }
        if self.juggernaut == Some(victim) {
            damage *= 0.7;
        }
        if victim != index && !self.enemies(index, victim) {
            damage *= 0.3;
            if index != self.controlled_unit {
                damage *= 0.3;
            }
        }
        let hero = &self.units[index].hero;
        if hero.has("sacrifice") {
            damage *= 1.1;
        }
        if hero.has("focus") && self.units[index].status.focus_ticks > 30 {
            damage *= 1.3;
        }
        if hero.has("rage") {
            damage *= 1. + (1. - self.units[index].hp / self.units[index].hp_max);
        }
        if hero.has("killsteal")
            && victim != self.controlled_unit
            && self.units[victim].target != Some(index)
        {
            damage *= 1.1;
        }
        let hero = &self.units[index].hero;
        let extra_head = if hero.has("headdmg") { 0.1 } else { 0. };
        let extra_crit = if hero.has("critdmg") { 0.15 } else { 0. };
        let mut crit = gun.crit
            + self.units[index].critical_chance
            + if self.units[index].status.crit_boost > 0 {
                0.5
            } else {
                0.
            };
        if self.units[index].status.inspire_boost > 0 {
            crit += 0.1;
        }
        if self.units[victim].hero.has("luck0") && self.random() < 0.05 {
            crit = 999.;
        }
        if headshot {
            damage *= 1.4 + gun.head_damage + extra_head;
        } else if victim != index && !gun.no_crit && self.random() < crit {
            damage *= 1.3 + gun.crit_damage + extra_crit;
            let pos = Vec2::new(self.units[victim].pos.x, self.units[victim].pos.y - 37.);
            self.events.push(Event::BigText {
                pos,
                id: "critical",
            });
        }
        // Original head resistance checks the shooter skills in Status.damage.
        if head_mult {
            if self.units[index].hero.has("head0") {
                damage *= 1.15;
            }
            if self.units[index].hero.has("head1") {
                damage *= 0.85;
            }
        }
        if gun.family == 8 {
            if self.units[victim].hero.has("explo0") {
                damage *= 1.15;
            }
            if self.units[victim].hero.has("explo1") {
                damage *= 0.85;
            }
        }
        let previous = self.hit_context.replace(gun);
        // Unit.as:411 counts _extra.headMult kills, also with noHead weapons.
        let counts = head_mult && !headshot && !self.finished && self.enemies(index, victim);
        let accepted = self.damage_result(victim, index, damage, headshot);
        if counts && accepted && self.units[victim].dead {
            self.units[index].headshots += 1;
        }
        self.hit_context = previous;
        if accepted && victim != index {
            self.apply_weapon_status(victim, index, gun);
        }
    }
    /// Status.EnterFrame burn/acid ticks and beams call Status.damage with
    /// Stats_Guns items "fire", "acid", "firebeam" and "icebeam".
    pub(crate) fn status_hit(
        &mut self,
        victim: usize,
        attacker: usize,
        damage: f64,
        kind: &'static str,
    ) {
        let mut gun = weapon(WeaponId::FlameThrower);
        gun.name = kind;
        gun.family = 9;
        gun.fire = 0.;
        gun.acid = 0.;
        gun.ice = 0.;
        gun.zap = 0.;
        gun.crit = 0.;
        gun.self_damage = 1.;
        gun.is_turret = false;
        gun.no_head = true;
        gun.no_crit = matches!(kind, "firebeam" | "icebeam");
        self.weapon_hit(victim, attacker, gun, damage, false);
    }
    #[cfg(test)]
    fn damage(&mut self, victim: usize, attacker: usize, damage: f64, headshot: bool) {
        self.damage_result(victim, attacker, damage, headshot);
    }
    fn damage_result(
        &mut self,
        victim: usize,
        attacker: usize,
        mut damage: f64,
        headshot: bool,
    ) -> bool {
        if (self.finished && !self.post_match)
            || victim >= self.units.len()
            || attacker >= self.units.len()
            || !damage.is_finite()
            || damage <= 0.
        {
            return false;
        }
        let at = |u: &Unit, rise: f64| Vec2::new(u.pos.x, u.pos.y - rise);
        if self.units[victim].hero.has("luck1") && self.random() < 0.05 {
            let pos = at(&self.units[victim], 37.);
            self.events.push(Event::BigText { pos, id: "lucky" });
            return false;
        }
        if self.units[victim].hero.has("dodge") && self.random() < 0.07 {
            self.units[victim].status.dodge = 20;
            let pos = at(&self.units[victim], 37.);
            self.events.push(Event::BigText { pos, id: "dodge" });
            return false;
        }
        // Status.as:362-365: sTag is set only once luck/dodge let the hit in.
        if self.units[attacker].hero.has("tag") && victim != attacker {
            self.units[victim].status.tag = 150;
        }
        let unit = &mut self.units[victim];
        if unit.hero.has("damage1") {
            damage *= 1.07;
        } // Source uses 1.07 despite the description.
        if unit.hero.has("damage0") {
            damage *= 1.07;
        }
        if unit.hero.has("will") {
            damage *= 1. - 0.2 * (1. - unit.hp / unit.hp_max);
        }
        if unit.status.zap > 0 {
            damage *= 1.1;
        }
        if unit.dead || unit.spawn_ticks > 0 {
            return false;
        }
        let absorbed = unit.armor.min(damage);
        unit.armor -= absorbed;
        let can_adren = unit.hero.has("adren") && unit.hp > 20. && unit.hp / unit.hp_max > 0.3;
        unit.hp = (unit.hp - (damage - absorbed)).max(0.);
        let mut adren_saved = false;
        if can_adren && unit.hp < 1. {
            unit.hp = 1.;
            adren_saved = true;
        }
        unit.regen_delay = if unit.hero.has("regen1") { 0 } else { 90 };
        unit.status.stealth_delay = 10;
        unit.status.stealth = 0;
        if adren_saved {
            let pos = Vec2::new(unit.pos.x, unit.pos.y - 52.);
            self.events.push(Event::BigText { pos, id: "adren" });
        }
        self.events.push(Event::Hit {
            unit: victim,
            attacker,
            damage,
            headshot,
        });
        if headshot && victim != attacker {
            self.events.push(Event::Headshot {
                pos: Vec2::new(unit.pos.x, unit.pos.y - 52.5),
            });
        }
        if unit.hp <= 0. {
            if !self.finished && headshot && self.enemies(attacker, victim) {
                self.units[attacker].headshots += 1;
            }
            self.kill_with_impact(victim, attacker, headshot)
        }
        true
    }
    fn kill(&mut self, victim: usize, attacker: usize) {
        self.kill_with_impact(victim, attacker, false);
    }
    fn kill_with_impact(&mut self, victim: usize, attacker: usize, headshot: bool) {
        if (self.finished && !self.post_match) || self.units[victim].dead {
            return;
        }
        let friendly = victim != attacker && !self.enemies(victim, attacker);
        if !self.finished && attacker == self.controlled_unit && victim != attacker && !friendly {
            if self.units[attacker].hero.class == ClassId::Engineer
                && self.hit_context.is_some_and(|g| g.is_turret)
            {
                self.events.push(Event::Achievement {
                    id: "eng",
                    amount: 1,
                });
            }
            if self.units[attacker].hero.class == ClassId::Ninja
                && self.units[victim].target != Some(attacker)
            {
                self.events.push(Event::Achievement {
                    id: "nin",
                    amount: 1,
                });
            }
        }
        if self.finished {
            // Unit.as::die always creates the corpse, but its score, kill
            // feed, achievements and Juggernaut changes are inside !gameEnded.
        } else if victim == attacker {
            self.units[attacker].suicides += 1;
            if !matches!(
                self.config.mode,
                GameMode::CaptureTheFlag | GameMode::Domination
            ) {
                self.units[attacker].score -= 1;
            }
        } else if friendly {
            self.units[attacker].betrayals += 1;
            if !matches!(
                self.config.mode,
                GameMode::CaptureTheFlag | GameMode::Domination
            ) {
                self.units[attacker].score -= 1;
            }
        } else {
            self.reward_kill(attacker);
            self.units[attacker].kills += 1;
            if !matches!(
                self.config.mode,
                GameMode::CaptureTheFlag | GameMode::Domination
            ) {
                self.units[attacker].score += 1;
            }
        }
        let u = &mut self.units[victim];
        u.hp = 0.;
        u.dead = true;
        if !self.finished {
            u.deaths += 1;
        }
        u.respawn_ticks = if u.hero.has("spawn1") {
            90
        } else if u.hero.has("spawn0") {
            210
        } else {
            150
        };
        // Unit.die calls endKillstreak for the human, so Muscle Memory only
        // keeps bot streaks (Unit.as:467-469).
        if !u.hero.has("streak2") || victim == self.controlled_unit {
            u.streak_charge = 0.;
        }
        if victim == self.controlled_unit {
            u.streak_ticks = 0;
        }
        u.animate("dead");
        self.events.push(Event::Death {
            unit: victim,
            attacker,
            impact: CorpseImpact {
                force: self.hit_context.map_or(0., |gun| gun.corpse_force),
                break_chance: self.hit_context.map_or(0., |gun| gun.body_break),
                explosion: self.impact_origin,
                headshot,
            },
        });
        if !self.finished {
            self.events.push(Event::KillFeed {
                unit: victim,
                attacker,
                weapon: self.hit_context.map(|gun| gun.name),
            });
        }
        for flag in &mut self.flags {
            if flag.carrier == Some(victim) {
                flag.carrier = None;
                self.events.push(Event::FlagReturned { team: flag.team });
            }
        }
        if !self.finished && self.juggernaut == Some(victim) {
            let next = if victim != attacker {
                Some(attacker)
            } else {
                let candidates: Vec<_> = self
                    .units
                    .iter()
                    .enumerate()
                    // Unit.as:362-367 skips dead and spawn-protected units.
                    .filter(|(i, u)| *i != victim && !u.dead && u.spawn_ticks == 0)
                    .map(|(i, _)| i)
                    .collect();
                if candidates.is_empty() {
                    None
                } else {
                    Some(
                        candidates
                            [(self.random() * candidates.len() as f64) as usize % candidates.len()],
                    )
                }
            };
            if let Some(next) = next {
                self.set_juggernaut(next);
            }
        }
        if !self.finished {
            self.update_gun_game();
            self.check_match_end();
        }
    }
    fn respawn(&mut self, index: usize) {
        let n = self.spawns.len();
        // Unit.getSpawnNode: UT.randEl over the list this unit may use.
        let roll = self.random();
        let pick = |len: usize| ((roll * len as f64) as usize).min(len - 1);
        // Unit.unitSpawn (Unit.as:308): x = curSpawn.x + UT.rand(-5, 5) on every spawn.
        let jitter = self.random() * 10. - 5.;
        let old = &self.units[index];
        let (team, kills, deaths, score, suicides, betrayals, captures, headshots) = (
            old.team,
            old.kills,
            old.deaths,
            old.score,
            old.suicides,
            old.betrayals,
            old.captures,
            old.headshots,
        );
        let team_spawn = {
            let pool = self.spawn_pool(team);
            (!pool.is_empty()).then(|| pool[pick(pool.len())])
        };
        let spawn = team_spawn.unwrap_or_else(|| {
            if matches!(self.config.mode, GameMode::CaptureTheFlag) {
                self.flags
                    .iter()
                    .find(|f| f.team == team)
                    .map(|f| f.home)
                    .unwrap_or(self.spawns[pick(n)])
            } else {
                self.spawns[pick(n)]
            }
        });
        let mut unit = Unit::new(Vec2::new(spawn.x + jitter, spawn.y), team);
        unit.status_frame = old.status_frame;
        unit.gun_game = old.gun_game;
        unit.nav = self.spawn_waypoint(spawn);
        Self::equip(&mut unit, old.loadout[0]);
        if self.config.heroes.get(index).is_some() || old.hero != HeroConfig::default() {
            unit.configure_hero(old.hero.clone());
        }
        // Unit.unitSpawn resets neither Score.streak, streakInProgress nor the
        // Juggernaut scale; die() already cleared what a death clears.
        unit.streak_charge = old.streak_charge;
        unit.streak_ticks = old.streak_ticks;
        unit.jug_scale = old.jug_scale;
        unit.ai_long_view = old.ai_long_view;
        unit.kills = kills;
        unit.deaths = deaths;
        unit.score = score;
        unit.suicides = suicides;
        unit.betrayals = betrayals;
        unit.captures = captures;
        unit.headshots = headshots;
        self.units[index] = unit;
        // HeroConfig carries the persistent equipment; Gun Game replaces that
        // equipment at the current individual/team score after every spawn.
        self.update_gun_game();
        self.events.push(Event::Respawn { unit: index });
    }
}

/// Optional render-driver accumulator. No wall-clock access, rounding or FPS coupling.
#[derive(Default)]
pub struct FixedClock {
    accumulator: f64,
}
impl FixedClock {
    pub fn advance(&mut self, elapsed_seconds: f64) -> u32 {
        if !elapsed_seconds.is_finite() || elapsed_seconds < 0. {
            return 0;
        }
        self.accumulator += elapsed_seconds;
        let ticks = ((self.accumulator + 1e-10) / STEP_SECONDS)
            .floor()
            .min(u32::MAX as f64) as u32;
        self.accumulator -= ticks as f64 * STEP_SECONDS;
        ticks
    }
    pub fn alpha(&self) -> f64 {
        (self.accumulator / STEP_SECONDS).clamp(0., 1.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corpse_impulses_keep_source_family_defaults_and_perfect_overrides() {
        let pistol = WeaponId::Tac45.stats(1, 0, 0);
        assert_eq!((pistol.corpse_force, pistol.body_break), (3., 0.01));
        let shotgun = WeaponId::R870.stats(1, 0, 0);
        assert_eq!((shotgun.corpse_force, shotgun.body_break), (15., 0.1));
        let rocket = WeaponId::Smawg.stats(1, 0, 0);
        assert_eq!((rocket.corpse_force, rocket.body_break), (25., 0.25));
        let club = WeaponId::from_name("Club").unwrap();
        assert_eq!(club.stats(1, 0, 0).corpse_force, 15.);
        assert_eq!(club.stats(1, 3, 0).corpse_force, 45.);
        assert_eq!(WeaponId::Katana.stats(1, 3, 0).body_break, 1.);
    }
    fn rectangle(mask: &mut CollisionMask, x: u32, y: u32, w: u32, h: u32, rgba: [u8; 4]) {
        for py in y..(y + h).min(mask.height) {
            for px in x..(x + w).min(mask.width) {
                let index = (py * mask.width + px) as usize * 4;
                mask.pixels[index..index + 4].copy_from_slice(&rgba);
            }
        }
    }
    fn floor() -> CollisionMask {
        let mut mask = CollisionMask::new(900, 400, vec![0; 900 * 400 * 4]);
        // 0x666666 is a conveyor in Unit.as, so use a neutral opaque surface.
        rectangle(&mut mask, 0, 300, 900, 100, [51, 51, 51, 255]);
        mask
    }
    fn duel(mask: CollisionMask) -> World {
        let mut world = World::new(
            mask,
            vec![Vec2::new(100., 299.5), Vec2::new(500., 299.5)],
            vec![],
        );
        world.units = vec![
            Unit::new(Vec2::new(100., 299.5), 0),
            Unit::new(Vec2::new(500., 299.5), 1),
        ];
        for unit in &mut world.units {
            unit.spawn_ticks = 0;
            unit.grounded = true;
            unit.armor = 0.;
        }
        world.units[0].aim = Vec2::new(500., 275.);
        world.units[1].aim = Vec2::new(100., 275.);
        world
    }
    #[test]
    fn mask_preserves_source_alpha_black_and_semantic_color_rules() {
        let mut mask = CollisionMask::new(6, 1, vec![0; 24]);
        for (x, pixel) in [
            [0, 0, 0, 255],
            [16, 0, 0, 255],
            [0, 102, 255, 255],
            [102, 102, 102, 254],
            [102, 102, 102, 255],
            [0, 0, 1, 255],
        ]
        .into_iter()
        .enumerate()
        {
            mask.pixels[x * 4..x * 4 + 4].copy_from_slice(&pixel);
        }
        assert!(!mask.solid(0., 0.));
        assert!(!mask.solid(1., 0.));
        assert!(mask.solid(2., 0.));
        assert!(!mask.solid(3., 0.));
        assert!(mask.solid(4., 0.));
        assert!(!mask.solid(5., 0.));
        assert_eq!(mask.sample(2.9, 0.), [0, 102, 255, 255]);
        assert!(!mask.solid(6., 0.));
        assert!(!mask.solid(f64::NAN, 0.));
    }
    #[test]
    fn source_acceleration_speed_crouch_and_braking_stay_on_floor() {
        let mask = floor();
        let mut unit = Unit::new(Vec2::new(100., 299.5), 0);
        unit.spawn_ticks = 0;
        unit.grounded = true;
        unit.move_tick(
            Input {
                right: true,
                ..Input::default()
            },
            &mask,
        );
        assert_eq!(unit.vel.x, 1.8);
        assert!((unit.pos.x - 101.8).abs() < 1e-9);
        for _ in 0..10 {
            unit.move_tick(
                Input {
                    right: true,
                    ..Input::default()
                },
                &mask,
            )
        }
        assert_eq!(unit.vel.x, 9.5);
        assert!(unit.grounded);
        assert_eq!(unit.pos.y, 299.5);
        for _ in 0..8 {
            unit.move_tick(Input::default(), &mask)
        }
        assert_eq!(unit.vel.x, 0.);
        for _ in 0..10 {
            unit.move_tick(
                Input {
                    right: true,
                    crouch: true,
                    ..Input::default()
                },
                &mask,
            )
        }
        assert_eq!(unit.vel.x, 4.);
        assert!(unit.crouching);
    }
    #[test]
    fn jump_is_edge_triggered_and_does_not_jump_again_in_air() {
        let mask = floor();
        let mut unit = Unit::new(Vec2::new(100., 299.5), 0);
        unit.spawn_ticks = 0;
        unit.grounded = true;
        unit.move_tick(
            Input {
                jump: true,
                ..Input::default()
            },
            &mask,
        );
        assert!(!unit.grounded);
        assert!((unit.vel.y + 12.2).abs() < 1e-9);
        let first = unit.pos.y;
        unit.move_tick(Input::default(), &mask);
        let before = unit.vel.y;
        unit.move_tick(
            Input {
                jump: true,
                ..Input::default()
            },
            &mask,
        );
        assert!((unit.vel.y - before - 0.8).abs() < 1e-9);
        assert!(unit.pos.y < first);
        for _ in 0..60 {
            unit.move_tick(
                Input {
                    jump: true,
                    ..Input::default()
                },
                &mask,
            )
        }
        assert!(
            unit.grounded,
            "holding jump after landing must not re-trigger"
        );
    }
    #[test]
    fn controller_does_not_pass_ceiling_or_walk_through_high_wall() {
        let mut mask = floor();
        rectangle(&mut mask, 70, 160, 80, 10, [102, 102, 102, 255]);
        rectangle(&mut mask, 250, 80, 30, 220, [102, 102, 102, 255]);
        let mut unit = Unit::new(Vec2::new(100., 299.5), 0);
        unit.spawn_ticks = 0;
        unit.grounded = true;
        for tick in 0..45 {
            unit.move_tick(
                Input {
                    jump: tick == 0,
                    ..Input::default()
                },
                &mask,
            );
            assert!(unit.pos.y >= 220. || unit.pos.x > 167.);
        }
        for _ in 0..60 {
            unit.move_tick(
                Input {
                    right: true,
                    ..Input::default()
                },
                &mask,
            )
        }
        assert!(unit.pos.x < 234.);
        assert!(unit.pos.x > 210.);
    }
    #[test]
    fn small_step_uses_source_auto_climb_and_clears_climb_lock() {
        let mut mask = floor();
        rectangle(&mut mask, 160, 275, 70, 25, [102, 102, 102, 255]);
        let mut unit = Unit::new(Vec2::new(100., 299.5), 0);
        unit.spawn_ticks = 0;
        unit.grounded = true;
        let mut climbed = false;
        for _ in 0..55 {
            unit.move_tick(
                Input {
                    right: true,
                    ..Input::default()
                },
                &mask,
            );
            climbed |= unit.climb != 0;
            unit.climb_ticks = unit.climb_ticks.saturating_sub(1);
            if unit.climb_ticks == 0 {
                unit.climb = 0
            }
        }
        assert!(climbed);
        assert!(unit.pos.x > 230., "x={}", unit.pos.x);
    }
    #[test]
    fn hitscan_is_blocked_by_mask_and_open_lane_damages_enemy() {
        let mut mask = floor();
        rectangle(&mut mask, 300, 180, 15, 120, [102, 102, 102, 255]);
        let mut blocked = duel(mask);
        blocked.fire(0);
        assert_eq!(blocked.units[1].hp, 85.);
        assert!(blocked.tracers[0].to.x <= 301.);
        assert_eq!(blocked.units[0].ammo, 29);
        let mut open = duel(floor());
        open.fire(0);
        assert!(open.units[1].hp < 85.);
        assert!(open
            .events
            .iter()
            .any(|e| matches!(e, Event::Hit { unit: 1, .. })));
    }
    #[test]
    fn armor_absorbs_then_health_and_spawn_protection_rejects_damage() {
        let mut world = duel(floor());
        world.units[1].armor = 7.;
        world.damage(1, 0, 11., false);
        assert_eq!(world.units[1].armor, 0.);
        assert_eq!(world.units[1].hp, 81.);
        world.units[1].spawn_ticks = 45;
        world.damage(1, 0, 999., true);
        assert_eq!(world.units[1].hp, 81.);
    }
    #[test]
    fn headshot_uses_source_multiplier_without_additional_critical_roll() {
        let mut world = duel(floor());
        // The source muzzle is 8px above arm1; aim 8px lower so this
        // damage-only fixture still strikes the middle of the head box.
        world.units[0].aim = Vec2::new(500., 257.5);
        world.units[0].recoil = 0.;
        world.fire(0);
        assert!((world.units[1].hp - (85. - 11. * 1.4)).abs() < 1e-9);
        assert!(world
            .events
            .iter()
            .any(|e| matches!(e, Event::Hit { headshot: true, .. })));
    }
    #[test]
    fn reload_transfers_only_needed_ammo_and_finishes_on_configured_tick() {
        let mut world = duel(floor());
        world.units.truncate(1);
        world.rifle_reload_ticks = 5;
        world.units[0].ammo = 12;
        world.units[0].spare_ammo = 8;
        world.step(Input {
            reload: true,
            ..Input::default()
        });
        assert_eq!(world.units[0].reload_ticks, 5);
        for _ in 0..4 {
            world.step(Input::default())
        }
        assert_eq!(world.units[0].ammo, 12);
        assert_eq!(world.units[0].reload_ticks, 1);
        world.step(Input::default());
        assert_eq!(world.units[0].ammo, 20);
        assert_eq!(world.units[0].spare_ammo, 0);
        assert!(world.events.contains(&Event::Reloaded { unit: 0 }));
    }
    #[test]
    fn switching_cancels_reload_preserves_magazines_and_requires_fire_release() {
        let mut world = duel(floor());
        world.units.truncate(1);
        world.units[0].ammo = 12;
        world.step(Input {
            reload: true,
            ..Input::default()
        });
        assert_eq!(world.units[0].reload_ticks, 42);
        world.step(Input {
            switch_weapon: true,
            fire: true,
            ..Input::default()
        });
        assert_eq!(world.units[0].weapon_name, "P99");
        assert_eq!(world.units[0].reload_ticks, 0);
        assert_eq!(world.units[0].ammo, 10);
        for _ in 0..20 {
            world.step(Input {
                fire: true,
                ..Input::default()
            })
        }
        assert_eq!(
            world.units[0].ammo, 10,
            "held mouse must remain latched after switch"
        );
        world.step(Input::default());
        world.step(Input {
            fire: true,
            ..Input::default()
        });
        assert_eq!(world.units[0].ammo, 9);
        world.step(Input {
            switch_weapon: true,
            ..Input::default()
        });
        assert_eq!(world.units[0].weapon_name, "XM8A1");
        assert_eq!(
            world.units[0].ammo, 12,
            "switching must not refill canceled reload"
        );
    }
    #[test]
    fn dual_and_melee_shots_alternate_fire_and_fire2_until_a_weapon_swap() {
        // Guns.shoot/setFrame: isDual weapons play "<frame>_fire2" every other
        // shot (the knife stab after the slash); swapGuns clears dualFire.
        let mut world = duel(floor());
        world.units.truncate(1);
        world.units[0].loadout = [WeaponId::Knife, WeaponId::P99];
        world.units[0].weapon_slot = 0;
        let mut alt = Vec::new();
        for _ in 0..3 {
            world.fire(0);
            alt.push(world.units[0].fire_alt);
        }
        assert_eq!(alt, [false, true, false]);
        assert!(world.units[0].dual_fire);
        world.units[0].cooldown = 0;
        world.step(Input {
            switch_weapon: true,
            ..Input::default()
        });
        assert!(!world.units[0].dual_fire, "swapGuns clears dualFire");
        world.fire(0);
        world.fire(0);
        assert!(
            !world.units[0].fire_alt,
            "P99 is not isDual and never plays fire2"
        );
    }
    #[test]
    fn rifle_is_automatic_at_seven_tick_cadence_and_pistol_is_semiautomatic() {
        let mut world = duel(floor());
        world.units.truncate(1);
        for _ in 0..30 {
            world.step(Input {
                fire: true,
                ..Input::default()
            })
        }
        assert_eq!(world.units[0].ammo, 25);
        world.step(Input {
            switch_weapon: true,
            ..Input::default()
        });
        for _ in 0..30 {
            world.step(Input {
                fire: true,
                ..Input::default()
            })
        }
        assert_eq!(world.units[0].ammo, 9);
        world.step(Input::default());
        world.step(Input {
            fire: true,
            ..Input::default()
        });
        assert_eq!(world.units[0].ammo, 8);
        assert_eq!(world.units[0].fire_ticks, 6);
    }
    #[test]
    fn elemental_weapons_fire_each_tick_but_sound_every_nine_ticks() {
        // Stats_Guns.as:408-449 gives these guns rps=10 and soundFrames=9.
        // Guns.as:598,627-642 assigns shootDelay=1 while gating only sound.
        for name in [
            "Tesla",
            "Flame Thrower",
            "Flak Cannon",
            "Freeze Ray",
            "Acid Hound",
        ] {
            let id = WeaponId::from_name(name).unwrap();
            let mut world = duel(floor());
            world.units.truncate(1);
            World::equip(&mut world.units[0], id);
            assert_eq!(world.units[0].gun_stats().cooldown, 1);
            let mut shots = 0;
            let mut sounds = Vec::new();
            for tick in 0..18 {
                world.step(Input {
                    fire: true,
                    ..Input::default()
                });
                for event in &world.events {
                    if let Event::Shot { play_sound, .. } = event {
                        shots += 1;
                        if *play_sound {
                            sounds.push(tick);
                        }
                    }
                }
            }
            assert_eq!(shots, 18, "{} shot cadence", id.name());
            assert_eq!(sounds, [0, 9], "{} sound cadence", id.name());
        }
    }
    #[test]
    fn death_respawns_after_a_150_tick_timer_with_protection_and_preserves_score() {
        let mut world = duel(floor());
        world.damage(1, 0, 999., false);
        assert!(world.units[1].dead);
        assert_eq!(world.units[1].respawn_ticks, 150);
        assert_eq!(world.scores, [1, 0]);
        // Disable player shooting; enemy is dead until the exact respawn tick.
        // AI.as:242-276 counts 150 frames down to 0 and spawns on the next one.
        for _ in 0..150 {
            world.step(Input::default())
        }
        assert!(world.units[1].dead);
        world.step(Input::default());
        assert!(!world.units[1].dead);
        assert_eq!(world.units[1].spawn_ticks, 34);
        assert_eq!(world.scores, [1, 0]);
        assert_eq!(world.units[1].deaths, 1);
        // Unit.unitSpawn: x = node.x + UT.rand(-5, 5), y = node.y.
        let pos = world.units[1].pos;
        assert!(
            world
                .spawns
                .iter()
                .any(|s| (s.x - pos.x).abs() <= 5. && s.y == pos.y),
            "respawn {pos:?} must stay within 5px of a spawn node"
        );
    }
    #[test]
    fn emptying_shot_starts_reload_at_once_but_manual_reload_waits_for_shoot_delay() {
        // Guns.as:657: shoot() ends with checkReload(), which ignores
        // shootDelay; Guns.manualReload (Guns.as:743) still waits for it.
        let mut world = duel(floor());
        world.units.truncate(1);
        World::equip(
            &mut world.units[0],
            WeaponId::from_name("Crossbow").unwrap(),
        );
        world.step(Input {
            fire: true,
            ..Input::default()
        });
        assert_eq!(world.units[0].ammo, 0);
        assert!(world.units[0].cooldown > 0);
        assert_eq!(world.units[0].reload_ticks, world.pistol_reload_ticks);
        assert!(world.events.contains(&Event::Reload { unit: 0 }));

        let mut world = duel(floor());
        world.units.truncate(1);
        world.step(Input {
            fire: true,
            ..Input::default()
        });
        assert_eq!(world.units[0].ammo, 29);
        let reload = Input {
            reload: true,
            ..Input::default()
        };
        world.step(reload);
        assert_eq!(
            world.units[0].reload_ticks, 0,
            "XM8A1 shootDelay 7 still running"
        );
        for _ in 0..6 {
            world.step(reload);
        }
        assert!(world.units[0].reload_ticks > 0);
    }
    #[test]
    fn weapon_swap_and_reload_cancel_a_pending_burst() {
        // Guns.as:266-267 (swapGuns) clears burstCount; Guns.as:539 makes the
        // forced burst shots fail while reloading, so neither resumes later.
        let five_seven = WeaponId::from_name("Five Seven").unwrap();
        let mut world = duel(floor());
        world.units.truncate(1);
        World::equip(&mut world.units[0], five_seven);
        world.step(Input {
            fire: true,
            ..Input::default()
        });
        assert_eq!(world.units[0].ammo, 11);
        world.step(Input {
            switch_weapon: true,
            ..Input::default()
        });
        for _ in 0..10 {
            world.step(Input::default());
        }
        assert_eq!(world.units[0].weapon_name, "P99");
        assert_eq!(
            world.units[0].ammo, 10,
            "the burst must not continue with the P99"
        );

        let mut world = duel(floor());
        world.units.truncate(1);
        World::equip(&mut world.units[0], five_seven);
        world.units[0].ammo = 2;
        world.step(Input {
            fire: true,
            ..Input::default()
        });
        for _ in 0..3 {
            world.step(Input::default());
        }
        assert_eq!(world.units[0].ammo, 0);
        assert!(world.units[0].reload_ticks > 0);
        for _ in 0..60 {
            world.step(Input::default());
        }
        assert_eq!(
            world.units[0].ammo, 12,
            "no leftover burst shot after the reload"
        );
    }
    #[test]
    fn regen_delay_waits_while_a_regen_boost_runs() {
        // Status.as:1038-1057: sRegenBoost / regenDelay / regen is an else-if chain.
        let mut world = duel(floor());
        world.units.truncate(1);
        world.units[0].regen_delay = 30;
        world.units[0].status.regen_boost = 10;
        for _ in 0..5 {
            world.step(Input::default());
        }
        assert_eq!(world.units[0].regen_delay, 30);
        world.units[0].status.regen_boost = 0;
        world.step(Input::default());
        assert_eq!(world.units[0].regen_delay, 29);
    }
    #[test]
    fn winner_freezes_simulation_and_reset_restores_match() {
        let mut world = duel(floor());
        world.score_limit = 1;
        world.damage(1, 0, 999., false);
        assert_eq!(world.winner, Some(0));
        assert_eq!(
            world
                .events
                .iter()
                .filter(|e| matches!(e, Event::Victory { .. }))
                .count(),
            1
        );
        let tick = world.tick;
        world.step(Input {
            right: true,
            fire: true,
            ..Input::default()
        });
        assert_eq!(world.tick, tick);
        world.reset();
        assert_eq!(world.winner, None);
        assert_eq!(world.scores, [0, 0]);
        assert_eq!(world.units.len(), 4);
    }
    #[test]
    fn equivalent_render_schedules_deliver_identical_fixed_ticks() {
        fn run(schedule: impl IntoIterator<Item = f64>) -> (u64, Vec2, Vec2, u32) {
            let mut world = duel(floor());
            world.units.truncate(1);
            let mut clock = FixedClock::default();
            for dt in schedule {
                for _ in 0..clock.advance(dt) {
                    world.step(Input {
                        right: true,
                        aim: Vec2::new(850., 260.),
                        ..Input::default()
                    })
                }
            }
            (
                world.tick,
                world.units[0].pos,
                world.units[0].vel,
                world.units[0].ammo,
            )
        }
        let a = run(std::iter::repeat_n(1. / 30., 30));
        let b = run(std::iter::repeat_n(1. / 144., 144));
        assert_eq!(a, b);
        assert_eq!(a.0, 30);
    }
    #[test]
    fn bot_graph_route_and_occluded_line_of_sight_are_used() {
        let mut world = duel(floor());
        world.waypoints = vec![
            Waypoint {
                id: "a".into(),
                pos: Vec2::new(100., 299.),
                connections: vec!["b".into()],
                ..Waypoint::default()
            },
            Waypoint {
                id: "b".into(),
                pos: Vec2::new(300., 250.),
                connections: vec!["c".into()],
                ..Waypoint::default()
            },
            Waypoint {
                id: "c".into(),
                pos: Vec2::new(500., 299.),
                connections: vec![],
                ..Waypoint::default()
            },
        ];
        assert_eq!(world.route_step(0, 2), 1);
        assert!(world.line_clear(Vec2::new(100., 200.), Vec2::new(500., 200.)));
        rectangle(&mut world.mask, 300, 100, 20, 200, [102, 102, 102, 255]);
        assert!(!world.line_clear(Vec2::new(100., 200.), Vec2::new(500., 200.)));
    }

    fn mode_world(mode: GameMode) -> World {
        let mut world = duel(floor());
        world.configure(MatchConfig {
            mode,
            score_limit: 10,
            team_size: 1,
            enemy_team_size: 1,
            ..MatchConfig::default()
        });
        for unit in &mut world.units {
            unit.spawn_ticks = 0;
            unit.armor = 0.;
        }
        world
    }
    #[test]
    fn ffa_treats_every_other_unit_as_enemy_and_selects_individual_winner() {
        let mut world = mode_world(GameMode::Deathmatch);
        world.units[1].team = world.units[0].team;
        world.score_limit = 1;
        world.damage(1, 0, 999., false);
        assert_eq!(world.units[0].kills, 1);
        assert_eq!(world.units[0].betrayals, 0);
        assert_eq!(world.winning_unit, Some(0));
        assert!(world.player_won());
        assert!(world.finished);
    }
    #[test]
    fn signed_penalties_are_preserved_and_team_win_uses_net_score() {
        let mut world = mode_world(GameMode::TeamDeathmatch);
        world.kill(0, 0);
        assert_eq!(world.units[0].score, -1);
        assert_eq!(world.units[0].suicides, 1);
        assert_eq!(world.team_score(0), -1);
        assert_eq!(world.scores[0], 0);
        world.respawn(0);
        world.units[0].spawn_ticks = 0;
        world.score_limit = 1;
        world.kill(1, 0);
        assert_eq!(world.units[0].score, 0);
        assert!(!world.finished);
        world.respawn(1);
        world.kill(1, 0);
        assert!(world.finished);
    }
    #[test]
    fn betrayals_penalize_attacker_and_friendly_fire_can_be_disabled() {
        let mut world = mode_world(GameMode::TeamDeathmatch);
        world.units[1].team = 0;
        world.units[0].pos = Vec2::new(100., 299.5);
        world.units[1].pos = Vec2::new(500., 299.5);
        world.units[0].aim = world.units[1].shoulder();
        let gun = WeaponId::Smawg.stats(1, 0, 0);
        let blast = world.units[1].shoulder();
        world.config.friendly_fire = false;
        world.explode(blast, 0, 10., gun, None);
        assert_eq!(world.units[1].hp, 85.);
        world.config.friendly_fire = true;
        world.explode(blast, 0, 10., gun, None);
        assert!(world.units[1].hp < 85.);
        world.kill(1, 0);
        assert_eq!(world.units[0].betrayals, 1);
        assert_eq!(world.units[0].score, -1);
    }
    #[test]
    fn capture_the_flag_scores_only_after_enemy_flag_returns_home() {
        let mut world = mode_world(GameMode::CaptureTheFlag);
        world.set_objectives([Vec2::new(100., 299.5), Vec2::new(700., 299.5)], vec![]);
        for unit in &mut world.units {
            unit.spawn_ticks = 0;
        }
        world.units[1].pos = Vec2::new(450., 299.5);
        world.units[0].pos = world.flags[1].home;
        world.update_objectives();
        assert_eq!(world.flags[1].carrier, Some(0));
        assert_eq!(world.units[0].weapon_slot, 1);
        assert_eq!(world.scores, [0, 0]);
        world.kill(1, 0);
        assert_eq!(world.scores, [0, 0], "CTF kills do not score");
        world.units[0].pos = world.flags[0].home;
        world.score_limit = 1;
        world.update_objectives();
        assert_eq!(world.flags[1].carrier, None);
        assert_eq!(world.units[0].captures, 1);
        assert_eq!(world.units[0].weapon_slot, 0);
        assert_eq!(world.winner, Some(0));
    }
    #[test]
    fn flag_carrier_death_returns_flag_and_resets_carrier_state() {
        let mut world = mode_world(GameMode::CaptureTheFlag);
        world.flags[1].carrier = Some(0);
        world.kill(0, 1);
        assert_eq!(world.flags[1].carrier, None);
        assert!(world.events.contains(&Event::FlagReturned { team: 1 }));
        world.respawn(0);
        assert_eq!(world.units[0].weapon_slot, 0);
        assert_eq!(world.units[0].score, 0);
    }
    #[test]
    fn domination_uses_ordered_source_capture_and_90_tick_awards() {
        let mut world = mode_world(GameMode::Domination);
        world.set_objectives(
            [Vec2::new(100., 299.5), Vec2::new(700., 299.5)],
            vec![Vec2::new(300., 299.5)],
        );
        world.units[0].spawn_ticks = 0;
        world.units[0].pos = world.holdpoints[0].pos;
        world.units[1].pos = Vec2::new(700., 299.5);
        world.tick = 1;
        for _ in 0..54 {
            world.update_objectives();
        }
        assert_eq!(world.holdpoints[0].owner, None);
        world.update_objectives();
        assert_eq!(world.holdpoints[0].owner, Some(0));
        assert_eq!(world.holdpoints[0].flag_position, -15.);
        assert_eq!(world.scores, [0, 0]);
        world.tick = 90;
        world.update_objectives();
        assert_eq!(world.scores, [1, 0]);
        assert_eq!(world.units[0].captures, 1);
    }
    #[test]
    fn team_gun_game_updates_all_teammates_and_ffa_updates_only_killer() {
        for mode in [GameMode::GunGame, GameMode::TeamGunGame] {
            let mut world = mode_world(mode);
            world.configure(MatchConfig {
                mode,
                score_limit: 6,
                ..MatchConfig::default()
            });
            for unit in &mut world.units {
                unit.spawn_ticks = 0;
            }
            assert_eq!(world.units[0].loadout[0], WeaponId::Tac45);
            world.kill(2, 0);
            assert_eq!(world.units[0].loadout[0], WeaponId::P99);
            assert_eq!(
                world.units[1].loadout[0],
                if mode.is_team() {
                    WeaponId::P99
                } else {
                    WeaponId::Tac45
                }
            );
            world.step(Input {
                switch_weapon: true,
                ..Input::default()
            });
            assert_eq!(world.units[0].weapon_slot, 0);
        }
    }
    #[test]
    fn one_man_army_transfers_role_to_killer_and_heals() {
        let mut world = mode_world(GameMode::OneManArmy);
        let jug = world.juggernaut.unwrap();
        let killer = 1 - jug;
        world.units[killer].hp = 10.;
        world.kill(jug, killer);
        assert_eq!(world.juggernaut, Some(killer));
        assert_eq!(world.units[killer].hp, world.units[killer].hp_max);
        assert_eq!(world.units[killer].team, 1);
        assert_eq!(world.units[jug].team, 0);
        assert_eq!(world.units[killer].score, 1);
    }
    #[test]
    fn timeout_can_draw_and_finished_simulation_freezes() {
        let mut world = mode_world(GameMode::Deathmatch);
        world.config.time_limit_ticks = Some(1);
        world.step(Input::default());
        assert_eq!(world.outcome, MatchOutcome::Draw);
        assert!(world.finished);
        assert_eq!(world.winner, None);
        assert_eq!(world.remaining_ticks(), Some(0));
        let before = world.units[0].pos;
        world.step(Input {
            right: true,
            ..Input::default()
        });
        assert_eq!(world.tick, 1);
        assert_eq!(world.units[0].pos, before);
        world.reset();
        assert!(!world.finished);
    }
    #[test]
    fn timeout_selects_unique_individual_leader_and_team_aggregate() {
        for mode in [GameMode::Deathmatch, GameMode::TeamDeathmatch] {
            let mut world = mode_world(mode);
            world.units[1].score = 2;
            world.config.time_limit_ticks = Some(1);
            world.tick = 1;
            world.check_match_end();
            assert_eq!(world.winner, Some(world.units[1].team));
            assert_eq!(
                world.winning_unit,
                if mode.is_team() { None } else { Some(1) }
            );
            assert!(!world.player_won());
        }
    }
    #[test]
    fn asymmetric_rosters_loadout_and_source_team_spawn_nodes_survive_reset() {
        let mut world = mode_world(GameMode::TeamDeathmatch);
        world.configure(MatchConfig {
            team_size: 1,
            enemy_team_size: 5,
            starting_weapon: WeaponId::FalOsw,
            ..MatchConfig::default()
        });
        world.set_team_spawns([vec![Vec2::new(200., 299.5)], vec![Vec2::new(750., 299.5)]]);
        assert_eq!(world.units.len(), 6);
        // Unit.getSpawnNode: outside CTF everyone uses the shared pool (+-5px).
        let shared = world.spawns.clone();
        let in_pool = |u: &Unit, pool: &[Vec2]| pool.iter().any(|p| (u.pos.x - p.x).abs() <= 5.);
        assert!(world.units.iter().all(|u| in_pool(u, &shared)));
        assert!(world.units[1..].iter().all(|u| u.team == 1));
        world.units[0].score = 3;
        world.kill(0, 1);
        world.respawn(0);
        assert_eq!(world.units[0].score, 3);
        assert_eq!(world.units[0].loadout[0], WeaponId::FalOsw);
        assert_eq!(world.units[0].ammo, 18);
        assert!(in_pool(&world.units[0], &shared));
        // CTF uses spawnsT1/T2, swapped as a pair by Arena.ctfFlip.
        for seed in 1..8 {
            world.config.mode = GameMode::CaptureTheFlag;
            world.config.seed = Some(seed);
            world.reset();
            let (mine, theirs) = if world.ctf_flip {
                (750., 200.)
            } else {
                (200., 750.)
            };
            assert!((world.units[0].pos.x - mine).abs() <= 5.);
            assert!(world.units[1..]
                .iter()
                .all(|u| (u.pos.x - theirs).abs() <= 5.));
            world.kill(0, 1);
            world.respawn(0);
            // Respawns use the same UT.rand(-5, 5) x jitter (Unit.as:308).
            assert!((world.units[0].pos.x - mine).abs() <= 5.);
        }
    }
    #[test]
    fn ctf_bot_keeps_running_objective_while_all_opponents_are_dead() {
        let mut world = mode_world(GameMode::CaptureTheFlag);
        world.flags[0].home = Vec2::new(100., 299.5);
        world.flags[1].home = Vec2::new(700., 299.5);
        world.units[0].pos = Vec2::new(350., 299.5);
        world.units[1].dead = true;
        let input = world.bot_input(0);
        assert!(input.right);
        assert!(!input.fire);
        world.flags[1].carrier = Some(0);
        let input = world.bot_input(0);
        assert!(
            input.left,
            "carrier must return home instead of following enemy flag home"
        );
        assert!(!input.right);
    }
    #[test]
    fn primary_pistol_uses_pistol_reload_and_fire_clip_durations() {
        let mut world = mode_world(GameMode::Deathmatch);
        world.units.truncate(1);
        World::equip(&mut world.units[0], WeaponId::Tac45);
        world.units[0].ammo = 1;
        world.step(Input {
            reload: true,
            ..Input::default()
        });
        assert_eq!(world.units[0].reload_ticks, world.pistol_reload_ticks);
        world.units[0].reload_ticks = 0;
        world.fire(0);
        assert_eq!(world.units[0].fire_ticks, 6);
    }
    #[test]
    fn source_pickups_heal_repair_and_respawn_with_exact_trigger_box() {
        let mut world = mode_world(GameMode::Deathmatch);
        world.units.truncate(1);
        world.pickups = vec![Pickup::new(Vec2::new(200., 200.), PickupKind::Health, 3)];
        // UT.inBox is strict: x == px + 40 is still outside the trigger.
        world.units[0].pos = Vec2::new(240., 200.);
        world.units[0].hp = 1.;
        world.update_pickups();
        assert_eq!(world.units[0].hp, 1.);
        world.units[0].pos.x = 239.5;
        world.update_pickups();
        assert_eq!(world.units[0].hp, 43.5);
        assert_eq!(world.pickups[0].taken_ticks, 2);
        world.update_pickups();
        world.update_pickups();
        assert_eq!(world.units[0].hp, 43.5);
        assert_eq!(world.pickups[0].taken_ticks, 0);
        world.update_pickups();
        assert_eq!(world.units[0].hp, 85.);
        world.pickups = vec![Pickup::new(world.units[0].pos, PickupKind::ArmorBig, 300)];
        world.units[0].armor = 0.;
        world.update_pickups();
        assert_eq!(world.units[0].armor, 75.);
    }
    #[test]
    fn ammo_pickup_restores_primary_spare_while_secondary_is_active_and_preserves_clip() {
        let mut world = mode_world(GameMode::Deathmatch);
        world.units.truncate(1);
        world.units[0].inventory = [[7, 0], [3, 0]];
        world.units[0].weapon_slot = 1;
        world.units[0].ammo = 3;
        world.units[0].spare_ammo = 0;
        world.pickups = vec![Pickup::new(world.units[0].pos, PickupKind::Ammo, 300)];
        world.update_pickups();
        assert_eq!(world.units[0].inventory[0], [7, 30]);
        assert_eq!(world.units[0].ammo, 3);
        assert_eq!(world.units[0].spare_ammo, 0);
        assert_eq!(world.pickups[0].taken_ticks, 299);
        assert!(world.events.contains(&Event::Pickup {
            unit: 0,
            pickup: 0,
            kind: PickupKind::Ammo
        }));
        world.reset();
        assert_eq!(world.pickups.len(), 1);
        assert_eq!(world.pickups[0].taken_ticks, 0);
        assert_eq!(PickupKind::from_id("$ammobig"), Some(PickupKind::AmmoBig));
    }
    #[test]
    fn dead_units_cannot_collect_pickups_but_spawn_protected_units_can() {
        let mut world = mode_world(GameMode::Deathmatch);
        world.units.truncate(1);
        world.pickups = vec![Pickup::new(world.units[0].pos, PickupKind::HealthBig, 300)];
        world.units[0].hp = 1.;
        world.units[0].dead = true;
        world.update_pickups();
        assert_eq!(world.units[0].hp, 1.);
        assert_eq!(world.pickups[0].taken_ticks, 0);
        // Unit.as:735-742 does not check sSpawn.
        world.units[0].dead = false;
        world.units[0].spawn_ticks = 10;
        world.update_pickups();
        assert!(world.units[0].hp > 1.);
        assert!(world.pickups[0].taken_ticks > 0);
    }
    #[test]
    fn bot_below_final_objective_rejoins_graph_instead_of_jumping_in_place() {
        let mut world = mode_world(GameMode::CaptureTheFlag);
        world.units[0].ai.flag_run = true;
        world.units[0].pos = Vec2::new(500., 299.5);
        world.units[0].nav = Some(2);
        world.flags[1].home = Vec2::new(500., 100.);
        world.waypoints = vec![
            Waypoint {
                id: "low".into(),
                pos: Vec2::new(500., 299.5),
                connections: vec!["step".into()],
                ..Default::default()
            },
            Waypoint {
                id: "step".into(),
                pos: Vec2::new(700., 200.),
                connections: vec!["goal".into()],
                ..Default::default()
            },
            Waypoint {
                id: "goal".into(),
                pos: Vec2::new(500., 100.),
                connections: vec!["step".into()],
                ..Default::default()
            },
        ];
        assert!(world.bot_input(0).right);
        assert_eq!(world.units[0].nav, Some(1));
    }
    #[test]
    fn objective_approach_ignores_closer_waypoint_separated_by_solid_platform() {
        let mut world = mode_world(GameMode::Domination);
        rectangle(&mut world.mask, 400, 180, 200, 20, [102, 102, 102, 255]);
        world.waypoints = vec![
            Waypoint {
                id: "above".into(),
                pos: Vec2::new(500., 179.),
                ..Default::default()
            },
            Waypoint {
                id: "below".into(),
                pos: Vec2::new(300., 260.),
                ..Default::default()
            },
        ];
        assert_eq!(world.nearest_waypoint(Vec2::new(500., 260.)), Some(0));
        assert_eq!(world.approach_waypoint(Vec2::new(500., 260.)), Some(1));
    }
    #[test]
    fn bot_finishes_local_objective_approach_beyond_final_graph_node() {
        let mut world = mode_world(GameMode::CaptureTheFlag);
        world.units[0].ai.flag_run = true;
        world.units[0].pos = Vec2::new(300., 299.5);
        world.waypoints = vec![Waypoint {
            id: "end".into(),
            pos: world.units[0].pos,
            ..Default::default()
        }];
        world.flags[1].home = Vec2::new(550., 299.5);
        let input = world.bot_input(0);
        assert!(
            input.right,
            "bot must leave final graph node to enter objective box"
        );
    }
    #[test]
    fn final_upward_approach_waits_for_ledge_before_jumping() {
        let mut world = mode_world(GameMode::CaptureTheFlag);
        // Isolate graph takeoff from the source AI's random wait/crouch decisions.
        world.units[0].hero.dont_stop = true;
        world.units[0].ai.flag_run = true;
        world.flags[1].home = Vec2::new(700., 220.);
        world.waypoints = vec![Waypoint {
            id: "end".into(),
            pos: world.flags[1].home,
            ..Default::default()
        }];
        world.units[0].pos = Vec2::new(100., 299.5);
        world.units[0].grounded = true;
        assert!(
            !world.bot_input(0).jump,
            "do not waste jump far before takeoff edge"
        );
        rectangle(&mut world.mask, 300, 300, 700, 100, [0, 0, 0, 0]);
        world.units[0].pos.x = 275.;
        assert!(
            world.bot_input(0).jump,
            "jump once the edge is within takeoff distance"
        );
    }
    #[test]
    fn native_carrier_route_rejoins_near_transition_before_distant_same_height_node() {
        let mut world = mode_world(GameMode::CaptureTheFlag);
        world.units[0].pos = Vec2::new(100., 299.5);
        world.units[0].grounded = true;
        world.flags[0].home = Vec2::new(900., 199.5);
        world.flags[1].carrier = Some(0);
        world.waypoints = vec![
            Waypoint {
                id: "transition".into(),
                pos: Vec2::new(180., 199.5),
                connections: vec!["home".into()],
                ..Default::default()
            },
            Waypoint {
                id: "far_floor".into(),
                pos: Vec2::new(1000., 299.5),
                connections: vec!["home".into()],
                ..Default::default()
            },
            Waypoint {
                id: "home".into(),
                pos: world.flags[0].home,
                connections: vec!["transition".into()],
                ..Default::default()
            },
        ];
        let input = world.bot_input(0);
        assert_eq!(
            world.units[0].nav,
            Some(0),
            "graph re-entry must not discard the nearby transition merely because it is one jump higher"
        );
        assert!(input.right);
    }
    #[test]
    fn carrier_local_ledge_jump_is_not_disabled_by_a_distant_graph_action_box() {
        let mut world = mode_world(GameMode::CaptureTheFlag);
        world.flags[0].home = Vec2::new(700., 220.);
        world.flags[1].carrier = Some(0);
        world.units[0].pos = Vec2::new(275., 299.5);
        world.units[0].grounded = true;
        rectangle(&mut world.mask, 300, 300, 700, 100, [0, 0, 0, 0]);
        world.waypoints = vec![Waypoint {
            id: "home".into(),
            pos: world.flags[0].home,
            actions: vec![WaypointAction {
                pos: Vec2::new(0., 0.),
                size: Vec2::new(20., 20.),
                action: "j".into(),
            }],
            ..Default::default()
        }];
        let input = world.bot_input(0);
        assert!(
            input.right && input.jump,
            "a carrier at the takeoff edge must still complete the local flag approach"
        );
    }
    #[test]
    fn ffa_source_missions_allow_seven_enemies_and_total_roster_stays_bounded() {
        for mode in [
            GameMode::Deathmatch,
            GameMode::GunGame,
            GameMode::OneManArmy,
        ] {
            let mut world = mode_world(mode);
            world.configure(MatchConfig {
                mode,
                team_size: 1,
                enemy_team_size: 7,
                ..Default::default()
            });
            assert_eq!(world.units.len(), 8);
            assert_eq!(world.config.enemy_team_size, 7);
            world.configure(MatchConfig {
                mode,
                team_size: 5,
                enemy_team_size: 9,
                ..Default::default()
            });
            assert_eq!(world.units.len(), 10);
            world.configure(MatchConfig {
                mode: GameMode::TeamDeathmatch,
                team_size: 1,
                enemy_team_size: 9,
                ..Default::default()
            });
            assert_eq!(world.units.len(), 6);
        }
    }
}
