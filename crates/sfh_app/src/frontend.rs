use super::*;
#[path = "custom_runtime.rs"]
pub mod custom_runtime;
pub use custom_runtime::CustomMatchSettings;

#[derive(Deserialize, Clone)]
pub struct MapEntry {
    pub id: String,
    pub name: String,
    pub manifest: String,
    #[serde(default = "yes")]
    pub available: bool,
}
fn yes() -> bool {
    true
}
#[derive(Deserialize)]
struct MapCatalog {
    maps: Vec<MapEntry>,
}
#[derive(Deserialize, Clone)]
pub struct Mission {
    #[serde(default)]
    pub name: String,
    pub map: String,
    pub mode: String,
    #[serde(default)]
    pub score: u32,
    #[serde(default)]
    pub team1: usize,
    #[serde(default)]
    pub team2: usize,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub unsupported_scripted_features: Vec<String>,
    #[serde(default)]
    pub units: Option<Vec<serde_json::Value>>,
    #[serde(default)]
    pub extra: serde_json::Value,
    #[serde(default)]
    pub squad_extra: serde_json::Value,
    /// "mission" or "challenge" (Stats_Missions challenge name present).
    #[serde(default)]
    pub kind: String,
}
#[derive(Deserialize)]
struct MissionCatalog {
    missions: Vec<Mission>,
}

