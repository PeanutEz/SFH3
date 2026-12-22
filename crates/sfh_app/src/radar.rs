//! Radar.as: a player-centered wall bitmap and independently clipped BH dots.
use super::*;
use bevy::{
    asset::RenderAssetUsages,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const WIDTH: usize = 160;
const HEIGHT: usize = 125;
const CANVAS_Y: f64 = -1.;

#[derive(Deserialize)]
struct TextureDef {
    texture: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    visual: String,
}
#[derive(Deserialize)]
struct Catalog {
    backing: String,
    clip: String,
    glyphs: Vec<TextureDef>,
    maps: Vec<TextureDef>,
}
struct Pixels {
    width: usize,
    height: usize,
    data: Vec<u8>,
}
impl Pixels {
    fn load(root: &std::path::Path, path: &str) -> Self {
        let image = ::image::open(root.join(path))
            .expect("source radar PNG")
            .into_rgba8();
        Self {
            width: image.width() as usize,
            height: image.height() as usize,
            data: image.into_raw(),
        }
    }
    fn pixel(&self, x: i32, y: i32) -> [u8; 4] {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return [0; 4];
        }
        let start = (y as usize * self.width + x as usize) * 4;
        self.data[start..start + 4].try_into().unwrap()
    }
}
#[derive(Resource)]
pub struct RadarArt {
    backing: Pixels,
    clip: Pixels,
    glyphs: HashMap<String, Pixels>,
    maps: HashMap<String, Pixels>,
    framebuffer: Handle<Image>,
}
#[derive(Component)]
pub struct RadarNode;

