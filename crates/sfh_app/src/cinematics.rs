//! Original Cutscene.as presentation and CreditsMC_86 display-list playback.
//! The source movie runs at 30Hz independently of the gameplay fixed timestep.
use super::*;

#[derive(Deserialize, Clone)]
struct Art {
    image: String,
    bounds: [f32; 4],
}
#[derive(Deserialize)]
struct Scene {
    frame: usize,
    #[serde(flatten)]
    art: Art,
    words: Art,
    camera_start: [f32; 6],
    camera_end: [f32; 6],
    duration: u32,
    fade_at: u32,
    fade_speed: f32,
    intro_speed: f32,
    #[serde(default)]
    layers: Vec<ScenePlacement>,
}
#[derive(Deserialize)]
struct ScenePlacement {
    piece: Option<usize>,
    timeline: Option<usize>,
    matrix: [f32; 6],
    depth: u32,
    color: SourceColor,
}
#[derive(Deserialize)]
struct SceneTimeline {
    behavior: String,
    frames: Vec<Vec<CreditPlacement>>,
}
struct AnimationState {
    frame: usize,
    rotation: f32,
}
#[derive(Deserialize)]
struct CreditPlacement {
    piece: usize,
    matrix: [f32; 6],
    depth: u32,
    color: SourceColor,
}
#[derive(Deserialize)]
struct SourceColor {
    mult: [f32; 4],
    add: [f32; 4],
}
#[derive(Deserialize)]
struct Credits {
    pieces: Vec<Art>,
    frames: Vec<Vec<CreditPlacement>>,
    offset: [f32; 2],
    stop_frame: usize,
}
#[derive(Deserialize)]
struct Catalog {
    scenes: Vec<Scene>,
    top: Art,
    skip: Art,
    credits: Credits,
    scene_pieces: Vec<Art>,
    scene_timelines: HashMap<usize, SceneTimeline>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CinematicCompletion {
    Intro,
    Ending,
    Credits,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Intro,
    Ending,
    Credits,
}

/// Overlay state; existing menu/game input must yield while `is_active()`.
#[derive(Resource)]
pub struct CinematicPlayer {
    catalog: Catalog,
    phase: Phase,
    frame: usize,
    timer: u32,
    ticks: u32,
    fractional_ticks: f64,
    fade: f32,
    camera: [f32; 4],
    music: &'static str,
    music_offset_ms: u64,
    completion: Option<CinematicCompletion>,
    sound: Option<&'static str>,
    animations: Vec<AnimationState>,
    random: u64,
}
impl Default for CinematicPlayer {
    fn default() -> Self {
        Self {
            catalog: serde_json::from_str(include_str!(
                "../../../assets/derived/scripts/cinematics.json"
            ))
            .expect("original cinematic catalog"),
            phase: Phase::Idle,
            frame: 1,
            timer: 0,
            ticks: 0,
            fractional_ticks: 0.,
            fade: 1.,
            camera: [400., 250., 1., 1.],
            music: "M_Epic",
            music_offset_ms: 0,
            completion: None,
            sound: None,
            animations: Vec::new(),
            // Source Math.random has no recorded seed. Native captures stay
            // reproducible while preserving uniform phase/rotation choices.
            random: 0x5346_4833_3881,
        }
    }
}
impl CinematicPlayer {
    pub fn is_active(&self) -> bool {
        self.phase != Phase::Idle
    }
    pub fn play_intro(&mut self) {
        self.begin(Phase::Intro, 1);
    }
    pub fn play_ending(&mut self) {
        self.begin(Phase::Ending, 11);
    }
    pub fn play_credits(&mut self) {
        self.begin(Phase::Credits, 1);
        self.fade = 0.;
    }
    pub fn take_completion(&mut self) -> Option<CinematicCompletion> {
        self.completion.take()
    }
    pub fn music_cue(&self) -> Option<(&'static str, u64)> {
        self.is_active()
            .then_some((self.music, self.music_offset_ms))
    }
    pub fn can_skip(&self) -> bool {
        self.ticks >= 45
    }
    pub fn skip(&mut self) -> bool {
        if !self.is_active() || !self.can_skip() {
            return false;
        }
        self.finish();
        true
    }
    fn begin(&mut self, phase: Phase, frame: usize) {
        self.phase = phase;
        self.ticks = 0;
        self.fractional_ticks = 0.;
        self.fade = 1.;
        self.completion = None;
        self.music = "M_Epic";
        self.music_offset_ms = 0;
        self.sound = None;
        self.set_frame(frame);
    }
    fn finish(&mut self) {
        self.completion = Some(match self.phase {
            Phase::Intro => CinematicCompletion::Intro,
            Phase::Ending => CinematicCompletion::Ending,
            Phase::Credits => CinematicCompletion::Credits,
            Phase::Idle => return,
        });
        self.phase = Phase::Idle;
    }
    fn set_frame(&mut self, frame: usize) {
        self.frame = frame;
        self.timer = 0;
        if self.phase == Phase::Credits {
            return;
        }
        let scene = &self.catalog.scenes[frame - 1];
        debug_assert_eq!(scene.frame, frame);
        let start = scene.camera_start;
        self.camera = [800. - start[4], 500. - start[5], start[0], start[3]];
        self.animations = scene
            .layers
            .iter()
            .map(|layer| {
                if layer.timeline == Some(3881) {
                    // BloodSpurt.frame1 jumps to a random frame, rerolling frame1;
                    // frame2 chooses a fresh rotation, then frames2..10 loop.
                    let frame = loop {
                        let frame = 1 + (random_unit(&mut self.random) * 11.) as usize;
                        if frame != 1 {
                            break frame;
                        }
                    };
                    AnimationState {
                        frame: if frame == 11 { 2 } else { frame },
                        rotation: if frame == 2 || frame == 11 {
                            random_unit(&mut self.random) * std::f32::consts::TAU
                        } else {
                            0.
                        },
                    }
                } else {
                    AnimationState {
                        frame: 1,
                        rotation: 0.,
                    }
                }
            })
            .collect();
        if scene
            .layers
            .iter()
            .any(|layer| layer.timeline == Some(3886))
        {
            self.sound = Some("S_Vulcan");
        }
        // CutsceneBg.as addFrameScript callbacks (one-based frames).
        match frame {
            7 => {
                self.music = "M_Menu";
                self.music_offset_ms = 0;
            }
            13 => {
                self.music = "M_Speed";
                self.music_offset_ms = 19_000;
            }
            17 => {
                self.music = "M_Mute";
                self.music_offset_ms = 0;
            }
            18 => self.sound = Some("S_Radar"),
            19 => self.sound = Some("S_Twist"),
            _ => {}
        }
    }
    fn tick(&mut self) {
        if !self.is_active() {
            return;
        }
        self.ticks = self.ticks.saturating_add(1);
        if self.phase == Phase::Credits {
            if self.frame < self.catalog.credits.stop_frame {
                self.frame += 1;
            }
            if self.frame == 21 && self.timer == 0 {
                self.sound = Some("S_Powerup");
                self.music = "M_Rush";
                self.music_offset_ms = 16_400;
                self.timer = 1;
            }
            return;
        }
        let scene = &self.catalog.scenes[self.frame - 1];
        for (layer, state) in scene.layers.iter().zip(&mut self.animations) {
            let Some(id) = layer.timeline else { continue };
            let timeline = &self.catalog.scene_timelines[&id];
            state.frame += 1;
            if timeline.behavior == "blood" {
                if state.frame >= 11 {
                    state.frame = 2;
                }
                if state.frame == 2 {
                    state.rotation = random_unit(&mut self.random) * std::f32::consts::TAU;
                }
            } else if state.frame > timeline.frames.len() {
                state.frame = if timeline.behavior == "stop" {
                    timeline.frames.len()
                } else {
                    1
                };
            }
            if id == 3875 && state.frame == 20 {
                self.sound = Some("S_Deploy");
            }
            if id == 3886 && matches!(state.frame, 1 | 4 | 7) {
                self.sound = Some("S_Vulcan");
            }
        }
        let end = scene.camera_end;
        let target = [800. - end[4], 500. - end[5], end[0], end[3]];
        for (camera, target) in self.camera.iter_mut().zip(target) {
            *camera += (target - *camera) * 0.01;
        }
        self.timer += 1;
        if self.timer > scene.fade_at {
            self.fade += (1. - self.fade) * scene.fade_speed;
        } else {
            self.fade += (0. - self.fade) * scene.intro_speed;
        }
        // Strict > is intentional: the original frame lasts duration+1 ticks.
        if self.timer > scene.duration {
            if self.phase == Phase::Intro && self.frame == 10 {
                self.finish();
            } else if self.phase == Phase::Ending && self.frame == 19 {
                self.phase = Phase::Credits;
                self.frame = 1;
                self.timer = 0;
                self.fade = 0.;
            } else {
                self.set_frame(self.frame + 1);
            }
        }
    }
}

fn random_unit(state: &mut u64) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 40) as f32 / 16_777_216.
}