#[derive(Resource)]
pub struct Frontend {
    pub maps: Vec<MapEntry>,
    pub missions: Vec<Mission>,
    pub map: usize,
    pub mode: usize,
    pub mission: usize,
    pub campaign: bool,
    pub daily: Option<profile::DailyDescriptor>,
    pub difficulty: usize,
    pub team_size: usize,
    pub score_override: Option<u32>,
    pub notice: String,
    pub scoreboard: bool,
    pub armory: bool,
    pub weapon: usize,
    pub custom: CustomMatchSettings,
}
pub const MODES: [&str; 7] = ["tdm", "dm", "ctf", "dom", "one", "gg", "tgg"];
pub const DIFFICULTIES: [&str; 3] = ["NORMAL", "HARD", "INSANE"];
impl Frontend {
    pub fn custom_opponents(&self) -> Option<Vec<HeroConfig>> {
        if self.campaign || self.daily.is_some() || !self.custom.use_squad_code {
            return None;
        }
        squad_code::decode(&self.custom.squad_code).ok()
    }
    pub fn load(root: &std::path::Path, profile: &profile::Profile, options: &Options) -> Self {
        let catalog: MapCatalog = read_json(root.join("derived/scripts/maps.json"));
        let maps = catalog
            .maps
            .into_iter()
            .filter(|m| m.available)
            .collect::<Vec<_>>();
        assert!(
            !maps.is_empty(),
            "No converted maps available in derived/scripts/maps.json"
        );
        let missions =
            read_json::<MissionCatalog>(root.join("derived/scripts/missions.json")).missions;
        let map_id = options
            .map
            .as_deref()
            .unwrap_or(&profile.settings.selected_map);
        let mode_id = options
            .mode
            .as_deref()
            .unwrap_or(&profile.settings.selected_mode);
        let map = maps.iter().position(|m| m.id == map_id).unwrap_or_else(|| {
            panic!("Map '{map_id}' is not available in derived/scripts/maps.json")
        });
        let mode = MODES
            .iter()
            .position(|m| *m == mode_id)
            .unwrap_or_else(|| panic!("Unknown mode '{mode_id}'"));
        Self {
            maps,
            missions,
            map,
            mode,
            // SD.as:355: loading a save selects the newest stage.
            mission: profile.latest_mission(),
            campaign: false,
            daily: None,
            difficulty: 0,
            team_size: 2,
            score_override: options.score,
            notice: String::new(),
            scoreboard: false,
            armory: false,
            weapon: 0,
            custom: CustomMatchSettings::default(),
        }
    }
    pub fn selected_map(&self) -> &MapEntry {
        &self.maps[self.map]
    }
    pub fn selected_mission(&self) -> Option<&Mission> {
        self.campaign
            .then(|| self.missions.get(self.mission))
            .flatten()
    }
    pub fn mode_id(&self) -> &str {
        if let Some(daily) = &self.daily {
            return &daily.mode_id;
        }
        self.selected_mission()
            .map(|m| m.mode.as_str())
            .unwrap_or(MODES[self.mode])
    }
    pub fn map_id(&self) -> &str {
        if let Some(daily) = &self.daily {
            return &daily.map_id;
        }
        self.selected_mission()
            .map(|m| m.map.as_str())
            .unwrap_or(&self.selected_map().id)
    }
    pub fn mode_name(&self) -> &'static str {
        match self.mode_id() {
            "dm" => "Deathmatch",
            "ctf" => "Capture the Flag",
            "dom" => "Domination",
            "one" => "One Man Army",
            "gg" => "Gun Game",
            "tgg" => "Team Gun Game",
            _ => "Team Deathmatch",
        }
    }
    pub fn description(&self) -> &'static str {
        match self.mode_id() {
            "ctf" => "Capture the enemy's flag.",
            "dom" => "Capture and hold zones to gain points.",
            "one" => "Work as a team to kill the One Man Army.",
            "gg" => "Kill to upgrade your weapon.",
            "tgg" => "Kills upgrade your team weapons.",
            _ => "Kill enemies to reach the score.",
        }
    }
    pub fn cycle_map(&mut self, direction: i32) {
        if self.campaign {
            if !self.missions.is_empty() {
                self.mission = (self.mission as i32 + direction)
                    .rem_euclid(self.missions.len() as i32) as usize;
            }
        } else {
            self.map = (self.map as i32 + direction).rem_euclid(self.maps.len() as i32) as usize;
        }
        self.notice.clear();
    }
    pub fn cycle_mode(&mut self, direction: i32) {
        if !self.campaign {
            self.mode = (self.mode as i32 + direction).rem_euclid(MODES.len() as i32) as usize;
            self.custom.score = GameMode::from_id(MODES[self.mode]).unwrap().default_score();
            self.custom.enemies = custom_runtime::maximum_enemies(MODES[self.mode]);
        }
        self.score_override = None;
    }
    pub fn custom_level(&self) -> u32 {
        self.custom.level()
    }
    pub fn custom_score(&self) -> u32 {
        self.score_override.unwrap_or(self.custom.score).max(1)
    }
    pub fn custom_difficulty_name(&self) -> &'static str {
        self.custom.difficulty_name()
    }
    pub fn cycle_custom_difficulty(&mut self, direction: i32) {
        self.custom.difficulty =
            (i32::from(self.custom.difficulty.clamp(1, 6)) - 1 + direction).rem_euclid(6) as u8 + 1;
    }
    pub fn cycle_custom_enemies(&mut self, direction: i32) {
        let max = custom_runtime::maximum_enemies(MODES[self.mode]);
        self.custom.enemies = (self.custom.enemies.clamp(1, max) as i32 - 1 + direction)
            .rem_euclid(max as i32) as usize
            + 1;
    }
    pub fn cycle_custom_score(&mut self, direction: i32) {
        let scores = custom_runtime::score_options(MODES[self.mode]);
        let current = scores
            .iter()
            .position(|score| *score == self.custom_score())
            .unwrap_or(0);
        self.custom.score =
            scores[(current as i32 + direction).rem_euclid(scores.len() as i32) as usize];
        self.score_override = None;
    }
    #[cfg(test)]
    pub fn set_custom_modifier(
        &mut self,
        id: &str,
        profile: &profile::Profile,
    ) -> std::io::Result<()> {
        let definition = custom_runtime::modifier(id)
            .filter(|definition| custom_runtime::modifier_unlocked(profile, definition))
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "Custom modifier is locked or unknown",
                )
            })?;
        self.custom.modifier = definition.id.into();
        Ok(())
    }
    pub fn cycle_custom_modifier(&mut self, direction: i32, profile: &profile::Profile) {
        let modifiers = custom_runtime::available_modifiers(profile);
        let current = modifiers
            .iter()
            .position(|definition| definition.id == self.custom.modifier)
            .unwrap_or(0);
        self.custom.modifier = modifiers
            [(current as i32 + direction).rem_euclid(modifiers.len() as i32) as usize]
            .id
            .into();
    }
    pub fn map_title(&self) -> String {
        if let Some(daily) = &self.daily {
            return format!("DAILY {} / {}", daily.date, daily.map_id.to_uppercase());
        }
        if let Some(m) = self.selected_mission() {
            format!(
                "{:02}  /  {}",
                self.mission + 1,
                if m.name.is_empty() || m.name.starts_with("Mission ") {
                    m.map.to_uppercase()
                } else {
                    m.name.to_uppercase()
                }
            )
        } else {
            self.selected_map().name.to_uppercase()
        }
    }
}

pub fn menu_panel(commands: &mut Commands, x: f32, y: f32, w: f32, h: f32, tint: Color) {
    commands.spawn((
        Sprite::from_color(tint, Vec2::new(w, h)),
        xy(x, y, 82.),
        MenuDecoration,
    ));
}