pub fn setup(mut commands: Commands, options: Res<Options>, mut images: ResMut<Assets<Image>>) {
    let root = &options.asset_root;
    let catalog: Catalog = read_json(root.join("derived/scripts/radar.json"));
    let backing = Pixels::load(root, &catalog.backing);
    let clip = Pixels::load(root, &catalog.clip);
    assert_eq!((backing.width, backing.height), (WIDTH, HEIGHT));
    assert_eq!((clip.width, clip.height), (WIDTH, HEIGHT));
    let mut image = Image::new_fill(
        Extent3d {
            width: WIDTH as u32,
            height: HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    commands.insert_resource(RadarArt {
        backing,
        clip,
        glyphs: catalog
            .glyphs
            .into_iter()
            .map(|d| (d.id, Pixels::load(root, &d.texture)))
            .collect(),
        maps: catalog
            .maps
            .into_iter()
            .map(|d| (d.visual, Pixels::load(root, &d.texture)))
            .collect(),
        framebuffer: images.add(image),
    });
}

fn relative(point: Point, player: Point) -> (f64, f64) {
    (
        (point.x - player.x) * 0.1 + 80.,
        (point.y - player.y) * 0.1 + 60.,
    )
}
fn glyph_origin(
    point: Point,
    player: Point,
    width: usize,
    height: usize,
    objective: bool,
) -> (i32, i32) {
    let (x, y) = relative(point, player);
    // copyPixels converts its destination Point to integer bitmap coordinates.
    (
        (x + 2. - width as f64 / 2.).trunc() as i32,
        (y - if objective { 3. } else { 4. } - height as f64 / 2.).trunc() as i32,
    )
}
fn terrain_sample(x: usize, y: usize, player: Point) -> (i32, i32) {
    // bmp is inside radarcont (+1.75,-0.05); no normalization by wall bounds.
    (
        ((x as f64 + 0.5) - (81.75 - player.x * 0.1)).floor() as i32,
        (((y as f64 + CANVAS_Y + 0.5) - (59.95 - player.y * 0.1)).floor()) as i32,
    )
}
fn over(destination: &mut [u8], source: [u8; 4]) {
    let alpha = source[3] as f32 / 255.;
    if alpha == 0. {
        return;
    }
    let old_alpha = destination[3] as f32 / 255.;
    let result_alpha = alpha + old_alpha * (1. - alpha);
    for i in 0..3 {
        destination[i] = ((source[i] as f32 * alpha
            + destination[i] as f32 * old_alpha * (1. - alpha))
            / result_alpha)
            .round() as u8;
    }
    destination[3] = (result_alpha * 255.).round() as u8;
}
fn paint(buffer: &mut [u8], glyph: &Pixels, origin: (i32, i32)) {
    for y in 0..glyph.height {
        let target_y = origin.1 + y as i32;
        if !(0..120).contains(&target_y) {
            continue;
        }
        for x in 0..glyph.width {
            let target_x = origin.0 + x as i32;
            if !(0..160).contains(&target_x) {
                continue;
            }
            let offset = ((target_y as f64 - CANVAS_Y) as usize * WIDTH + target_x as usize) * 4;
            over(
                &mut buffer[offset..offset + 4],
                glyph.pixel(x as i32, y as i32),
            );
        }
    }
}

pub fn draw(
    mut commands: Commands,
    art: Res<RadarArt>,
    content: Res<Content>,
    game: Res<Match>,
    mut images: ResMut<Assets<Image>>,
    mut entities: Query<&mut Visibility, With<RadarNode>>,
) {
    let visible = matches!(game.screen, Screen::Game | Screen::Results) && !game.paused;
    for mut visibility in &mut entities {
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !visible {
        return;
    }
    let Some(player) = game.world.units.get(game.world.controlled_unit) else {
        return;
    };
    let Some(wall) = art.maps.get(&content.map.visual) else {
        return;
    };
    let mut buffer = art.backing.data.clone();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let (source_x, source_y) = terrain_sample(x, y, player.pos);
            let mut pixel = wall.pixel(source_x, source_y);
            pixel[3] = ((pixel[3] as u16 * art.clip.pixel(x as i32, y as i32)[3] as u16 + 127)
                / 255) as u8;
            let offset = (y * WIDTH + x) * 4;
            over(&mut buffer[offset..offset + 4], pixel);
        }
    }
    let mut dot = |id: &str, point: Point, objective| {
        if let Some(glyph) = art.glyphs.get(id) {
            paint(
                &mut buffer,
                glyph,
                glyph_origin(point, player.pos, glyph.width, glyph.height, objective),
            );
        }
    };
    for (index, unit) in game.world.units.iter().enumerate() {
        let id = if index == game.world.controlled_unit && !unit.dead {
            "player"
        } else if unit.team == 0 {
            if unit.dead { "allyskull" } else { "ally" }
        } else {
            continue;
        };
        dot(id, unit.pos, false);
    }
    match game.world.config.mode {
        GameMode::Domination => {
            for point in &game.world.holdpoints {
                dot(
                    &format!("flag{}", point.owner.map(|team| team + 1).unwrap_or(0)),
                    point.pos,
                    true,
                );
            }
        }
        GameMode::CaptureTheFlag => {
            for flag in &game.world.flags {
                if flag.carrier.is_none() {
                    dot(&format!("flag{}", flag.team + 1), flag.home, true);
                }
            }
        }
        _ => {}
    }
    if let Some(mut image) = images.get_mut(&art.framebuffer) {
        image.data = Some(buffer);
    }
    // Keep the framebuffer sprite alive between updates. Recreating a sprite
    // each render needlessly invalidates extraction/batching of the HUD.
    if entities.is_empty() {
        commands.spawn((
            Sprite::from_image(art.framebuffer.clone()),
            xy(720., (HEIGHT as f64 / 2. + CANVAS_Y) as f32, 87.),
            RadarNode,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn player_glyph_keeps_bh_canvas_registration() {
        let player = Point {
            x: 1234.5,
            y: 678.9,
        };
        assert_eq!(relative(player, player), (80., 60.));
        assert_eq!(glyph_origin(player, player, 38, 22, false), (63, 45));
        assert_eq!(glyph_origin(player, player, 38, 22, true), (63, 46));
    }
    #[test]
    fn terrain_uses_source_container_offset_and_local_origin() {
        let player = Point { x: 1000., y: 500. };
        assert_eq!(terrain_sample(82, 61, player), (100, 50));
        assert_eq!(terrain_sample(0, 1, Point::default()), (-82, -60));
        let moved = Point { x: 1100., y: 500. };
        assert_eq!(terrain_sample(82, 61, moved), (110, 50));
    }
    #[test]
    fn dot_bitmap_clips_partial_glyphs_on_all_edges() {
        let glyph = Pixels {
            width: 2,
            height: 2,
            data: vec![255; 16],
        };
        let mut buffer = vec![0; WIDTH * HEIGHT * 4];
        paint(&mut buffer, &glyph, (-1, -1));
        assert_eq!(&buffer[WIDTH * 4..WIDTH * 4 + 4], &[255; 4]);
        assert_eq!(buffer.iter().filter(|&&byte| byte != 0).count(), 4);
        buffer.fill(0);
        paint(&mut buffer, &glyph, (159, 119));
        assert_eq!(buffer.iter().filter(|&&byte| byte != 0).count(), 4);
        assert_eq!(
            &buffer[(120 * WIDTH + 159) * 4..(120 * WIDTH + 160) * 4],
            &[255; 4]
        );
    }
}
