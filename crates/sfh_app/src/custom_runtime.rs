//! Source custom-match settings: Stats_Misc.buildModList/getMod and
//! MatchSettings.Init/setupMatch. This module never changes a saved profile.
use super::{Frontend, profile};
use sfh_core::{GameMode, MatchConfig};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CustomMatchSettings {
    pub modifier: String,
    /// Original qmDiff selector, independent of the three campaign tiers.
    pub difficulty: u8,
    pub enemies: usize,
    pub score: u32,
    pub use_squad_code: bool,
    pub squad_code: String,
}
impl Default for CustomMatchSettings {
    fn default() -> Self {
        Self {
            modifier: "none".into(),
            difficulty: 3,
            enemies: 5,
            score: 10,
            use_squad_code: false,
            squad_code: String::new(),
        }
    }
}
impl CustomMatchSettings {
    /// Menu.as assigns the linear Number into MatchSettings.qmLevel:int.
    pub fn level(&self) -> u32 {
        (1.0 + 29.0 / 5.0 * f64::from(self.difficulty.clamp(1, 6) - 1)) as u32
    }
    pub fn difficulty_name(&self) -> &'static str {
        ["Very Easy", "Easy", "Medium", "Hard", "Very Hard", "Insane"]
            [self.difficulty.clamp(1, 6) as usize - 1]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModifierDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub exp_multiplier: f64,
    pub unlock_achievement: Option<&'static str>,
    /// Only corpse behavior is affected; the live soldier controller is not.
    pub corpse_physics: bool,
}
pub const MODIFIERS: [ModifierDefinition; 6] = [
    ModifierDefinition {
        id: "none",
        name: "None",
        description: "No mod selected.",
        exp_multiplier: 1.0,
        unlock_achievement: None,
        corpse_physics: false,
    },
    ModifierDefinition {
        id: "sky9",
        name: "Sky9",
        description: "Super Physics!",
        exp_multiplier: 1.0,
        unlock_achievement: None,
        corpse_physics: true,
    },
    ModifierDefinition {
        id: "clips",
        name: "Pack Mule",
        description: "Infinite spare ammo.",
        exp_multiplier: 0.4,
        unlock_achievement: None,
        corpse_physics: false,
    },
    ModifierDefinition {
        id: "bodypop",
        name: "Tin Man",
        description: "Joints are held on with glue.",
        exp_multiplier: 1.0,
        unlock_achievement: Some("secret1"),
        corpse_physics: true,
    },
    ModifierDefinition {
        id: "ammo",
        name: "Wizardry",
        description: "Magically infinite ammo.",
        exp_multiplier: 0.2,
        unlock_achievement: Some("secret2"),
        corpse_physics: false,
    },
    ModifierDefinition {
        id: "party",
        name: "Fiesta",
        description: "Random weapons, every spawn.",
        exp_multiplier: 0.7,
        unlock_achievement: Some("secret3"),
        corpse_physics: false,
    },
];
pub fn modifier(id: &str) -> Option<&'static ModifierDefinition> {
    MODIFIERS.iter().find(|definition| definition.id == id)
}
pub fn modifier_unlocked(profile: &profile::Profile, definition: &ModifierDefinition) -> bool {
    definition.unlock_achievement.is_none_or(|id| {
        profile.achievements.contains(id) || profile.unlocked_modifiers.contains(definition.name)
    })
}
pub fn available_modifiers(profile: &profile::Profile) -> Vec<&'static ModifierDefinition> {
    MODIFIERS
        .iter()
        .filter(|definition| modifier_unlocked(profile, definition))
        .collect()
}
pub fn active_modifier(menu: &Frontend, profile: &profile::Profile) -> &'static ModifierDefinition {
    if menu.campaign || menu.daily.is_some() {
        return &MODIFIERS[0];
    }
    modifier(&menu.custom.modifier)
        .filter(|definition| modifier_unlocked(profile, definition))
        .unwrap_or(&MODIFIERS[0])
}

/// Stats_Misc score lists, including source Gun Game ladders.
pub fn score_options(mode: &str) -> &'static [u32] {
    match mode {
        "dm" => &[5, 10, 15, 25, 50],
        "tdm" => &[10, 15, 25, 50, 100],
        "ctf" => &[3, 5, 7, 10, 15],
        "dom" => &[50, 75, 100, 150, 200],
        "one" => &[5, 10, 25, 50, 100],
        "gg" | "tgg" => &[10, 15, 25, 50, 75],
        _ => &[],
    }
}
pub fn maximum_enemies(mode: &str) -> usize {
    if GameMode::from_id(mode).is_some_and(GameMode::is_team) {
        5
    } else {
        9
    }
}

/// Apply only custom selections. Campaign and daily retain their own settings.
pub fn apply_match_config(menu: &Frontend, profile: &profile::Profile, config: &mut MatchConfig) {
    if menu.campaign || menu.daily.is_some() {
        // setupMatch explicitly clears useMod for campaign and daily.
        config.custom_modifier.clear();
        return;
    }
    config.custom_modifier = active_modifier(menu, profile).id.into();
    config.score_limit = menu.custom_score();
    config.enemy_team_size = menu
        .custom
        .enemies
        .clamp(1, maximum_enemies(menu.mode_id()));
    if let Some(opponents) = menu.custom_opponents() {
        config.enemy_team_size = opponents.len();
    }
    if !config.mode.is_team() {
        config.team_size = 1;
    }
}