pub struct CinematicsPlugin;
impl Plugin for CinematicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CinematicPlayer>()
            .add_systems(Startup, setup)
            .add_systems(
                PreUpdate,
                (stream_assets, advance)
                    .chain()
                    .before(crate::collect_input),
            )
            .add_systems(
                PostUpdate,
                (render, audio)
                    .chain()
                    .after(bevy::transform::TransformSystems::Propagate)
                    .before(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
            );
    }
}
#[derive(Resource)]
struct CinematicAssets {
    scenes: Vec<Handle<Image>>,
    words: Vec<Handle<Image>>,
    top: Handle<Image>,
    skip: Handle<Image>,
    credits: Vec<Handle<Image>>,
    scene_pieces: Vec<Handle<Image>>,
    music_key: Option<(&'static str, u64, bool)>,
}
#[derive(Component)]
struct CinematicArt(usize);
#[derive(Component)]
struct CinematicMusic;
const LAYERS: usize = 40;
/// About 240 MB of scene art stays loaded only while a cinematic plays.
fn stream_assets(
    mut commands: Commands,
    assets: Res<AssetServer>,
    player: Res<CinematicPlayer>,
    loaded: Option<Res<CinematicAssets>>,
) {
    if !player.is_active() {
        // `audio` clears the key once it has stopped the soundtrack.
        if loaded.is_some_and(|art| art.music_key.is_none()) {
            commands.remove_resource::<CinematicAssets>();
        }
        return;
    }
    if loaded.is_some() {
        return;
    }
    let load = |art: &Art| crate::asset_reader::display_texture(&assets, art.image.clone());
    commands.insert_resource(CinematicAssets {
        scenes: player.catalog.scenes.iter().map(|s| load(&s.art)).collect(),
        words: player
            .catalog
            .scenes
            .iter()
            .map(|s| load(&s.words))
            .collect(),
        top: load(&player.catalog.top),
        skip: load(&player.catalog.skip),
        credits: player.catalog.credits.pieces.iter().map(load).collect(),
        scene_pieces: player.catalog.scene_pieces.iter().map(load).collect(),
        music_key: None,
    });
}
fn setup(mut commands: Commands) {
    for index in 0..LAYERS {
        commands.spawn((
            Sprite::default(),
            Transform::default(),
            Visibility::Hidden,
            CinematicArt(index),
        ));
    }
}
fn advance(
    mut player: ResMut<CinematicPlayer>,
    time: Res<Time>,
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    handles: Option<Res<CinematicAssets>>,
    assets: Res<AssetServer>,
) {
    if !player.is_active() {
        return;
    }
    let Some(handles) = handles else { return };
    // Hold the source timeline while asynchronous source textures load.
    if handles
        .scenes
        .iter()
        .chain(&handles.words)
        .chain(&handles.credits)
        .chain(&handles.scene_pieces)
        .chain([&handles.top, &handles.skip])
        .any(|h| !assets.is_loaded_with_dependencies(h))
    {
        return;
    }
    if buttons.just_pressed(MouseButton::Left)
        && let Some(cursor) = window.cursor_position()
    {
        let scale = (window.width() / 800.).min(window.height() / 600.);
        let offset = Vec2::new(
            (window.width() - 800. * scale) * 0.5,
            (window.height() - 600. * scale) * 0.5,
        );
        let pointer = (cursor - offset) / scale;
        let bounds = player.catalog.skip.bounds;
        if pointer.x >= bounds[0]
            && pointer.x <= bounds[0] + bounds[2]
            && pointer.y >= bounds[1]
            && pointer.y <= bounds[1] + bounds[3]
        {
            player.skip();
        }
    }
    player.fractional_ticks += time.delta_secs_f64() * 30.;
    while player.fractional_ticks >= 1. {
        player.fractional_ticks -= 1.;
        player.tick();
    }
}

struct Layer {
    image: Handle<Image>,
    bounds: [f32; 4],
    color: Color,
    matrix: [f32; 6],
}
const IDENTITY: [f32; 6] = [1., 0., 0., 1., 0., 0.];
fn compose(a: [f32; 6], b: [f32; 6]) -> [f32; 6] {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}
fn source_alpha(color: &SourceColor) -> f32 {
    (color.mult[3] + color.add[3] / 255.).clamp(0., 1.)
}
fn layer_transform(layer: &Layer, z: f32) -> GlobalTransform {
    let [x, y, width, height] = layer.bounds;
    let m = layer.matrix;
    let center = Vec2::new(x + width * 0.5, y + height * 0.5);
    let screen_x = m[0] * center.x + m[2] * center.y + m[4];
    let screen_y = m[1] * center.x + m[3] * center.y + m[5];
    // Source sprites can contain shear after a rotated blood effect is scaled
    // by its parent. GlobalTransform retains that full affine matrix, unlike
    // a rotation/scale decomposition of Transform.
    GlobalTransform::from(Mat4::from_cols(
        Vec4::new(m[0], -m[1], 0., 0.),
        Vec4::new(-m[2], m[3], 0., 0.),
        Vec4::new(0., 0., 1., 0.),
        Vec4::new(screen_x - 400., 300. - screen_y, z, 1.),
    ))
}
fn render(
    player: Res<CinematicPlayer>,
    assets: Option<Res<CinematicAssets>>,
    mut sprites: Query<(
        &CinematicArt,
        &mut Sprite,
        &mut GlobalTransform,
        &mut Visibility,
    )>,
) {
    let Some(assets) = assets else { return };
    let mut layers = Vec::<Layer>::new();
    let white = Color::WHITE;
    let solid = |bounds, color| Layer {
        image: Handle::default(),
        bounds,
        color,
        matrix: IDENTITY,
    };
    if player.is_active() {
        layers.push(solid([0., 0., 800., 600.], Color::BLACK));
        if player.phase == Phase::Credits {
            let credits = &player.catalog.credits;
            for placement in &credits.frames[player.frame - 1] {
                let piece = &credits.pieces[placement.piece];
                let m = placement.matrix;
                // Corpus matrices are axis-aligned; keep authored scale and
                // translation rather than replacing the scroll with a speed.
                debug_assert_eq!([m[1], m[2]], [0., 0.]);
                let b = piece.bounds;
                let alpha = source_alpha(&placement.color);
                let _source_depth = placement.depth;
                layers.push(Layer {
                    image: assets.credits[placement.piece].clone(),
                    bounds: [
                        credits.offset[0] + m[4] + b[0] * m[0],
                        credits.offset[1] + m[5] + b[1] * m[3],
                        b[2] * m[0],
                        b[3] * m[3],
                    ],
                    color: white.with_alpha(alpha),
                    matrix: IDENTITY,
                });
            }
        } else {
            let c = player.camera;
            let scene = &player.catalog.scenes[player.frame - 1];
            let camera = [c[2], 0., 0., c[3], c[0] - 400. * c[2], c[1] - 250. * c[3]];
            if scene.layers.is_empty() {
                layers.push(Layer {
                    image: assets.scenes[player.frame - 1].clone(),
                    bounds: [0., 0., 800., 500.],
                    color: white,
                    matrix: camera,
                });
            } else {
                for (outer, state) in scene.layers.iter().zip(&player.animations) {
                    let _source_depth = outer.depth;
                    let outer_matrix = compose(camera, outer.matrix);
                    if let Some(piece) = outer.piece {
                        layers.push(Layer {
                            image: assets.scene_pieces[piece].clone(),
                            bounds: player.catalog.scene_pieces[piece].bounds,
                            color: white.with_alpha(source_alpha(&outer.color)),
                            matrix: outer_matrix,
                        });
                    } else if let Some(id) = outer.timeline {
                        let timeline = &player.catalog.scene_timelines[&id];
                        let (sin, cos) = state.rotation.sin_cos();
                        let animated_matrix = compose(outer_matrix, [cos, sin, -sin, cos, 0., 0.]);
                        for child in &timeline.frames[state.frame - 1] {
                            layers.push(Layer {
                                image: assets.scene_pieces[child.piece].clone(),
                                bounds: player.catalog.scene_pieces[child.piece].bounds,
                                color: white.with_alpha(
                                    source_alpha(&outer.color) * source_alpha(&child.color),
                                ),
                                matrix: compose(animated_matrix, child.matrix),
                            });
                        }
                    }
                }
            }
            layers.push(Layer {
                image: assets.top.clone(),
                bounds: [0., 0., 800., 600.],
                color: white,
                matrix: IDENTITY,
            });
            layers.push(Layer {
                image: assets.words[player.frame - 1].clone(),
                bounds: player.catalog.scenes[player.frame - 1].words.bounds,
                color: white,
                matrix: IDENTITY,
            });
            layers.push(solid(
                [0., 0., 800., 600.],
                Color::BLACK.with_alpha(player.fade),
            ));
        }
        if player.can_skip() {
            layers.push(Layer {
                image: assets.skip.clone(),
                bounds: player.catalog.skip.bounds,
                color: white,
                matrix: IDENTITY,
            });
        }
    }
    debug_assert!(layers.len() <= LAYERS);
    for (slot, mut sprite, mut transform, mut visible) in &mut sprites {
        let Some(layer) = layers.get(slot.0) else {
            *visible = Visibility::Hidden;
            // A hidden sprite must not keep a scene texture in memory.
            sprite.image = Handle::default();
            continue;
        };
        let [_, _, width, height] = layer.bounds;
        sprite.image = layer.image.clone();
        sprite.custom_size = Some(Vec2::new(width, height));
        sprite.color = layer.color;
        *transform = layer_transform(layer, 900. + slot.0 as f32 * 0.1);
        *visible = Visibility::Visible;
    }
}
fn audio(
    mut commands: Commands,
    mut player: ResMut<CinematicPlayer>,
    handles: Option<ResMut<CinematicAssets>>,
    assets: Res<AssetServer>,
    game: Res<Match>,
    save: Res<SaveGame>,
    players: Query<Entity, With<CinematicMusic>>,
) {
    if let Some(sound) = player.sound.take() {
        if !game.muted && save.0.profile.settings.sound {
            music::play_source_sound(&mut commands, &assets, sound);
        }
    }
    let Some(mut handles) = handles else { return };
    let next = player
        .music_cue()
        .map(|(id, offset)| (id, offset, game.muted || !save.0.profile.settings.music));
    if next == handles.music_key {
        return;
    }
    handles.music_key = next;
    for entity in &players {
        commands.entity(entity).despawn();
    }
    let Some((id, offset, muted)) = next else {
        return;
    };
    #[derive(Deserialize)]
    struct Song {
        id: String,
        path: String,
    }
    #[derive(Deserialize)]
    struct Songs {
        menu: Song,
        tracks: Vec<Song>,
        special: Vec<Song>,
    }
    let songs: Songs =
        serde_json::from_str(include_str!("../../../assets/derived/scripts/music.json"))
            .expect("source music");
    if let Some(song) = std::iter::once(songs.menu)
        .chain(songs.tracks)
        .chain(songs.special)
        .find(|s| s.id == id)
    {
        commands.spawn((
            AudioPlayer::new(assets.load(song.path)),
            PlaybackSettings::LOOP
                .with_volume(Volume::Linear(if muted {
                    0.
                } else {
                    0.22 * crate::music::music_gain()
                }))
                .with_start_position(std::time::Duration::from_millis(offset)),
            CinematicMusic,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_child_timelines_loop_stop_randomize_and_play_source_cues() {
        let mut player = CinematicPlayer::default();
        player.play_ending();
        for _ in 0..163 {
            player.tick();
        }
        let scanner = player.catalog.scenes[10]
            .layers
            .iter()
            .position(|layer| layer.timeline == Some(3869))
            .unwrap();
        assert_eq!(player.animations[scanner].frame, 1);
        player.set_frame(13);
        player.sound = None;
        for _ in 0..19 {
            player.tick();
        }
        assert_eq!(player.sound.take(), Some("S_Deploy"));
        for _ in 0..100 {
            player.tick();
        }
        let turret = player.catalog.scenes[12]
            .layers
            .iter()
            .position(|layer| layer.timeline == Some(3875))
            .unwrap();
        assert_eq!(player.animations[turret].frame, 37);
        assert_eq!(player.sound.take(), None);
        player.set_frame(14);
        assert_eq!(player.sound.take(), Some("S_Vulcan"));
        let blood = player.catalog.scenes[13]
            .layers
            .iter()
            .enumerate()
            .filter_map(|(i, layer)| (layer.timeline == Some(3881)).then_some(i))
            .collect::<Vec<_>>();
        assert_eq!(blood.len(), 13);
        assert!(
            blood
                .iter()
                .any(|i| player.animations[*i].frame != player.animations[blood[0]].frame)
        );
        for _ in 0..3 {
            player.tick();
        }
        assert_eq!(player.sound.take(), Some("S_Vulcan"));
        for _ in 0..40 {
            player.tick();
            for i in &blood {
                assert!((2..=10).contains(&player.animations[*i].frame));
            }
        }
        assert!(blood.iter().all(|i| player.animations[*i].rotation > 0.));
    }
    #[test]
    fn sprite_affine_matrix_preserves_rotated_nonuniform_parent_geometry() {
        let (sin, cos) = 0.7_f32.sin_cos();
        let m = compose(
            [0.66, 0., 0., 0.82, 205., 280.],
            [cos, sin, -sin, cos, 0., 0.],
        );
        let layer = Layer {
            image: Handle::default(),
            bounds: [-49., -44., 98., 88.],
            color: Color::WHITE,
            matrix: m,
        };
        let actual = layer_transform(&layer, 900.).transform_point(Vec3::new(49., 44., 0.));
        let source = Vec2::new(49., -44.);
        assert!((actual.x - (m[0] * source.x + m[2] * source.y + m[4] - 400.)).abs() < 0.001);
        assert!((actual.y - (300. - m[1] * source.x - m[3] * source.y - m[5])).abs() < 0.001);
        assert_eq!(actual.z, 900.);
    }
    #[test]
    fn source_skip_gate_and_completion_are_consumed_once() {
        let mut player = CinematicPlayer::default();
        player.play_intro();
        for _ in 0..44 {
            player.tick();
        }
        assert!(!player.skip());
        player.tick();
        assert!(player.skip());
        assert_eq!(player.take_completion(), Some(CinematicCompletion::Intro));
        assert_eq!(player.take_completion(), None);
        assert!(!player.is_active());
    }
    #[test]
    fn source_strict_duration_camera_and_flags_are_retained() {
        let mut player = CinematicPlayer::default();
        player.play_intro();
        let initial = player.camera;
        let target = player.catalog.scenes[0].camera_end;
        player.tick();
        assert!(
            (player.camera[0] - (initial[0] + (800. - target[4] - initial[0]) * 0.01)).abs()
                < 0.001
        );
        for _ in 1..150 {
            player.tick();
        }
        assert_eq!(player.frame, 1);
        player.tick();
        assert_eq!(player.frame, 2);
        assert_eq!(player.catalog.scenes[5].duration, 290);
        assert_eq!(player.catalog.scenes[5].fade_at, 230);
        assert_eq!(player.catalog.scenes[13].duration, 70);
    }
    #[test]
    fn ending_callbacks_and_complete_credits_scroll_hold_final_frame() {
        let mut player = CinematicPlayer::default();
        player.play_ending();
        player.set_frame(13);
        assert_eq!(player.music_cue(), Some(("M_Speed", 19_000)));
        player.set_frame(18);
        assert_eq!(player.sound.take(), Some("S_Radar"));
        player.set_frame(19);
        assert_eq!(player.sound.take(), Some("S_Twist"));
        for _ in 0..211 {
            player.tick();
        }
        assert_eq!(player.phase, Phase::Credits);
        for _ in 0..20 {
            player.tick();
        }
        assert_eq!(player.music_cue(), Some(("M_Rush", 16_400)));
        assert_eq!(player.sound.take(), Some("S_Powerup"));
        for _ in 0..2000 {
            player.tick();
        }
        assert_eq!(player.frame, 1821);
        assert!(player.is_active());
        assert!(player.skip());
        assert_eq!(player.take_completion(), Some(CinematicCompletion::Credits));
    }
}
