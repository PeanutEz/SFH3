use super::*;
#[derive(Deserialize)]
struct Song {
    id: String,
    name: String,
    path: String,
}
#[derive(Deserialize)]
struct Catalog {
    menu: Song,
    tracks: Vec<Song>,
    special: Vec<Song>,
}
#[derive(Resource)]
pub struct Music {
    catalog: Catalog,
    last: String,
    pub title: String,
    index: usize,
    match_id: String,
}
#[derive(Component)]
pub struct MusicPlayer;
/// SH.maxVolume.
const MAX_VOLUME: f32 = 0.8;
/// Current SH.musicVol.volume of the active channel.
#[derive(Component)]
pub struct MusicLevel(f32);
/// SH.fadeChan: the previous song, ramping out.
#[derive(Component)]
pub struct MusicFadeOut(f32);
impl Music {
    pub fn load(root: &std::path::Path) -> Self {
        Self {
            catalog: read_json(root.join("derived/scripts/music.json")),
            last: String::new(),
            title: String::new(),
            index: 0,
            match_id: String::new(),
        }
    }
}

#[derive(Deserialize)]
struct SourceSound {
    id: String,
    path: String,
}

fn source_sounds() -> &'static HashMap<String, String> {
    static SOUNDS: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
    SOUNDS.get_or_init(|| {
        #[derive(Deserialize)]
        struct Sounds {
            sounds: Vec<SourceSound>,
        }
        serde_json::from_str::<Sounds>(include_str!("../../../assets/derived/scripts/sounds.json"))
            .expect("original sound catalog")
            .sounds
            .into_iter()
            .map(|sound| (sound.id, sound.path))
            .collect()
    })
}

/// An absent position is a global SH.playSound call; positioned cues use
/// Game.playScreenSound's viewport check, not distance attenuation.
fn source_cue(event: &Event, world: &World) -> Option<(&'static str, Option<Point>)> {
    let position = |unit: usize| world.units.get(unit).map(|u| u.pos);
    match event {
        // NodePickup.getPickup: only the human hears a resource pickup.
        Event::Pickup { unit, kind, .. } if *unit == world.controlled_unit => Some((
            match kind {
                PickupKind::Health | PickupKind::HealthBig => "S_Heal",
                PickupKind::Armor | PickupKind::ArmorBig => "S_Equip",
                PickupKind::Ammo | PickupKind::AmmoBig => "S_Ammo",
            },
            None,
        )),
        // Unit.useKillstreak: preserve source IDs instead of assigning one
        // generic sound to all class abilities.
        Event::Skill { id, origin, .. } => {
            let sound = match id.as_str() {
                "firebeam" | "icebeam" | "dualtur" | "rockettur" => "S_Radar",
                "akimbo" | "aimbot" | "wallhack" | "mirror" | "element" => "S_Skill",
                "betsy" | "shuriken" => "S_Ammo",
                "heal" => "S_Heal",
                "armor" => "S_Equip",
                "rofboost" | "critboost" => "S_Powerup",
                "smoke" => "S_AcidHit",
                _ => return None,
            };
            let team_buff = world.config.mode.is_team()
                && matches!(id.as_str(), "heal" | "armor" | "rofboost" | "critboost");
            Some((sound, if team_buff { None } else { Some(*origin) }))
        }
        // NodeCtfFlag.capture plays these for both teams when on screen.
        Event::FlagTaken { unit, .. } => Some(("S_Equip", position(*unit))),
        Event::FlagCaptured { unit, .. } => Some(("S_Skill", position(*unit))),
        Event::Sound { id, pos } => Some((*id, *pos)),
        _ => None,
    }
}

/// Call once after World.step, alongside the existing shot/reload audio.
pub fn play_source_events(commands: &mut Commands, assets: &AssetServer, game: &Match) {
    for event in &game.world.events {
        let Some((id, position)) = source_cue(event, &game.world) else {
            continue;
        };
        if position.is_some_and(|p| {
            let x = p.x - game.camera.x;
            let y = p.y - game.camera.y;
            !(x > 0. && x < 800. && y > 0. && y < 600.)
        }) {
            continue;
        }
        play_source_sound(commands, assets, id);
    }
}

