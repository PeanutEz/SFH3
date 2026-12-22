//! Source MatchSettings.setupMatch roster construction; simulation owns combat.
use super::*;

/// MatchSettings.setupMatch runs before every match: custom AI bots are rebuilt
/// from `Stats_Classes.newHero(...)` plus a random level (MatchSettings.as:283-300),
/// all through UT.rand/UT.randEl, which are plain Math.random (UT.as:102-105,188-191).
/// Flash never seeds or saves that state, so each deploy rolls a new enemy team.
/// This stands in for Math.random with process entropy plus a per-setup counter,
/// leaving profile.rng_state untouched.
fn setup_entropy() -> u64 {
    static ENTROPY: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *ENTROPY.get_or_init(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0x9e37_79b9_7f4a_7c15, |elapsed| elapsed.as_nanos() as u64)
    })
}

/// Testable seam for the setup seed: equal (base, nonce) always reproduces a
/// roster, so tests and replay never touch the wall clock.
pub fn match_seed(base: u64, nonce: u64) -> u64 {
    let mut state = base ^ nonce.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    state ^= state >> 30;
    state = state.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    state ^= state >> 27;
    state = state.wrapping_mul(0x94d0_49bb_1331_11eb);
    state ^ (state >> 31)
}

/// Seed for the next match setup; the counter advances once per roster build,
/// so two consecutive custom matches cannot receive the same enemy team.
pub fn next_match_seed() -> u64 {
    static NONCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let nonce = NONCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    match_seed(setup_entropy(), nonce)
}

/// Fixed seed for `--demo`/`--smoke-test` captures, which stay reproducible.
pub fn capture_seed(menu: &Frontend) -> u64 {
    ((menu.mission + 1) * 997) as u64
}

pub fn roster(
    menu: &Frontend,
    profile: &profile::Profile,
    allies: usize,
    enemies: usize,
) -> Vec<HeroConfig> {
    roster_with_seed(menu, profile, allies, enemies, next_match_seed())
}

