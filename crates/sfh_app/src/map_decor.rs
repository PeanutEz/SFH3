//! Live arena scenery: the children of the Arena clip that `Arena.Init` leaves
//! on the display list instead of drawing into the static map bitmap
//! (Arena.as:650-656) — the reactor's sparks in Factory, water, waterfalls,
//! lava, swinging lamps and the props that stand in front of the units.
use super::*;

/// Depths around the map picture (-10), the units (9-17.2) and the BitScreen
/// effects (20+), in the order of the Arena display list.
const BACK_Z: f32 = -11.;
const BEHIND_Z: f32 = -9.;
const FRONT_Z: f32 = 19.8;

#[derive(Deserialize)]
struct Catalog {
    maps: Vec<MapScenery>,
}
#[derive(Deserialize)]
struct MapScenery {
    id: String,
    decor: Vec<Decor>,
}
#[derive(Clone, Deserialize)]
struct Decor {
    layer: Layer,
    image: String,
    width: u32,
    height: u32,
    density: u32,
    columns: u32,
    rows: u32,
    /// Sheet cell shown on each timeline frame.
    sequence: Vec<usize>,
    fps: f32,
    /// First frame of the repeating part (LampSwing jumps past its frame 1).
    loop_from: usize,
    random_start: bool,
    /// Top left corners in map coordinates.
    places: Vec<[f32; 2]>,
}
#[derive(Clone, Copy, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
enum Layer {
    Back,
    Behind,
    Front,
}
impl Decor {
    /// Sheet cell `elapsed` seconds after the clip appeared on frame `start`.
    fn cell(&self, elapsed: f64, start: usize) -> usize {
        let frame = start + (elapsed * self.fps as f64) as usize;
        let count = self.sequence.len();
        let frame = if frame < count {
            frame
        } else {
            self.loop_from + (frame - self.loop_from) % (count - self.loop_from).max(1)
        };
        self.sequence.get(frame).copied().unwrap_or(0)
    }
    fn depth(&self, order: usize) -> f32 {
        let base = match self.layer {
            Layer::Back => BACK_Z,
            Layer::Behind => BEHIND_Z,
            Layer::Front => FRONT_Z,
        };
        base + order as f32 * 0.001
    }
}

#[derive(Resource)]
pub struct Scenery {
    maps: HashMap<String, Vec<Decor>>,
    /// Map whose clips are spawned, and when they appeared.
    shown: Option<String>,
    since: f64,
}
impl Scenery {
    pub fn load(root: &std::path::Path) -> Self {
        let catalog: Catalog = read_json(root.join("derived/scripts/map_decor.json"));
        Self {
            maps: catalog.maps.into_iter().map(|m| (m.id, m.decor)).collect(),
            shown: None,
            since: 0.,
        }
    }
}

/// One placed clip: which decor of the map, where, and its first frame.
#[derive(Component)]
pub struct DecorArt {
    decor: usize,
    centre: [f32; 2],
    start: usize,
    z: f32,
}

/// Flash clips keep playing while the match is paused, so this follows the
/// wall clock and not the simulation.
pub fn present(
    mut commands: Commands,
    mut scenery: ResMut<Scenery>,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    game: Res<Match>,
    content: Res<Content>,
    time: Res<Time>,
    mut art: Query<(Entity, &DecorArt, &mut Sprite, &mut Transform)>,
) {
    let map = &content.map.id;
    if scenery.shown.as_ref() != Some(map) {
        for (entity, ..) in &art {
            commands.entity(entity).despawn();
        }
        scenery.shown = Some(map.clone());
        scenery.since = time.elapsed_secs_f64();
        let decor = scenery.maps.get(map).map_or(&[][..], Vec::as_slice);
        let mut seed = 0x9e37_79b9_u32;
        for (index, item) in decor.iter().enumerate() {
            let image = assets.load(item.image.clone());
            let layout = layouts.add(TextureAtlasLayout::from_grid(
                UVec2::new(item.width, item.height) * item.density,
                item.columns,
                item.rows,
                None,
                None,
            ));
            for place in &item.places {
                let start = if item.random_start {
                    // xorshift: only the starting pose differs between clips.
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    seed as usize % item.sequence.len().max(1)
                } else {
                    0
                };
                let mut sprite = Sprite::from_atlas_image(
                    image.clone(),
                    TextureAtlas {
                        layout: layout.clone(),
                        index: item.cell(0., start),
                    },
                );
                sprite.custom_size = Some(Vec2::new(item.width as f32, item.height as f32));
                let art = DecorArt {
                    decor: index,
                    centre: [
                        place[0] + item.width as f32 * 0.5,
                        place[1] + item.height as f32 * 0.5,
                    ],
                    start,
                    z: item.depth(index),
                };
                let transform = placed(&art, game.camera);
                commands.spawn((sprite, transform, art));
            }
        }
        return;
    }
    let elapsed = time.elapsed_secs_f64() - scenery.since;
    let Some(decor) = scenery.maps.get(map) else {
        return;
    };
    for (_, art, mut sprite, mut transform) in &mut art {
        *transform = placed(art, game.camera);
        let cell = decor[art.decor].cell(elapsed, art.start);
        // Only touch the sprite when its picture changes.
        if sprite
            .texture_atlas
            .as_ref()
            .is_some_and(|a| a.index != cell)
            && let Some(atlas) = &mut sprite.texture_atlas
        {
            atlas.index = cell;
        }
    }
}
fn placed(art: &DecorArt, camera: Point) -> Transform {
    xy(
        art.centre[0] - camera.x as f32,
        art.centre[1] - camera.y as f32,
        art.z,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
    }
    #[test]
    fn every_map_has_its_live_scenery_and_the_sheets_match() {
        let scenery = Scenery::load(&root());
        assert_eq!(scenery.maps.len(), 13);
        for (map, decor) in &scenery.maps {
            assert!(!decor.is_empty(), "{map}");
            for item in decor {
                let size = image::image_dimensions(root().join(&item.image)).unwrap();
                assert_eq!(
                    size,
                    (
                        item.width * item.density * item.columns,
                        item.height * item.density * item.rows
                    ),
                    "{}",
                    item.image
                );
                // wgpu's default texture limit.
                assert!(size.0 <= 8192 && size.1 <= 8192, "{}", item.image);
                let cells = (item.columns * item.rows) as usize;
                assert!(item.sequence.iter().all(|cell| *cell < cells));
                assert!(item.loop_from < item.sequence.len());
                assert!(!item.places.is_empty());
            }
        }
    }
    #[test]
    fn factory_reactor_sparks_play_their_six_source_frames() {
        let scenery = Scenery::load(&root());
        let sparks = scenery.maps["factory"]
            .iter()
            .find(|d| d.layer == Layer::Behind)
            .unwrap();
        assert_eq!(sparks.sequence.len(), 6);
        let shown: Vec<_> = (0..12)
            .map(|frame| sparks.cell((frame as f64 + 0.5) / 30., 0))
            .collect();
        assert_eq!(shown[..6], sparks.sequence[..]);
        assert_eq!(shown[..6], shown[6..]);
    }
    #[test]
    fn lamps_start_anywhere_and_loop_past_their_first_frame() {
        let scenery = Scenery::load(&root());
        let lamp = &scenery.maps["canyon"][0];
        assert!(lamp.random_start);
        assert_eq!((lamp.loop_from, lamp.places.len()), (1, 9));
        let count = lamp.sequence.len();
        let at = |frame: usize| lamp.cell((frame as f64 + 0.5) / 30., 0);
        assert_eq!(at(count), lamp.sequence[1]);
        assert_eq!(at(count + 5), at(6));
    }
}
