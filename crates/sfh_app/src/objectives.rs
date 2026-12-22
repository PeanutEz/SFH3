//! Original NodeCtfFlag/NodeHoldpoint art at source world registrations.
use super::*;
#[derive(Deserialize)]
struct Part {
    texture: String,
    width: f32,
    height: f32,
    pivot: [f32; 2],
}
#[derive(Deserialize)]
struct Rim {
    atlas: String,
    cell_width: u32,
    cell_height: u32,
    columns: u32,
    rows: u32,
    pivot: [f32; 2],
    frames: Vec<usize>,
}
#[derive(Deserialize)]
struct Node {
    team: usize,
    base: Part,
    flag: Part,
    flag_anchor: [f32; 2],
    rim: Rim,
    rim_anchor: [f32; 2],
}
#[derive(Deserialize)]
struct Catalog {
    ctf: Vec<Node>,
    holdpoints: Vec<Node>,
}
struct NodeArt {
    data: Node,
    base: Handle<Image>,
    flag: Handle<Image>,
    rim: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}
#[derive(Default)]
struct RimClock {
    frame_tick: u64,
    last_tick: u64,
    stopped: bool,
}
impl RimClock {
    fn advance(&mut self, tick: u64, captured: bool) -> u64 {
        if tick < self.last_tick {
            *self = Self::default();
        }
        if !self.stopped {
            self.frame_tick += tick - self.last_tick;
        }
        self.last_tick = tick;
        self.stopped = captured;
        self.frame_tick
    }
}
#[derive(Resource)]
pub struct Objectives {
    ctf: Vec<NodeArt>,
    holdpoints: Vec<NodeArt>,
    font: Handle<Font>,
    rim_clocks: HashMap<usize, RimClock>,
    match_id: String,
}
#[derive(Component)]
pub struct ObjectiveSprite;
impl Objectives {
    pub fn load(
        root: &std::path::Path,
        assets: &AssetServer,
        layouts: &mut Assets<TextureAtlasLayout>,
    ) -> Self {
        let catalog: Catalog = read_json(root.join("derived/scripts/objectives.json"));
        let mut nodes = |nodes: Vec<Node>| {
            nodes
                .into_iter()
                .map(|data| {
                    let base = assets.load(data.base.texture.clone());
                    let flag = assets.load(data.flag.texture.clone());
                    let rim = assets.load(data.rim.atlas.clone());
                    let layout = layouts.add(TextureAtlasLayout::from_grid(
                        UVec2::new(data.rim.cell_width, data.rim.cell_height),
                        data.rim.columns,
                        data.rim.rows,
                        None,
                        None,
                    ));
                    NodeArt {
                        data,
                        base,
                        flag,
                        rim,
                        layout,
                    }
                })
                .collect::<Vec<_>>()
        };
        Self {
            ctf: nodes(catalog.ctf),
            holdpoints: nodes(catalog.holdpoints),
            font: assets.load("derived/fonts/QTypeSquare-Bold.ttf"),
            rim_clocks: HashMap::new(),
            match_id: String::new(),
        }
    }
}
fn part(
    commands: &mut Commands,
    data: &Part,
    image: Handle<Image>,
    p: Point,
    camera: Point,
    z: f32,
    alpha: f32,
) {
    let mut sprite = Sprite::from_image(image);
    sprite.color = Color::WHITE.with_alpha(alpha);
    commands.spawn((
        sprite,
        xy(
            (p.x - camera.x) as f32 + data.width * 0.5 - data.pivot[0],
            (p.y - camera.y) as f32 + data.height * 0.5 - data.pivot[1],
            z,
        ),
        ObjectiveSprite,
    ));
}
fn node(
    commands: &mut Commands,
    art: &NodeArt,
    pos: Point,
    camera: Point,
    tick: u64,
    flag_y: f32,
    show_flag: bool,
    alpha: f32,
    flag_behind_base: bool,
) {
    part(
        commands,
        &art.data.base,
        art.base.clone(),
        pos,
        camera,
        5.,
        alpha,
    );
    if show_flag {
        part(
            commands,
            &art.data.flag,
            art.flag.clone(),
            Point::new(
                pos.x + art.data.flag_anchor[0] as f64,
                pos.y + art.data.flag_anchor[1] as f64 + flag_y as f64,
            ),
            camera,
            if flag_behind_base { 4. } else { 6. },
            alpha,
        );
    }
    let r = &art.data.rim;
    if !r.frames.is_empty() {
        let frame = r.frames[tick as usize % r.frames.len()];
        let mut sprite = Sprite::from_atlas_image(
            art.rim.clone(),
            TextureAtlas {
                layout: art.layout.clone(),
                index: frame,
            },
        );
        sprite.color = Color::WHITE.with_alpha(alpha);
        commands.spawn((
            sprite,
            xy(
                (pos.x - camera.x) as f32 + art.data.rim_anchor[0] + r.cell_width as f32 * 0.5
                    - r.pivot[0],
                (pos.y - camera.y) as f32 + art.data.rim_anchor[1] + r.cell_height as f32 * 0.5
                    - r.pivot[1],
                // Source rims sit behind the stand. Giving them their own
                // layer also avoids unstable transparent equal-z ordering.
                4.1,
            ),
            ObjectiveSprite,
        ));
    }
}
pub fn present(
    mut commands: Commands,
    mut art: ResMut<Objectives>,
    game: Res<Match>,
    sprites: Query<Entity, With<ObjectiveSprite>>,
) {
    for e in &sprites {
        commands.entity(e).despawn();
    }
    if !game.arena_visible() {
        art.rim_clocks.clear();
        art.match_id.clear();
        return;
    }
    if art.match_id != game.match_id {
        art.rim_clocks.clear();
        art.match_id = game.match_id.clone();
    }
    match game.world.config.mode {
        GameMode::CaptureTheFlag => {
            for flag in &game.world.flags {
                // NodeCtfFlag.capture dims the empty stand and stops its rim;
                // reset resumes it when the carried flag returns.
                let captured = flag.carrier.is_some();
                let rim_tick = art
                    .rim_clocks
                    .entry(flag.team)
                    .or_default()
                    .advance(game.world.tick, captured);
                if let Some(a) = art.ctf.iter().find(|a| a.data.team == flag.team + 1) {
                    node(
                        &mut commands,
                        a,
                        flag.home,
                        game.camera,
                        rim_tick,
                        0.,
                        flag.carrier.is_none(),
                        if captured { 0.7 } else { 1. },
                        false,
                    );
                }
            }
        }
        GameMode::Domination => {
            for (i, point) in game.world.holdpoints.iter().enumerate() {
                let team = point.owner.map(|t| t + 1).unwrap_or(0);
                let mut letter_at = Point::new(point.pos.x, point.pos.y - 85.);
                if let Some(a) = art.holdpoints.iter().find(|a| a.data.team == team) {
                    // NodeHoldpoint sets flag.y = flagPos outright, replacing
                    // the authored child y (flag_anchor[1]); only x is kept.
                    let flag_y = point.flag_position - a.data.flag_anchor[1] as f64;
                    // Centre of the hexagon in the flag art (bbox centre is
                    // +2.5/-23.5 from its pivot), so the letter rides the flag.
                    letter_at = Point::new(
                        point.pos.x + a.data.flag_anchor[0] as f64 + 2.5,
                        point.pos.y + point.flag_position - 23.5,
                    );
                    node(
                        &mut commands,
                        a,
                        point.pos,
                        game.camera,
                        game.world.tick,
                        flag_y as f32,
                        true,
                        1.,
                        true,
                    );
                }
                commands.spawn((
                    Text2d::new(format!("{}", (b'A' + i as u8) as char)),
                    TextFont {
                        font: art.font.clone().into(),
                        font_size: FontSize::Px(17.),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    xy(
                        (letter_at.x - game.camera.x) as f32,
                        (letter_at.y - game.camera.y) as f32,
                        // Just above the flag (z 4), so the stand hides both alike.
                        4.05,
                    ),
                    ObjectiveSprite,
                ));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn captured_flag_rim_freezes_then_resumes_without_skipping_source_frames() {
        let mut clock = RimClock::default();
        assert_eq!(clock.advance(20, false), 20);
        assert_eq!(clock.advance(21, true), 21);
        assert_eq!(clock.advance(80, true), 21);
        assert_eq!(clock.advance(90, false), 21);
        assert_eq!(clock.advance(91, false), 22);
        assert_eq!(clock.advance(1, false), 1);
    }
}