/// Source probability ranges with an explicit seed keep a setup reproducible
/// for replay and testing without touching saved progression RNG. Play calls
/// `roster`, which picks a new seed for every match.
pub fn roster_with_seed(
    menu: &Frontend,
    profile: &profile::Profile,
    allies: usize,
    enemies: usize,
    seed: u64,
) -> Vec<HeroConfig> {
    let mission = if menu.daily.is_none() {
        menu.selected_mission()
    } else {
        None
    };
    let mut random = RosterRandom(seed ^ 0x9e3779b97f4a7c15);
    let mut heroes = Vec::new();
    for (index, id) in profile.squad.iter().take(allies).enumerate() {
        let Some(hero) = profile.hero(*id) else {
            continue;
        };
        let class = ClassId::from_id(&hero.class_id).expect("Saved class must resolve");
        let mut config = HeroConfig::for_class(class);
        config.name = hero.name.clone();
        config.body_frame = hero.body as u32;
        config.head_frame = hero.head as u32;
        config.color = hero.color as u32;
        config.face = hero.face as u32;
        config.skin = hero.skin as u32;
        config.hair = hero.hair as u32;
        config.level = hero.level;
        config.status = hero.status;
        config.skills = hero
            .skills
            .iter()
            .cloned()
            .chain(std::iter::once(hero.flaw.clone()))
            .collect();
        config.trait_id = Some(hero.trait_id.clone());
        config.streak = Some(hero.streak.clone());
        config.captain = index == 0;
        for (secondary, item_id) in [(false, hero.primary_item), (true, hero.secondary_item)] {
            if let Some(item) = item_id.and_then(|id| profile.item(id)) {
                let gun = weapon_id(&item.weapon_id);
                if secondary {
                    config.secondary = gun;
                    config.secondary_level = item.level;
                    config.secondary_rarity = item.rarity;
                    config.secondary_upgrades = item.upgrades as u32;
                } else {
                    config.primary = gun;
                    config.primary_level = item.level;
                    config.primary_rarity = item.rarity;
                    config.primary_upgrades = item.upgrades as u32;
                }
            }
        }
        if let Some(m) = mission {
            apply_extras(&mut config, &m.squad_extra);
        }
        heroes.push(config);
    }
    while heroes.len() < allies {
        heroes.push(HeroConfig::for_class(ClassId::Engineer));
    }
    if let Some(opponents) = menu.custom_opponents() {
        // SD.readSquadCode: new GunInfo(id, lvl, rarity, true) rolls each
        // upgrade bit at 10%, so imported guns differ per match.
        for mut hero in opponents.into_iter().take(enemies) {
            for upgrades in [&mut hero.primary_upgrades, &mut hero.secondary_upgrades] {
                *upgrades = (0..5).fold(0, |bits, i| {
                    if random.next() < 0.1 {
                        bits | 1 << i
                    } else {
                        bits
                    }
                });
            }
            heroes.push(hero);
        }
        return heroes;
    }
    let requirement = profile::mission_level(menu.mission, (menu.difficulty + 1) as u8);
    let mut class_counts = HashMap::<String, usize>::new();
    for index in 0..enemies {
        let preset = mission
            .and_then(|m| m.units.as_ref())
            .and_then(|u| u.get(index));
        // An explicit Stats_Missions.u("", "", ...) defaults to Engineer and
        // unowned class weapons. Only generated opponents use random classes
        // and the "enemy" equipment template.
        let classes = if menu.daily.is_some() {
            profile
                .unlocked_classes
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
        } else if mission.is_some() {
            vec!["eng", "jug", "med", "gun"]
        } else {
            profile::CLASS_IDS.to_vec()
        };
        let class = if let Some(preset) = preset {
            preset["class"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or("eng")
        } else {
            // Prefer the least represented role. Randomize ties so each match
            // keeps a different composition without four identical bot roles.
            let minimum = classes
                .iter()
                .map(|id| class_counts.get(*id).copied().unwrap_or(0))
                .min()
                .unwrap_or(0);
            let available: Vec<_> = classes
                .iter()
                .copied()
                .filter(|id| class_counts.get(*id).copied().unwrap_or(0) == minimum)
                .collect();
            available[(random.next() * available.len() as f64) as usize]
        };
        *class_counts.entry(class.to_string()).or_default() += 1;
        let specific = if let Some(preset) = preset {
            preset["specific"].as_str().unwrap_or("")
        } else {
            "enemy"
        };
        let jitter = random.next();
        let setup_level = if mission.is_some() {
            let base = (requirement as f64 * (0.8 + jitter * 0.4))
                .round()
                .clamp(1.0, 35.0) as i64;
            // Source clamps before both raises; levels may legitimately be zero
            // in the tutorial or exceed35 in late challenges.
            (base
                + mission
                    .and_then(|m| m.extra["raiseLvl"].as_i64())
                    .unwrap_or(0)
                + preset
                    .and_then(|p| p["extra"]["raiseLvl"].as_i64())
                    .unwrap_or(0))
            .max(0) as u32
        } else if menu.daily.is_some() {
            (requirement as f64 + 1.0 + jitter).round().clamp(1.0, 35.0) as u32
        } else {
            (menu.custom_level() as f64 * (0.8 + jitter * 0.4)).clamp(1.0, 35.0) as u32
        };
        let source = profile::source_hero_template(
            class,
            specific,
            preset.and_then(|p| p["name"].as_str()).unwrap_or(""),
            setup_level,
            random.seed(),
        )
        .expect("Original enemy preset must resolve");
        let class =
            ClassId::from_id(&source.hero.class_id).expect("Original preset class must resolve");
        let mut config = HeroConfig::for_class(class);
        let extra = preset
            .map(|p| &p["extra"])
            .filter(|extra| extra.is_object());
        // UnitInfo.setupLevelStats applies extra.levelUp to the hero after the
        // incoming level was chosen; its weapon levels keep the incoming value.
        config.level = (i64::from(setup_level)
            + extra.and_then(|e| e["levelUp"].as_i64()).unwrap_or(0))
        .max(0) as u32;
        config.name = source.hero.name.clone();
        config.body_frame = source.hero.body as u32;
        config.head_frame = source.hero.head as u32;
        config.color = source.hero.color as u32;
        config.face = source.hero.face as u32;
        config.skin = source.hero.skin as u32;
        config.hair = source.hero.hair as u32;
        config.trait_id = Some(source.hero.trait_id.clone());
        config.streak = Some(source.hero.streak.clone());
        config.skills = if extra.is_some() {
            // Stats_Missions.u replaces UnitInfo.extra completely. For eMed,
            // supplied permRegen/statMod therefore replaces its template skills.
            source
                .hero
                .selected_perks
                .iter()
                .enumerate()
                .filter_map(|(tier, choice)| {
                    (1..=2)
                        .contains(choice)
                        .then(|| source.hero.perk_choices[tier][*choice as usize - 1].clone())
                })
                .collect()
        } else {
            source.hero.skills.clone()
        };
        config.skills.extend(
            std::iter::once(source.hero.flaw.clone())
                .chain(source.weapon_mod)
                .chain(source.armor_mod),
        );
        config.primary = weapon_id(&source.primary.weapon_id);
        config.secondary = weapon_id(&source.secondary.weapon_id);
        config.primary_rarity = source.primary.rarity;
        config.secondary_rarity = source.secondary.rarity;
        config.primary_upgrades = source.primary.upgrades as u32;
        config.secondary_upgrades = source.secondary.upgrades as u32;
        let owns_equipment = matches!(
            specific,
            "enemy" | "eNin" | "eMer" | "eMed" | "eSni" | "justin" | "mike"
        ) || specific.starts_with("eEli");
        // setupLevelStats only changes owned GunInfo objects. Empty preset or
        // unique hero loadouts fall back to level1 Guns.getDefaultWeapon.
        config.primary_level = if owns_equipment { setup_level } else { 1 };
        config.secondary_level = if owns_equipment { setup_level } else { 1 };
        if let Some(extra) = extra {
            apply_extras(&mut config, extra);
        }
        config.skills.sort();
        config.skills.dedup();
        heroes.push(config);
    }
    heroes
}
fn apply_extras(config: &mut HeroConfig, extra: &serde_json::Value) {
    if let Some(skills) = extra["skills"].as_object() {
        for id in skills.keys() {
            // UnitInfo.InitStats assigns Stats_Perks.itemOb[id].val. The extra
            // object's numeric value is a marker, not a multiplier or a gate.
            if !config.skills.contains(id) {
                config.skills.push(id.clone());
            }
        }
    }
    if let Some(modifier) = extra["statMod"].as_f64() {
        config.stat_modifier = modifier;
    }
    config.permanent_regen = extra["permRegen"].as_i64().unwrap_or(0) > 0;
    config.permanent_reflect = extra["permReflect"].as_i64().unwrap_or(0) > 0;
    config.permanent_wallhack = extra["permWallhack"].as_i64().unwrap_or(0) > 0;
    config.permanent_akimbo = extra["permAkimbo"].as_i64().unwrap_or(0) > 0;
    config.scale_modifier = extra["scale"].as_f64().unwrap_or(0.);
    config.no_shoot = extra["noShoot"].as_i64().unwrap_or(0) > 0;
    config.no_aim = extra["noAim"].as_i64().unwrap_or(0) > 0;
    config.dont_stop = extra["dontStop"].as_i64().unwrap_or(0) > 0;
    config.initial_kills = extra["kills"].as_u64().unwrap_or(0) as u32;
}

struct RosterRandom(u64);
impl RosterRandom {
    fn next(&mut self) -> f64 {
        if self.0 == 0 {
            self.0 = 0xa0761d6478bd642f;
        }
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn seed(&mut self) -> u64 {
        self.next();
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_campaign_and_saved_equipment_resolve_to_combat() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let profile = profile::Profile::default();
        let mut menu = Frontend::load(&root, &profile, &Options::default());
        menu.campaign = true;
        for index in 0..menu.missions.len() {
            menu.mission = index;
            let enemy = menu.selected_mission().unwrap().team2;
            let heroes = fixed_roster(&menu, &profile, 1, enemy);
            assert_eq!(heroes.len(), 1 + enemy);
            assert!(heroes[0].captain);
            assert_eq!(heroes[0].class.id(), profile.heroes[0].class_id);
            for hero in &heroes {
                assert!(hero.level <= 45);
                assert!(hero.stats().health > 0.);
            }
        }
        menu.mission = 4;
        let heroes = fixed_roster(&menu, &profile, 1, 5);
        assert_eq!(heroes[1].class, ClassId::Medic);
        assert!(heroes[1].permanent_regen);
        assert_eq!(heroes[1].stat_modifier, 0.2);
    }

    fn fixture() -> (profile::Profile, Frontend) {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let profile = profile::Profile::default();
        let mut menu = Frontend::load(&root, &profile, &Options::default());
        menu.campaign = true;
        (profile, menu)
    }

    /// Play calls `roster`, which re-rolls the setup seed every match. Tests that
    /// assert exact hero data pin the pre-random seed instead.
    fn fixed_roster(
        menu: &Frontend,
        profile: &profile::Profile,
        allies: usize,
        enemies: usize,
    ) -> Vec<HeroConfig> {
        roster_with_seed(menu, profile, allies, enemies, capture_seed(menu))
    }

    #[test]
    fn empty_presets_keep_source_engineer_defaults_and_replacement_extras() {
        let (profile, mut menu) = fixture();
        menu.mission = 9;
        let heroes = fixed_roster(&menu, &profile, 1, 5);
        for hero in &heroes[1..] {
            assert_eq!(hero.class, ClassId::Engineer);
            assert_eq!(hero.primary, WeaponId::HoneyBadger);
            assert_eq!(hero.secondary, WeaponId::Tac45);
            assert_eq!((hero.primary_level, hero.secondary_level), (1, 1));
            assert!(hero.has("streak_"));
            assert!(
                !hero
                    .skills
                    .iter()
                    .any(|id| profile::attachment_definition(id).is_some())
            );
        }
        menu.mission = 4;
        let heroes = fixed_roster(&menu, &profile, 1, 5);
        for hero in &heroes[1..] {
            assert!(hero.permanent_regen);
            // Stats_Missions.u replaces UnitInfo.extra completely, so eMed's
            // template skills {regen1, regen2, streak_} must not leak.
            assert!(!hero.has("regen1"));
            assert!(!hero.has("regen2"));
            assert!(!hero.has("streak_"));
            assert_eq!(hero.trait_id.as_deref(), Some("aura"));
        }
    }

    #[test]
    fn source_level_jitter_then_raises_reaches_owned_guns_without_second_clamp() {
        let (profile, mut menu) = fixture();
        menu.mission = 0;
        let heroes = fixed_roster(&menu, &profile, 1, 1);
        assert_eq!(
            (
                heroes[1].level,
                heroes[1].primary_level,
                heroes[1].secondary_level
            ),
            (0, 0, 0)
        );
        menu.mission = 59;
        menu.difficulty = 2;
        let mut saw_above35 = false;
        for seed in 1..100 {
            let heroes = roster_with_seed(&menu, &profile, 1, 2, seed * 0x123456789);
            for hero in &heroes[1..] {
                assert!((29..=40).contains(&hero.level));
                assert_eq!(hero.primary_level, hero.level);
                assert_eq!(hero.secondary_level, hero.level);
                saw_above35 |= hero.level > 35;
            }
        }
        assert!(saw_above35);
        menu.mission = 39;
        let heroes = fixed_roster(&menu, &profile, 1, 5);
        let hitman = &heroes[5];
        assert_eq!(hitman.class, ClassId::Engineer);
        assert_eq!(hitman.stat_modifier, 2.);
        assert_eq!(hitman.scale_modifier, 0.5);
        assert_eq!((hitman.primary_level, hitman.secondary_level), (1, 1));
    }

    #[test]
    fn extra_levelup_changes_hero_only_and_skill_values_are_source_markers() {
        let (profile, mut menu) = fixture();
        menu.mission = 4;
        let preset = &mut menu.missions[4].units.as_mut().unwrap()[0];
        preset["extra"] =
            serde_json::json!({"raiseLvl":3,"levelUp":2,"skills":{"streak_":0,"regen1":-1}});
        let heroes = fixed_roster(&menu, &profile, 1, 5);
        let hero = &heroes[1];
        assert_eq!(hero.level, hero.primary_level + 2);
        assert_eq!(hero.primary_level, hero.secondary_level);
        assert!(hero.has("streak_"));
        assert!(hero.has("regen1"));
        assert!(!hero.has("regen2"));
        let before = profile.heroes[0].level;
        menu.missions[4].squad_extra = serde_json::json!({"raiseLvl":20,"skills":{"stealth_":0}});
        let heroes = fixed_roster(&menu, &profile, 1, 5);
        assert_eq!(heroes[0].level, before);
        assert!(heroes[0].has("stealth_"));
    }

    #[test]
    fn generated_enemy_roles_are_balanced_without_changing_presets() {
        let (profile, mut menu) = fixture();
        menu.campaign = false;
        menu.daily = None;
        for seed in 1..40 {
            let heroes = roster_with_seed(&menu, &profile, 1, 16, seed);
            let mut counts = HashMap::new();
            for hero in &heroes[1..] {
                *counts.entry(hero.class.id()).or_insert(0) += 1;
            }
            assert_eq!(counts.len(), 8);
            assert!(counts.values().all(|count| *count == 2));
            let five = roster_with_seed(&menu, &profile, 1, 5, seed);
            let roles: std::collections::HashSet<_> =
                five[1..].iter().map(|hero| hero.class.id()).collect();
            assert_eq!(roles.len(), 5);
        }
    }

    #[test]
    fn daily_and_custom_use_distinct_source_class_pools_and_level_rules() {
        let (mut profile, mut menu) = fixture();
        menu.campaign = false;
        menu.mission = 50;
        menu.difficulty = 1;
        menu.daily = Some(profile::daily_descriptor("20261030").unwrap());
        profile.unlocked_classes = vec!["sni".into()];
        let heroes = fixed_roster(&menu, &profile, 1, 5);
        let req = profile::mission_level(50, 2);
        for hero in &heroes[1..] {
            assert_eq!(hero.class, ClassId::Sniper);
            assert!((req + 1..=req + 2).contains(&hero.level));
            assert_eq!(hero.level, hero.primary_level);
        }
        menu.daily = None;
        profile.heroes[0].level = 30;
        menu.custom.difficulty = 4;
        let mut classes = std::collections::BTreeSet::new();
        for seed in 1..100 {
            for hero in &roster_with_seed(&menu, &profile, 1, 5, seed * 0x987654321)[1..] {
                classes.insert(hero.class.id());
                assert!((14..=21).contains(&hero.level));
            }
        }
        assert_eq!(classes.len(), 8);
    }

    #[test]
    fn custom_setups_reroll_enemies_per_match_but_explicit_seeds_repeat() {
        let (profile, mut menu) = fixture();
        menu.campaign = false;
        menu.daily = None;
        menu.mission = 50;
        menu.custom.difficulty = 4;
        let enemy_signature =
            |heroes: &[HeroConfig]| -> Vec<(String, u32, String, &'static str, &'static str)> {
                heroes
                    .iter()
                    .skip(1)
                    .map(|hero| {
                        (
                            hero.class.id().to_string(),
                            hero.level,
                            hero.name.clone(),
                            hero.primary.name(),
                            hero.secondary.name(),
                        )
                    })
                    .collect()
            };
        // MatchSettings.as:283-300 rebuilds the enemy team through
        // Math.random on every deploy, so two custom matches cannot match.
        let first = enemy_signature(&roster(&menu, &profile, 1, 5));
        let second = enemy_signature(&roster(&menu, &profile, 1, 5));
        assert_ne!(first, second, "each custom setup must re-roll enemies");
        assert_ne!(next_match_seed(), next_match_seed());
        // Replay and tests still reproduce a setup from an explicit seed.
        let seed = match_seed(0x1234_5678, 3);
        assert_eq!(seed, match_seed(0x1234_5678, 3));
        assert_ne!(seed, match_seed(0x1234_5678, 4));
        assert_eq!(
            roster_with_seed(&menu, &profile, 1, 5, seed),
            roster_with_seed(&menu, &profile, 1, 5, seed)
        );
    }

    #[test]
    fn all_sixty_rosters_resolve_at_each_difficulty_without_mutating_profile() {
        let (profile, mut menu) = fixture();
        let before = serde_json::to_value(&profile).unwrap();
        for difficulty in 0..3 {
            menu.difficulty = difficulty;
            for mission in 0..60 {
                menu.mission = mission;
                let enemies = menu.selected_mission().unwrap().team2;
                let first = roster_with_seed(&menu, &profile, 1, enemies, 12345);
                assert_eq!(first, roster_with_seed(&menu, &profile, 1, enemies, 12345));
                assert_eq!(first.len(), enemies + 1);
                for hero in first {
                    assert!(hero.stats().health.is_finite());
                    assert!(hero.stats().health > 0.);
                    assert!(
                        hero.unsupported_skills().is_empty(),
                        "mission{}: {:?}",
                        mission + 1,
                        hero.unsupported_skills()
                    );
                }
            }
        }
        assert_eq!(serde_json::to_value(&profile).unwrap(), before);
    }
}

/// Hud.setMsg speech bubble (mc_speak): speaker unit, text and expiry tick.
#[derive(Clone, Debug, PartialEq)]
pub struct Speech {
    pub unit: usize,
    pub text: String,
    pub until_tick: u64,
}

/// Game.as:311-401 `extra.developers` script for "Devs de la muerte".
/// Phases advance on team 1 score; case 3 has no `break` in the source and
/// falls into case 4 in the same frame.
pub fn developers_step(world: &mut World, stage: &mut u8) -> Option<Speech> {
    let find = |world: &World, name: &str| world.units.iter().position(|u| u.hero.name == name);
    let (Some(mike), Some(justin)) = (find(world, "Mike"), find(world, "Justin")) else {
        return None;
    };
    let score = world.scores[0];
    let mut speech = None;
    let mut phase =
        |world: &mut World, speaker: usize, text: &str, edit: &dyn Fn(&mut HeroConfig)| {
            for index in [mike, justin] {
                edit(&mut world.units[index].hero);
                // Dead units pick the change up through configure_hero on respawn.
                if !world.units[index].dead {
                    world.units[index].reset_status();
                }
            }
            speech = Some(Speech {
                unit: speaker,
                text: text.into(),
                until_tick: world.tick + 4 * 30,
            });
        };
    let set_stealth = |hero: &mut HeroConfig, on: bool| {
        hero.skills.retain(|s| s != "stealth_");
        if on {
            hero.skills.push("stealth_".into());
        }
    };
    match *stage {
        0 => {
            for index in [mike, justin] {
                if !world.units[index].dead {
                    world.units[index].reset_status();
                }
            }
            *stage = 1;
        }
        1 if score >= 4 => {
            phase(
                world,
                mike,
                "We're taking damage, Defensive Stance!",
                &|h| h.permanent_reflect = true,
            );
            *stage = 2;
        }
        2 if score >= 8 => {
            phase(
                world,
                justin,
                "I've got an idea, Stick to the Shadows!",
                &|h| {
                    h.permanent_reflect = false;
                    set_stealth(h, true);
                },
            );
            *stage = 3;
        }
        3 | 4 => {
            if *stage == 3 && score >= 12 {
                phase(
                    world,
                    mike,
                    "I'm in pain, here comes the Heal Train!",
                    &|h| {
                        set_stealth(h, false);
                        h.permanent_regen = true;
                    },
                );
                *stage += 1;
            }
            if score >= 16 {
                phase(
                    world,
                    justin,
                    "This isn't working... Bring on the Hax!",
                    &|h| {
                        h.permanent_regen = false;
                        h.permanent_wallhack = true;
                    },
                );
                *stage += 1;
            }
        }
        5 if score >= 20 => {
            phase(world, mike, "Time for our TRUE FORMS!", &|h| {
                h.permanent_reflect = true;
                h.permanent_wallhack = true;
                h.permanent_regen = true;
                set_stealth(h, true);
                // MC.scale = oscale = scale = 1.3 (absolute, not class size + extra).
                h.scale_modifier = 1.3 - h.class.size();
            });
            *stage = 6;
        }
        6 if score >= 23 => {
            phase(world, justin, "That's it, DOUBLE WEAPONS!", &|h| {
                h.permanent_akimbo = true
            });
            *stage = 7;
        }
        _ => {}
    }
    speech
}

/// Game.as `extra.tut1` / `extra.tut2` HUD scripts: one-way stages keyed on
/// team 1 score. Returns the HUD frame to show after this tick, if any.
pub fn tutorial_step(kind: u8, stage: &mut u8, score: i32, started: bool) -> Option<&'static str> {
    let advance = |stage: &mut u8, ready: bool| {
        if ready {
            *stage += 1;
        }
    };
    match (kind, *stage) {
        (1, 0) => advance(stage, score == 0 && started),
        (1, 1) => advance(stage, score >= 1),
        (1, 2) => advance(stage, score >= 2),
        (1, 3) => advance(stage, score >= 5),
        (1, 4) => advance(stage, score >= 6),
        (2, 0) => advance(stage, score >= 5),
        (2, 1) => advance(stage, score >= 20),
        _ => {}
    }
    match (kind, *stage) {
        (1, 1) => Some("hud_tutmove"),
        (1, 2) => Some("hud_tutswitch"),
        (1, 4) => Some("hud_tutstreak"),
        (2, 1) => Some("hud_tutmember"),
        _ => None,
    }
}