static MUSIC_GAIN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f80_0000);
static SOUND_GAIN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f80_0000);
/// Settings > Music volume, refreshed every frame by `fade`.
pub fn music_gain() -> f32 {
    f32::from_bits(MUSIC_GAIN.load(std::sync::atomic::Ordering::Relaxed))
}
/// Settings > Sound volume, applied to every effect when it starts.
pub fn sound_gain() -> f32 {
    f32::from_bits(SOUND_GAIN.load(std::sync::atomic::Ordering::Relaxed))
}
fn set_gains(settings: &profile::Settings) {
    use std::sync::atomic::Ordering::Relaxed;
    MUSIC_GAIN.store(
        profile::Settings::gain(settings.music_volume).to_bits(),
        Relaxed,
    );
    SOUND_GAIN.store(
        profile::Settings::gain(settings.sound_volume).to_bits(),
        Relaxed,
    );
}

/// Original SH.playSound cue. Caller applies the saved sound/mute preferences.
pub fn play_source_sound(commands: &mut Commands, assets: &AssetServer, id: &str) -> bool {
    spawn_source_sound(commands, assets, id).is_some()
}
pub fn spawn_source_sound(
    commands: &mut Commands,
    assets: &AssetServer,
    id: &str,
) -> Option<Entity> {
    let Some(path) = source_sounds().get(id) else {
        return None;
    };
    Some(
        commands
            .spawn((
                AudioPlayer::new(assets.load::<AudioSource>(path.clone())),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.4 * sound_gain())),
            ))
            .id(),
    )
}

#[cfg(test)]
mod source_audio_tests {
    use super::*;

    #[test]
    fn original_pickup_audio_only_plays_for_controlled_hero() {
        let (app, _) = crate::input_tests::fixture(Screen::Game);
        let world = &app.world().resource::<Match>().world;
        for (kind, sound) in [
            (PickupKind::Health, "S_Heal"),
            (PickupKind::HealthBig, "S_Heal"),
            (PickupKind::Armor, "S_Equip"),
            (PickupKind::ArmorBig, "S_Equip"),
            (PickupKind::Ammo, "S_Ammo"),
            (PickupKind::AmmoBig, "S_Ammo"),
        ] {
            assert_eq!(
                source_cue(
                    &Event::Pickup {
                        unit: world.controlled_unit,
                        pickup: 0,
                        kind
                    },
                    world
                ),
                Some((sound, None))
            );
            assert_eq!(
                source_cue(
                    &Event::Pickup {
                        unit: world.controlled_unit + 1,
                        pickup: 0,
                        kind
                    },
                    world
                ),
                None
            );
            assert!(source_sounds().contains_key(sound));
        }
    }