pub fn setup_menu(commands: &mut Commands, font: &Handle<Font>) {
    menu_panel(
        commands,
        400.,
        307.,
        736.,
        466.,
        color(0.035, 0.055, 0.064).with_alpha(0.96),
    );
    menu_panel(commands, 400., 76., 736., 3., color(0.95, 0.64, 0.19));
    for y in [225., 292., 354.] {
        menu_panel(commands, 400., y, 660., 49., color(0.09, 0.13, 0.15));
    }
    menu_panel(commands, 400., 444., 380., 48., color(0.55, 0.31, 0.07));
    label(commands, font, "", 14., 400., 168., LabelKind::Profile);
    label(commands, font, "", 20., 400., 225., LabelKind::MapChoice);
    label(commands, font, "", 18., 400., 292., LabelKind::ModeChoice);
    label(
        commands,
        font,
        "",
        12.,
        400.,
        323.,
        LabelKind::ModeDescription,
    );
    label(commands, font, "", 16., 400., 354., LabelKind::Difficulty);
    label(commands, font, "", 14., 400., 398., LabelKind::Campaign);
    label(commands, font, "", 12., 400., 488., LabelKind::Notice);
    label(commands, font, "", 12., 400., 520., LabelKind::Navigation);
    label(commands, font, "", 13., 400., 76., LabelKind::Objective);
    label(commands, font, "", 15., 400., 280., LabelKind::Scoreboard);
    label(commands, font, "", 13., 400., 105., LabelKind::Killfeed);
}

#[derive(Component)]
pub struct MenuDecoration;

pub fn show_menu(game: Res<Match>, mut panels: Query<&mut Visibility, With<MenuDecoration>>) {
    for mut v in &mut panels {
        *v = if game.screen != Screen::Game || game.paused {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn production_catalogs_resolve_through_the_app_schema() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut menu = Frontend::load(&root, &profile::Profile::default(), &Options::default());
        assert_eq!(menu.maps.len(), 13);
        assert_eq!(menu.missions.len(), 60);
        for entry in &menu.maps {
            let map: MapDef = read_json(root.join(&entry.manifest));
            assert!(map.width >= 800 && map.height >= 600, "{}", entry.id);
            assert!(!map.spawns.is_empty());
            assert_eq!(map.ctf_flags.len(), 2, "{}", entry.id);
            assert!(!map.holdpoints.is_empty());
            assert!(root.join(&map.mask).is_file());
            assert!(root.join(&map.visual).is_file());
        }
        for mission in &menu.missions {
            assert!(menu.maps.iter().any(|map| map.id == mission.map));
            assert!(GameMode::from_id(&mission.mode).is_some());
            assert!((1..=5).contains(&mission.team1));
            let mode = GameMode::from_id(&mission.mode).unwrap();
            assert!((1..=if mode.is_team() { 5 } else { 9 }).contains(&mission.team2));
            assert!(mission.score > 0);
        }
        menu.campaign = true;
        assert_eq!(menu.map_id(), "factory");
        assert_eq!(menu.mode_id(), "tdm");
        assert_eq!(menu.selected_mission().unwrap().score, 7);
        let guns: WeaponCatalog = read_json(root.join("derived/scripts/weapons.json"));
        assert!(guns.weapons.len() >= 55);
        for id in WeaponId::catalog() {
            assert!(
                guns.weapons.iter().any(|w| w.source_id == weapon_key(id)),
                "Missing original gun art: {}",
                id.name()
            );
        }
    }
    #[test]
    fn custom_controls_cycle_the_source_lists_and_preserve_campaign_tier() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut profile = profile::Profile::default();
        let mut menu = Frontend::load(&root, &profile, &Options::default());
        let campaign_difficulty = menu.difficulty;
        menu.custom.difficulty = 1;
        menu.cycle_custom_difficulty(-1);
        assert_eq!(menu.custom.difficulty, 6);
        assert_eq!(menu.custom_level(), 30);
        menu.cycle_custom_difficulty(1);
        assert_eq!(menu.custom_difficulty_name(), "Very Easy");
        assert_eq!(menu.difficulty, campaign_difficulty);
        menu.custom.enemies = 5;
        menu.cycle_custom_enemies(1);
        assert_eq!(menu.custom.enemies, 1);
        menu.mode = MODES.iter().position(|id| *id == "dm").unwrap();
        menu.custom.enemies = 1;
        menu.cycle_custom_enemies(-1);
        assert_eq!(menu.custom.enemies, 9);
        menu.custom.score = 5;
        menu.cycle_custom_score(-1);
        assert_eq!(menu.custom_score(), 50);
        menu.cycle_custom_score(1);
        assert_eq!(menu.custom_score(), 5);
        menu.cycle_custom_modifier(-1, &profile);
        assert_eq!(menu.custom.modifier, "clips");
        profile.achievements.insert("secret2".into());
        menu.cycle_custom_modifier(1, &profile);
        assert_eq!(menu.custom.modifier, "ammo");
        menu.cycle_mode(1);
        let mode = GameMode::from_id(menu.mode_id()).unwrap();
        assert_eq!(menu.custom_score(), mode.default_score());
        assert_eq!(menu.custom.enemies, if mode.is_team() { 5 } else { 9 });
    }
}