/// Unit.die uses uint useExp and multiplies it before UnitInfo.addExp. This
/// reduces both earned XP and funds; objective XP does not use this modifier.
pub fn kill_xp(menu: &Frontend, profile: &profile::Profile, raw: u64) -> u64 {
    (raw as f64 * active_modifier(menu, profile).exp_multiplier) as u64
}

/// Source PhysWorld corpse force formulas are exposed for the corpse renderer.
/// They must not be translated into soldier gravity, jump or damage changes.
pub fn corpse_initial_force(modifier_id: &str, weapon_force: f64) -> f64 {
    if modifier_id == "sky9" {
        (weapon_force + 40.0).min(80.0)
    } else {
        weapon_force
    }
}
#[cfg(test)]
pub fn corpse_hit_force(modifier_id: &str, weapon_force: f64) -> f64 {
    if modifier_id == "sky9" {
        weapon_force * 1.5
    } else {
        weapon_force
    }
}
pub fn corpse_has_joints(modifier_id: &str) -> bool {
    modifier_id != "bodypop"
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (profile::Profile, Frontend) {
        let profile = profile::Profile::default();
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let menu = Frontend::load(&root, &profile, &super::super::Options::default());
        (profile, menu)
    }
    #[test]
    fn default_settings_and_linear_level_are_the_source_quick_match_values() {
        let mut settings = CustomMatchSettings::default();
        assert_eq!(
            (
                &*settings.modifier,
                settings.difficulty,
                settings.enemies,
                settings.score
            ),
            ("none", 3, 5, 10)
        );
        for (index, expected) in [1, 6, 12, 18, 24, 30].into_iter().enumerate() {
            settings.difficulty = index as u8 + 1;
            assert_eq!(settings.level(), expected);
        }
        let Some(source) = crate::original_script("Stats_Misc") else {
            return;
        };
        for definition in MODIFIERS {
            assert!(source.contains(&format!("case \"{}\":", definition.id)));
            assert!(source.contains(&format!("ob.name = \"{}\"", definition.name)));
            assert!(source.contains(&format!("ob.desc = \"{}\"", definition.description)));
        }
    }
    #[test]
    fn achievements_unlock_modifiers_in_source_order_and_locked_state_cannot_leak() {
        let (mut profile, mut menu) = fixture();
        assert_eq!(
            available_modifiers(&profile)
                .iter()
                .map(|m| m.id)
                .collect::<Vec<_>>(),
            vec!["none", "sky9", "clips"]
        );
        assert!(menu.set_custom_modifier("ammo", &profile).is_err());
        menu.custom.modifier = "ammo".into();
        assert_eq!(active_modifier(&menu, &profile).id, "none");
        profile
            .achievements
            .extend(["secret1".into(), "secret2".into(), "secret3".into()]);
        assert_eq!(
            available_modifiers(&profile)
                .iter()
                .map(|m| m.id)
                .collect::<Vec<_>>(),
            vec!["none", "sky9", "clips", "bodypop", "ammo", "party"]
        );
        menu.set_custom_modifier("ammo", &profile).unwrap();
        assert_eq!(active_modifier(&menu, &profile).id, "ammo");
        menu.campaign = true;
        assert_eq!(active_modifier(&menu, &profile).id, "none");
        menu.campaign = false;
        menu.daily = Some(profile::daily_descriptor("20261030").unwrap());
        assert_eq!(active_modifier(&menu, &profile).id, "none");
    }
    #[test]
    fn custom_match_overrides_score_enemy_limit_and_ffa_without_touching_campaign() {
        let (profile, mut menu) = fixture();
        menu.custom.modifier = "clips".into();
        menu.custom.enemies = 9;
        menu.score_override = Some(100);
        let mut config = MatchConfig {
            mode: GameMode::TeamDeathmatch,
            ..Default::default()
        };
        apply_match_config(&menu, &profile, &mut config);
        assert_eq!(config.enemy_team_size, 5);
        assert_eq!(config.score_limit, 100);
        assert_eq!(config.custom_modifier, "clips");
        menu.mode = super::super::MODES
            .iter()
            .position(|id| *id == "dm")
            .unwrap();
        config.mode = GameMode::Deathmatch;
        apply_match_config(&menu, &profile, &mut config);
        assert_eq!(config.enemy_team_size, 9);
        assert_eq!(config.team_size, 1);
        menu.campaign = true;
        let mut before = config.clone();
        before.custom_modifier.clear();
        apply_match_config(&menu, &profile, &mut config);
        assert_eq!(config, before);
    }
    #[test]
    fn source_xp_penalties_and_corpse_only_rules_do_not_change_saved_progression() {
        let (mut profile, mut menu) = fixture();
        profile
            .achievements
            .extend(["secret2".into(), "secret3".into()]);
        let before = serde_json::to_value(&profile).unwrap();
        for (id, expected) in [
            ("none", 5),
            ("sky9", 5),
            ("clips", 2),
            ("ammo", 1),
            ("party", 3),
        ] {
            menu.set_custom_modifier(id, &profile).unwrap();
            assert_eq!(kill_xp(&menu, &profile, 5), expected);
        }
        assert_eq!(corpse_initial_force("sky9", 50.), 80.);
        assert_eq!(corpse_initial_force("sky9", 0.), 40.);
        assert_eq!(corpse_hit_force("sky9", 50.), 75.);
        assert!(!corpse_has_joints("bodypop"));
        assert!(corpse_has_joints("party"));
        assert_eq!(serde_json::to_value(&profile).unwrap(), before);
    }
}