    #[test]
    fn smoke_sound_uses_departure_and_unknown_skills_stay_silent() {
        let (app, _) = crate::input_tests::fixture(Screen::Game);
        let world = &app.world().resource::<Match>().world;
        let origin = Point::new(123., 234.);
        let event = |id: &str| Event::Skill {
            unit: 0,
            id: id.into(),
            origin,
        };
        assert_eq!(
            source_cue(&event("smoke"), world),
            Some(("S_AcidHit", Some(origin)))
        );
        assert_eq!(source_cue(&event("unknown"), world), None);
        for id in ["S_Radar", "S_Skill", "S_Powerup", "S_AcidHit"] {
            assert!(source_sounds().contains_key(id));
        }
    }
}
pub fn update(
    mut commands: Commands,
    mut music: ResMut<Music>,
    mut game: ResMut<Match>,
    menu: Res<Frontend>,
    save: Res<SaveGame>,
    assets: Res<AssetServer>,
    keys: Res<ButtonInput<KeyCode>>,
    players: Query<(Entity, &MusicLevel), With<MusicPlayer>>,
    cinematic: Option<Res<cinematics::CinematicPlayer>>,
) {
    let cinematic_active = cinematic.is_some_and(|p| p.is_active());
    let playing = game.screen == Screen::Game;
    // Stats_Missions: challenges play M_French unless extra.song is set.
    let special = menu
        .selected_mission()
        .filter(|_| menu.campaign && menu.daily.is_none())
        .and_then(|m| {
            m.extra["song"]["source_identifier"]
                .as_str()
                .or((m.kind == "challenge").then_some("M_French"))
        })
        .map(str::to_string);
    let count = music.catalog.tracks.len();
    // Hud.as:197-205: a random songList entry per match.
    if playing && game.match_id != music.match_id {
        music.match_id = game.match_id.clone();
        let hash = game.match_id.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        });
        music.index = (hash % count as u64) as usize;
    }
    let step = std::mem::take(&mut game.song_step)
        + i32::from(keys.just_pressed(KeyCode::BracketRight))
        - i32::from(keys.just_pressed(KeyCode::BracketLeft));
    if playing && special.is_none() && step != 0 {
        music.index = (music.index as i32 + step).rem_euclid(count as i32) as usize;
    }
    let song = if playing {
        special
            .as_deref()
            .and_then(|id| music.catalog.special.iter().find(|s| s.id == id))
            .unwrap_or(&music.catalog.tracks[music.index % count])
    } else {
        &music.catalog.menu
    };
    let name = song.name.clone();
    let path = song.path.clone();
    // SH.playMusic returns early for the song already playing; mute and the
    // music setting only move the target volume (see `fade`).
    let key = format!("{cinematic_active}:{path}");
    if !cinematic_active {
        let title = (playing && special.is_none()).then(|| name.clone());
        if game.song_title != title {
            game.song_title = title;
        }
    }
    if key == music.last {
        return;
    }
    let instant = music.last.is_empty();
    music.last = key;
    // The previous channel becomes SH.fadeChan and ramps out.
    for (entity, level) in &players {
        commands
            .entity(entity)
            .remove::<MusicPlayer>()
            .insert(MusicFadeOut(level.0));
    }
    if cinematic_active {
        return;
    }
    music.title = name;
    let on = !game.muted && save.0.profile.settings.music;
    let level = if instant && on { MAX_VOLUME } else { 0. };
    commands.spawn((
        AudioPlayer::new(assets.load(path)),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(level * music_gain())),
        MusicPlayer,
        MusicLevel(level),
    ));
}

/// SH.EnterFrame at 30 fps: the new song eases toward maxVolume (+0.05 /
/// -0.025 per frame), the old one drops 0.025 per frame and then stops.
pub fn fade(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Match>,
    save: Res<SaveGame>,
    mut carry: Local<f32>,
    mut players: Query<(&mut MusicLevel, Option<&mut AudioSink>), With<MusicPlayer>>,
    mut fading: Query<(Entity, &mut MusicFadeOut, Option<&mut AudioSink>), Without<MusicPlayer>>,
) {
    set_gains(&save.0.profile.settings);
    let gain = music_gain();
    *carry += time.delta_secs() * 30.;
    let steps = carry.floor() as u32;
    *carry -= steps as f32;
    let on = !game.muted && save.0.profile.settings.music;
    for (mut level, sink) in &mut players {
        for _ in 0..steps {
            if on {
                if level.0 < MAX_VOLUME + 0.05 {
                    level.0 += 0.05;
                }
                if level.0 > MAX_VOLUME - 0.025 {
                    level.0 -= 0.025;
                }
            } else {
                level.0 = (level.0 - 0.025).max(0.);
            }
        }
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(level.0 * gain));
        }
    }
    for (entity, mut level, sink) in &mut fading {
        level.0 -= 0.025 * steps as f32;
        if level.0 <= 0. {
            commands.entity(entity).despawn();
        } else if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(level.0 * gain));
        }
    }
}
