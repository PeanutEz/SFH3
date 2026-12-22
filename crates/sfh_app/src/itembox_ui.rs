//! ItemBox2380's display list, including both vector masks and every field.
//! Composing in encoded sRGB also preserves the source idle .8 multiplier.
use super::*;
use crate::weapon_presentation as wp;
use image::{Pixel, Rgba, RgbaImage};
use std::sync::{Arc, Mutex};
type Matrix = [f32; 6];
const BOX: [f32; 4] = [-145., -155., 290., 310.];
const D: f32 = 2.;

#[derive(Clone, Deserialize)]
struct Part {
    texture: String,
    width: f32,
    height: f32,
    pivot: [f32; 2],
}
#[derive(Clone, Deserialize)]
struct Child {
    symbol: u32,
    depth: u32,
    #[serde(default)]
    name: String,
    matrix: Matrix,
    #[serde(default)]
    clip_depth: Option<u32>,
    #[serde(default)]
    color_transform: Option<Tint>,
    #[serde(default)]
    filters: Vec<CardFilter>,
}
#[derive(Clone, Deserialize)]
struct CardFilter {
    #[serde(rename = "type")]
    kind: u8,
    #[serde(default)]
    color_rgba: [u8; 4],
    #[serde(default)]
    shadow_rgba: [u8; 4],
    #[serde(default)]
    highlight_rgba: [u8; 4],
    blur_x: f32,
    blur_y: f32,
    strength: f32,
    #[serde(default)]
    angle_radians: f32,
    #[serde(default)]
    distance: f32,
}
impl CardFilter {
    fn visible(&self) -> bool {
        self.strength > 0. && matches!(self.kind, 0 | 2 | 3)
    }
}
#[derive(Clone, Deserialize)]
struct Tint {
    mult: [f32; 4],
    add: [f32; 4],
}
#[derive(Clone, Deserialize)]
struct Field {
    name: String,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    glyph_font: String,
    font_size: f32,
    align: String,
    #[serde(default)]
    filters: Vec<CardFilter>,
}

// ItemBox applies these filters to individual objects before the outer
// vector mask. Crop to the visible alpha so hover frames stay cheap to bake.
fn composite_filtered(
    target: &mut RgbaImage,
    mut layer: RgbaImage,
    filters: &[CardFilter],
    matrix: Matrix,
    clip: Option<&RgbaImage>,
) {
    let mut bounds = [layer.width(), layer.height(), 0, 0];
    for (x, y, _) in layer.enumerate_pixels().filter(|(_, _, p)| p[3] != 0) {
        bounds = [
            bounds[0].min(x),
            bounds[1].min(y),
            bounds[2].max(x + 1),
            bounds[3].max(y + 1),
        ];
    }
    if bounds[0] >= bounds[2] {
        return;
    }
    for filter in filters.iter().filter(|f| f.visible()) {
        let scale = matrix[0].abs().max(matrix[3].abs()) * D;
        let sigma = (filter.blur_x + filter.blur_y) * 0.5 * scale / 12_f32.sqrt();
        let pad = (sigma * 4.).ceil() as u32;
        let x = bounds[0].saturating_sub(pad);
        let y = bounds[1].saturating_sub(pad);
        let width = (bounds[2] + pad).min(layer.width()) - x;
        let height = (bounds[3] + pad).min(layer.height()) - y;
        let alpha = image::GrayImage::from_fn(width, height, |a, b| {
            image::Luma([layer.get_pixel(x + a, y + b)[3]])
        });
        let alpha = image::imageops::blur(&alpha, sigma.max(0.01));
        let dx = (filter.distance * filter.angle_radians.cos() * scale).round() as i64;
        let dy = (filter.distance * filter.angle_radians.sin() * scale).round() as i64;
        if filter.kind == 3 {
            // The source ItemBox bevel is inner. Compare two offsets of
            // the blurred coverage and shade only the existing silhouette.
            let sample = |x: i64, y: i64| {
                if x >= 0 && y >= 0 && x < width as i64 && y < height as i64 {
                    alpha.get_pixel(x as u32, y as u32)[0] as f32 / 255.
                } else {
                    0.
                }
            };
            for py in bounds[1]..bounds[3] {
                for px in bounds[0]..bounds[2] {
                    let pixel = layer.get_pixel_mut(px, py);
                    if pixel[3] == 0 {
                        continue;
                    }
                    let sx = (px - x) as i64;
                    let sy = (py - y) as i64;
                    let edge = sample(sx - dx, sy - dy) - sample(sx + dx, sy + dy);
                    let tint = if edge >= 0. {
                        filter.shadow_rgba
                    } else {
                        filter.highlight_rgba
                    };
                    let mix = (edge.abs() * filter.strength * tint[3] as f32 / 255.).min(1.);
                    for channel in 0..3 {
                        pixel[channel] = (pixel[channel] as f32 * (1. - mix)
                            + tint[channel] as f32 * mix)
                            .round() as u8;
                    }
                }
            }
            continue;
        }
        let [r, g, b, a] = filter.color_rgba;
        let shade = RgbaImage::from_fn(width, height, |x, y| {
            Rgba([
                r,
                g,
                b,
                (alpha.get_pixel(x, y)[0] as f32 * a as f32 / 255. * filter.strength).min(255.)
                    as u8,
            ])
        });
        // Preserve the original glyph/gun on top of its halo and shadow.
        let mut next = RgbaImage::new(layer.width(), layer.height());
        image::imageops::overlay(&mut next, &shade, x as i64 + dx, y as i64 + dy);
        image::imageops::overlay(&mut next, &layer, 0, 0);
        layer = next;
        bounds = [
            x.saturating_add_signed(dx as i32).min(bounds[0]),
            y.saturating_add_signed(dy as i32).min(bounds[1]),
            (x + width)
                .saturating_add_signed(dx as i32)
                .max(bounds[2])
                .min(layer.width()),
            (y + height)
                .saturating_add_signed(dy as i32)
                .max(bounds[3])
                .min(layer.height()),
        ];
    }
    for (x, y, p) in layer.enumerate_pixels_mut() {
        if let Some(mask) = clip {
            p[3] = (p[3] as u16 * mask.get_pixel(x, y)[3] as u16 / 255) as u8;
        }
        if p[3] != 0 {
            target.get_pixel_mut(x, y).blend(p);
        }
    }
}

// The card pixels are composed in encoded sRGB. Adjust the final coverage
// for Bevy's linear sprite blend against a representative dark menu surface.
fn menu_coverage(pixel: &mut Rgba<u8>) {
    if matches!(pixel[3], 0 | 255) {
        return;
    }
    static LINEAR: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    let linear = LINEAR.get_or_init(|| {
        std::array::from_fn(|i| {
            let s = i as f32 / 255.;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        })
    });
    const BACKDROP: usize = 64;
    let alpha = pixel[3] as f32 / 255.;
    let mut dot = 0.;
    let mut norm = 0.;
    for channel in &pixel.0[..3] {
        let rgb = *channel as usize;
        let encoded_mix =
            (BACKDROP as f32 + (rgb as f32 - BACKDROP as f32) * alpha).round() as usize;
        let delta = linear[rgb] - linear[BACKDROP];
        dot += delta * (linear[encoded_mix] - linear[BACKDROP]);
        norm += delta * delta;
    }
    if norm > 0.0001 {
        pixel[3] = (dot / norm * 255.).round().clamp(0., 255.) as u8;
    }
}
#[derive(Deserialize)]
struct Glyph {
    rect: [u32; 4],
    offset: [f32; 2],
    advance: f32,
}
#[derive(Deserialize)]
struct GlyphFont {
    texture: String,
    size: f32,
    glyphs: HashMap<char, Glyph>,
}
#[derive(Deserialize)]
struct Gun {
    id: String,
    rarity: u8,
    menu: Part,
    item_layers: Vec<GunLayer>,
}
#[derive(Deserialize)]
struct GunLayer {
    matrix: Matrix,
}
#[derive(Deserialize)]
struct Catalog {
    frames: Vec<Vec<Child>>,
    parts: HashMap<String, Part>,
    fields: HashMap<String, Vec<Field>>,
    fonts: HashMap<String, GlyphFont>,
    variants: Vec<Gun>,
    perks: HashMap<String, Part>,
    heroes: HashMap<String, Matrix>,
    bob: Vec<f32>,
}
#[derive(Default)]
struct Cache {
    pixels: HashMap<String, RgbaImage>,
    handles: HashMap<String, Handle<Image>>,
}
pub(super) struct Art {
    root: std::path::PathBuf,
    data: Catalog,
    cache: Arc<Mutex<Cache>>,
}

#[derive(Clone, Debug)]
pub(super) enum Item {
    Gun(profile::WeaponItem),
    Perk {
        id: String,
        armor: bool,
        price: Option<u64>,
    },
    EmptyGun,
    EmptyPerk,
}
#[derive(Clone, Debug)]
struct Info {
    item: Item,
    name: String,
    description: String,
    kind: i8,
    rarity: String,
    rarity_ink: u32,
    cost: Option<u64>,
}
impl Info {
    fn new(ui: &OriginalUi, item: Item, store: bool) -> Self {
        let mut info = Self {
            item: item.clone(),
            name: String::new(),
            description: String::new(),
            kind: -1,
            rarity: String::new(),
            rarity_ink: 0xffffff,
            cost: None,
        };
        match item {
            Item::Gun(ref gun) => {
                let p = wp::for_item(gun);
                info.name = p.name;
                info.description = p.description;
                info.rarity = p.rarity_name.into();
                info.rarity_ink = p.rarity_color;
                info.cost = Some(if store { p.price } else { p.sell_price });
            }
            Item::Perk {
                ref id,
                armor,
                price,
            } => {
                if let Some(p) = ui.perks.get(id) {
                    info.name = if armor && !p.armor_name.is_empty() {
                        p.armor_name.clone()
                    } else {
                        p.name.clone()
                    };
                    info.description = p.description.clone();
                    info.kind = p.kind;
                    let (label, ink) = perk_type(p.kind);
                    info.rarity = label.into();
                    info.rarity_ink = ink;
                    info.cost = price;
                }
            }
            _ => {}
        }
        info
    }
}
fn perk_type(kind: i8) -> (&'static str, u32) {
    match kind {
        0 => ("UTILITY", 0xffff00),
        1 => ("DEFENSIVE", 0x99ccff),
        2 => ("OFFENSIVE", 0xff3333),
        3 => ("FLAW", 0xcc9900),
        4 => ("TRAIT", 0x66ff99),
        5 => ("ATTACHMENT", 0x9999ff),
        6 => ("KILLSTREAK", 0xff9933),
        7 => ("LOCKED", 0x999999),
        9 => ("POOP", 0xcc9900),
        _ => ("", 0xffffff),
    }
}
#[derive(Clone)]
struct State {
    open: bool,
    dim: bool,
    changed: f64,
    last: f64,
    pos: [f32; 2],
    scale: [f32; 2],
}
#[derive(Default)]
pub(super) struct Motion {
    page: String,
    states: HashMap<String, State>,
}
impl Motion {
    pub(super) fn reset_page(&mut self, page: &str) {
        if self.page != page {
            self.page = page.into();
            self.states.clear();
        }
    }
    fn sample(
        &mut self,
        key: &str,
        open: bool,
        now: f64,
        base: Matrix,
        delta: [f32; 2],
        grow: Option<f32>,
        kind: u32,
    ) -> (usize, Matrix, f32, bool, bool) {
        // Menu grids call Init (which applies .8); Heroes calls InitGun /
        // InitPerk directly, and only gains the dim transform after closing.
        let state = self.states.entry(key.into()).or_insert(State {
            open: false,
            dim: matches!(kind, 1 | 3),
            changed: now - 10.,
            last: now,
            pos: [base[4], base[5]],
            scale: [base[0], base[3]],
        });
        if state.open != open {
            state.open = open;
            state.dim = !open;
            state.changed = now;
        }
        let elapsed = ((now - state.changed).max(0.) * 30.) as usize;
        let local = if open {
            (2 + elapsed).min(6)
        } else if elapsed < 5 {
            7 + elapsed
        } else {
            1
        };
        let close = 0.5_f32.powf(((now - state.last).max(0.) * 30.) as f32);
        for axis in 0..2 {
            let goal = base[4 + axis] + if open { delta[axis] } else { 0. };
            state.pos[axis] = goal + (state.pos[axis] - goal) * close;
            let goal = if open {
                grow.unwrap_or(if axis == 0 { base[0] } else { base[3] })
            } else if axis == 0 {
                base[0]
            } else {
                base[3]
            };
            state.scale[axis] = goal + (state.scale[axis] - goal) * close;
        }
        state.last = now;
        (
            (kind as usize - 1) * 12 + local - 1,
            [
                state.scale[0],
                0.,
                0.,
                state.scale[1],
                state.pos[0],
                state.pos[1],
            ],
            if open {
                (now - state.changed) as f32
            } else {
                0.
            },
            open || local != 1,
            state.dim,
        )
    }
}
pub(super) fn grid_delta(index: usize, perk: bool) -> [f32; 2] {
    [
        if index % 4 == 0 {
            20.
        } else if index % 4 == 3 {
            -20.
        } else {
            0.
        },
        if index < 4 {
            if perk { 30. } else { 60. }
        } else if index > 19 {
            -30.
        } else {
            0.
        },
    ]
}
fn compose(a: Matrix, b: Matrix) -> Matrix {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}
fn rgba(rgb: u32) -> Rgba<u8> {
    Rgba([(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255])
}
fn translate(x: f32, y: f32) -> Matrix {
    [1., 0., 0., 1., x, y]
}
impl Art {
    pub(super) fn wrap_info(&self, value: &str, width: f32) -> String {
        let Some(font) = self.data.fonts.get("20:12") else {
            return value.into();
        };
        let measure = |text: &str| {
            text.chars()
                .filter_map(|c| font.glyphs.get(&c))
                .map(|g| g.advance)
                .sum::<f32>()
        };
        let mut lines = Vec::new();
        for paragraph in value.split('\n') {
            let mut line = String::new();
            for word in paragraph.split_whitespace() {
                let next = if line.is_empty() {
                    word.into()
                } else {
                    format!("{line} {word}")
                };
                if measure(&next) > width && !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                    line = word.into();
                } else {
                    line = next;
                }
            }
            lines.push(line);
        }
        lines.join("\n")
    }
    pub(super) fn load(root: &std::path::Path) -> Option<Arc<Self>> {
        let data =
            serde_json::from_slice(&std::fs::read(root.join("derived/scripts/itembox.json")).ok()?)
                .map_err(|e| warn!("Invalid ItemBox source catalog: {e}"))
                .ok()?;
        Some(Arc::new(Self {
            root: root.into(),
            data,
            cache: default(),
        }))
    }
    fn pixels<'a>(&self, cache: &'a mut Cache, path: &str) -> Option<&'a RgbaImage> {
        if !cache.pixels.contains_key(path) {
            cache.pixels.insert(
                path.into(),
                image::open(self.root.join(path)).ok()?.into_rgba8(),
            );
        }
        cache.pixels.get(path)
    }
    /// Inverse-map the authored affine transform; clip every layer, including
    /// glyphs and levels, before blending. No text can escape a closing card.
    fn blit(
        &self,
        target: &mut RgbaImage,
        cache: &mut Cache,
        part: &Part,
        m: Matrix,
        tint: Option<&Tint>,
        clip: Option<&RgbaImage>,
        ink: Option<u32>,
    ) {
        let Some(source) = self.pixels(cache, &part.texture) else {
            return;
        };
        let det = m[0] * m[3] - m[1] * m[2];
        if det.abs() < 0.00001 {
            return;
        }
        let corners = [
            [0., 0.],
            [part.width, 0.],
            [0., part.height],
            [part.width, part.height],
        ]
        .map(|p| {
            let x = p[0] - part.pivot[0];
            let y = p[1] - part.pivot[1];
            [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]]
        });
        let x0 = ((corners.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min) - BOX[0]) * D)
            .floor()
            .max(0.) as u32;
        let y0 = ((corners.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min) - BOX[1]) * D)
            .floor()
            .max(0.) as u32;
        let x1 = (((corners
            .iter()
            .map(|p| p[0])
            .fold(f32::NEG_INFINITY, f32::max)
            - BOX[0])
            * D)
            .ceil()
            .max(0.) as u32)
            .min(target.width());
        let y1 = (((corners
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max)
            - BOX[1])
            * D)
            .ceil()
            .max(0.) as u32)
            .min(target.height());
        for y in y0..y1 {
            for x in x0..x1 {
                let px = (x as f32 + 0.5) / D + BOX[0] - m[4];
                let py = (y as f32 + 0.5) / D + BOX[1] - m[5];
                let sx = ((m[3] * px - m[2] * py) / det + part.pivot[0]) / part.width
                    * source.width() as f32;
                let sy = ((-m[1] * px + m[0] * py) / det + part.pivot[1]) / part.height
                    * source.height() as f32;
                if sx < 0. || sy < 0. || sx >= source.width() as f32 || sy >= source.height() as f32
                {
                    continue;
                }
                let mut sample = *source.get_pixel(sx as u32, sy as u32);
                if let Some(ink) = ink {
                    let rgb = rgba(ink);
                    for i in 0..3 {
                        sample[i] = rgb[i];
                    }
                }
                if let Some(t) = tint {
                    for i in 0..4 {
                        sample[i] = (sample[i] as f32 * t.mult[i] + t.add[i]).clamp(0., 255.) as u8;
                    }
                }
                if let Some(mask) = clip {
                    sample[3] = (sample[3] as u32 * mask.get_pixel(x, y)[3] as u32 / 255) as u8;
                }
                target.get_pixel_mut(x, y).blend(&sample);
            }
        }
    }
    fn piece(
        &self,
        target: &mut RgbaImage,
        cache: &mut Cache,
        key: &str,
        m: Matrix,
        tint: Option<&Tint>,
        clip: Option<&RgbaImage>,
        ink: Option<u32>,
    ) {
        if let Some(part) = self.data.parts.get(key) {
            self.blit(target, cache, part, m, tint, clip, ink);
        }
    }
    fn text(
        &self,
        target: &mut RgbaImage,
        cache: &mut Cache,
        field: &Field,
        value: &str,
        m: Matrix,
        ink: u32,
        clip: &RgbaImage,
    ) {
        let Some(font) = self.data.fonts.get(&field.glyph_font) else {
            return;
        };
        let Some(atlas) = self.pixels(cache, &font.texture).cloned() else {
            return;
        };
        let mut layer = field
            .filters
            .iter()
            .any(CardFilter::visible)
            .then(|| RgbaImage::new(target.width(), target.height()));
        let glyph_clip = if layer.is_some() { None } else { Some(clip) };
        let canvas = layer.as_mut().unwrap_or(&mut *target);
        let advance = |s: &str| {
            s.chars()
                .filter_map(|c| font.glyphs.get(&c))
                .map(|g| g.advance)
                .sum::<f32>()
        };
        let max = field.width - 4.;
        let mut lines = Vec::<String>::new();
        for paragraph in value.split('\n') {
            let mut line = String::new();
            for word in paragraph.split(' ') {
                let next = if line.is_empty() {
                    word.into()
                } else {
                    format!("{line} {word}")
                };
                if advance(&next) > max && !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                    line = word.into();
                } else {
                    line = next;
                }
            }
            lines.push(line);
        }
        for (row, line) in lines.iter().enumerate() {
            let top = field.y + 2. + row as f32 * (font.size + 2.);
            if top >= field.y + field.height {
                break;
            }
            let mut x = field.x
                + 2.
                + match field.align.as_str() {
                    "right" => max - advance(line),
                    "center" => (max - advance(line)) / 2.,
                    _ => 0.,
                };
            for ch in line.chars() {
                if let Some(g) = font.glyphs.get(&ch) {
                    let [gx, gy, w, h] = g.rect;
                    if w > 0 && h > 0 {
                        let key = format!("glyph:{}:{ch}", field.glyph_font);
                        if !cache.pixels.contains_key(&key) {
                            cache.pixels.insert(
                                key.clone(),
                                image::imageops::crop_imm(&atlas, gx, gy, w, h).to_image(),
                            );
                        }
                        let part = Part {
                            texture: key,
                            width: w as f32 / D,
                            height: h as f32 / D,
                            pivot: [0., 0.],
                        };
                        self.blit(
                            canvas,
                            cache,
                            &part,
                            compose(m, translate(x + g.offset[0], top + font.size + g.offset[1])),
                            None,
                            glyph_clip,
                            Some(ink),
                        );
                    }
                    x += g.advance;
                }
            }
        }
        if let Some(layer) = layer {
            composite_filtered(target, layer, &field.filters, m, Some(clip));
        }
    }
    fn field(
        &self,
        target: &mut RgbaImage,
        cache: &mut Cache,
        group: &str,
        name: &str,
        value: &str,
        m: Matrix,
        ink: u32,
        clip: &RgbaImage,
    ) {
        if let Some(field) = self
            .data
            .fields
            .get(group)
            .and_then(|fields| fields.iter().find(|f| f.name == name))
        {
            self.text(target, cache, field, value, m, ink, clip);
        }
    }
    fn stats(
        &self,
        target: &mut RgbaImage,
        cache: &mut Cache,
        info: &Info,
        m: Matrix,
        clip: &RgbaImage,
        compare: Option<&profile::WeaponItem>,
    ) {
        let gun = if let Item::Gun(ref gun) = info.item {
            Some(wp::for_item(gun))
        } else {
            None
        };
        let group = if gun.is_some() { "1" } else { "2" };
        self.piece(
            target,
            cache,
            &format!("stats{group}"),
            m,
            None,
            Some(clip),
            None,
        );
        self.field(
            target, cache, group, "txt_name", &info.name, m, 0xffffff, clip,
        );
        self.field(
            target,
            cache,
            group,
            "txt_rarity",
            &info.rarity,
            m,
            info.rarity_ink,
            clip,
        );
        if let Some(cost) = info.cost {
            self.field(
                target,
                cache,
                group,
                "txt_cost",
                &format!("${cost}"),
                m,
                0xffcc00,
                clip,
            );
        }
        let Some(gun) = gun else {
            self.field(
                target,
                cache,
                group,
                "txt_desc",
                &info.description,
                m,
                0x333333,
                clip,
            );
            return;
        };
        let other = compare.map(wp::for_item);
        let comparison = |a: f64, b: Option<f64>| -> (usize, u32) {
            match b {
                None => (4, 0),
                Some(b) if a > b => (1, 0x006600),
                Some(b) if a < b => (2, 0x990000),
                _ => (3, 0),
            }
        };
        if matches!(info.item,Item::Gun(ref g) if g.rarity==3) {
            // ItemBox.InitGun installs a black GlowFilter(2,2,strength2)
            // around CUSTOM's yellow special description.
            let mut letters = RgbaImage::new(target.width(), target.height());
            self.field(
                &mut letters,
                cache,
                group,
                "txt_special",
                &info.description,
                m,
                gun.description_color,
                clip,
            );
            let mut glow = image::imageops::blur(&letters, 1.0 * D);
            for (x, y, pixel) in glow.enumerate_pixels_mut() {
                pixel[0] = 0;
                pixel[1] = 0;
                pixel[2] = 0;
                pixel[3] =
                    ((pixel[3] as u32 * 2).min(255) * clip.get_pixel(x, y)[3] as u32 / 255) as u8;
            }
            image::imageops::overlay(target, &glow, 0, 0);
            image::imageops::overlay(target, &letters, 0, 0);
        } else {
            self.field(
                target,
                cache,
                group,
                "txt_special",
                &info.description,
                m,
                gun.description_color,
                clip,
            );
        }
        let (arrow, ink) = comparison(gun.dps_exact, other.as_ref().map(|g| g.dps_exact));
        if let Some(field) = self.data.fields[group].iter().find(|f| f.name == "txt_dps") {
            let mut field = field.clone();
            // DefineText2359: placement y=-21.15 and baseline y=11.
            field.y = -10.15 - 2. - field.font_size;
            self.text(
                target,
                cache,
                &field,
                &gun.dps.to_string(),
                m,
                if arrow == 3 { 0x333333 } else { ink },
                clip,
            );
        }
        self.piece(
            target,
            cache,
            &format!("arrow{arrow}"),
            compose(m, translate(122.7, -14.3)),
            None,
            Some(clip),
            None,
        );
        for (i, (name, value, y, ay)) in [
            ("pow", gun.impact, 0.7, 0.85),
            ("rps", gun.fire_rate, 14.05, 13.9),
            ("acc", gun.accuracy, 29.25, 28.2),
            ("amm", gun.ammo, 42.8, 42.6),
        ]
        .into_iter()
        .enumerate()
        {
            let (arrow, ink) = comparison(gun.raw_stats[i], other.as_ref().map(|g| g.raw_stats[i]));
            let limit = if i == 0 {
                other
                    .as_ref()
                    .map_or(gun.impact_limit, |g| g.impact_limit.max(gun.impact_limit))
            } else {
                [1., 10., 99., 100.][i]
            };
            let fraction = (gun.raw_stats[i] / limit).min(1.) as f32;
            let x = if i == 0 { 27. } else { 26.8 };
            let height = [4.7603, 4.714, 4.6701, 4.6263][i];
            let bar = &self.data.parts["bar"];
            let mat = [
                fraction * 100. / bar.width,
                0.,
                0.,
                height / bar.height,
                x,
                y,
            ];
            self.piece(
                target,
                cache,
                "bar",
                compose(m, mat),
                None,
                Some(clip),
                Some(if gun.upgraded[i] { 0xffff66 } else { 0xffffff }),
            );
            if let Some(ref other) = other {
                let a = gun.raw_stats[i] as f32;
                let b = other.raw_stats[i] as f32;
                let limit = limit as f32;
                // Source setStat clips each endpoint before drawing the delta.
                let diff = if a > b {
                    (a.min(limit) - b) / limit
                } else {
                    (b.min(limit) - a) / limit
                };
                let start = if a > b { fraction - diff } else { fraction };
                let mat = [
                    diff.max(0.) * 100. / bar.width,
                    0.,
                    0.,
                    height / bar.height,
                    x + start * 100.,
                    y,
                ];
                self.piece(
                    target,
                    cache,
                    "bar",
                    compose(m, mat),
                    Some(&Tint {
                        mult: [1., 1., 1., 0.5],
                        add: [0.; 4],
                    }),
                    Some(clip),
                    Some(if a > b { 0x00ff00 } else { 0xff0000 }),
                );
            }
            if let Some(field) = self.data.fields[group]
                .iter()
                .find(|f| f.name == format!("txt_{name}"))
            {
                let mut field = field.clone();
                // Put the digit baseline at the bottom of its rail.
                field.y = y + height - 2. - field.font_size;
                let field_matrix = if (i == 0 || i == 3) && value > 99 {
                    // ItemBox.InitGun compresses three-digit values. Scale
                    // around the right edge of the text column, avoiding a
                    // second subtraction of the EditText registration.
                    let scale = 0.65;
                    let right = field.x + field.width - 2.;
                    compose(m, [scale, 0., 0., 1., right * (1. - scale), 0.])
                } else {
                    m
                };
                self.text(
                    target,
                    cache,
                    &field,
                    &value.to_string(),
                    field_matrix,
                    ink,
                    clip,
                );
            }
            self.piece(
                target,
                cache,
                &format!("arrow{arrow}"),
                compose(m, translate(152.25, ay)),
                None,
                Some(clip),
                None,
            );
            if gun.upgraded[i] {
                self.piece(
                    target,
                    cache,
                    "star",
                    compose(m, translate(20.25, [-0.5, 12.3, 25.6, 40.35][i])),
                    None,
                    Some(clip),
                    None,
                );
            }
        }
        if gun.upgraded[4] {
            self.piece(
                target,
                cache,
                "star",
                compose(m, translate(130.05, -32.75)),
                None,
                Some(clip),
                None,
            );
        }
        if let Item::Gun(ref item) = info.item {
            if let Some(def) = profile::weapon_definition(&item.weapon_id) {
                self.piece(
                    target,
                    cache,
                    &format!("gun{}", def.weapon_type),
                    compose(m, translate(4.95, 73.6)),
                    None,
                    Some(clip),
                    None,
                );
            }
        }
    }
    fn raster(
        &self,
        cache: &mut Cache,
        info: &Info,
        frame: usize,
        bob: usize,
        selected: bool,
        level: Option<u32>,
        compare: Option<&profile::WeaponItem>,
        open: bool,
        dim: bool,
    ) -> RgbaImage {
        let mut target = RgbaImage::new((BOX[2] * D) as u32, (BOX[3] * D) as u32);
        let mut mask: Option<RgbaImage> = None;
        let mut end = 0;
        for child in &self.data.frames[frame] {
            if child.depth > end {
                mask = None;
            }
            if let Some(depth) = child.clip_depth {
                let mut coverage = RgbaImage::new(target.width(), target.height());
                self.piece(&mut coverage, cache, "mask", child.matrix, None, None, None);
                mask = Some(coverage);
                end = depth;
                continue;
            }
            let clip = mask.as_ref();
            let m = child.matrix;
            let tint = child.color_transform.as_ref();
            match child.name.as_str() {
                "bg" => {
                    let bg = match info.item {
                        Item::Gun(ref g) => g.rarity as i32 + 1,
                        Item::Perk { armor: true, .. } => 20,
                        Item::Perk { .. } => info.kind as i32 + 10,
                        _ => 1,
                    };
                    self.piece(
                        &mut target,
                        cache,
                        &format!("bg{}", bg.clamp(1, 20)),
                        m,
                        tint,
                        clip,
                        None,
                    );
                }
                "sel" => {
                    if selected {
                        self.piece(&mut target, cache, "selected", m, tint, clip, None);
                    }
                }
                "stars" => {
                    if let Item::Gun(ref g) = info.item {
                        self.piece(
                            &mut target,
                            cache,
                            &format!("stars{}", g.stars()),
                            m,
                            tint,
                            clip,
                            None,
                        );
                    }
                }
                "txt_level" => {
                    if let (Item::Gun(g), Some(clip)) = (&info.item, clip) {
                        let cant = level.is_some_and(|l| l < g.required_level());
                        let mut field = self.data.fields["level"][0].clone();
                        field.filters.clone_from(&child.filters);
                        self.text(
                            &mut target,
                            cache,
                            &field,
                            &format!(
                                "{}\nLv {}",
                                if cant { "Can't Equip" } else { "" },
                                g.required_level()
                            ),
                            m,
                            if cant { 0xff6600 } else { 0xffcc00 },
                            clip,
                        );
                    }
                }
                "cont" => {
                    // Render weapon art directly. Even without the white
                    // glow, the container bevel brightens its silhouette.
                    let filters = match info.item {
                        Item::Gun(_) => &[][..],
                        _ => child.filters.as_slice(),
                    };
                    let mut layer = filters
                        .iter()
                        .any(CardFilter::visible)
                        .then(|| RgbaImage::new(target.width(), target.height()));
                    let art_clip = if layer.is_some() { None } else { clip };
                    let canvas = layer.as_mut().unwrap_or(&mut target);
                    let bob = if open {
                        self.data.bob[bob % self.data.bob.len()]
                    } else {
                        0.
                    };
                    let root = compose(m, [0.9649811, 0., 0., 0.9649811, 0., bob]);
                    match info.item {
                        Item::Gun(ref g) => {
                            if let Some(gun) = self
                                .data
                                .variants
                                .iter()
                                .find(|v| v.id == g.weapon_id && v.rarity == g.rarity)
                            {
                                for layer in &gun.item_layers {
                                    self.blit(
                                        canvas,
                                        cache,
                                        &gun.menu,
                                        compose(root, layer.matrix),
                                        tint,
                                        art_clip,
                                        None,
                                    );
                                }
                            }
                        }
                        Item::Perk { ref id, armor, .. } => {
                            if let Some(part) = self
                                .data
                                .perks
                                .get(&format!("{}{id}", if armor { "_" } else { "" }))
                                .or_else(|| self.data.perks.get(id))
                            {
                                self.blit(
                                    canvas,
                                    cache,
                                    part,
                                    compose(root, [1.4784546, 0., 0., 1.4784546, 0., 0.]),
                                    tint,
                                    art_clip,
                                    None,
                                );
                            }
                        }
                        Item::EmptyGun => {
                            self.piece(canvas, cache, "default", root, tint, art_clip, None)
                        }
                        Item::EmptyPerk => {
                            self.piece(canvas, cache, "none", root, tint, art_clip, None)
                        }
                    }
                    if let Some(layer) = layer {
                        composite_filtered(&mut target, layer, filters, m, clip);
                    }
                }
                "stats" => {
                    if let Some(clip) = clip {
                        if !matches!(info.item, Item::EmptyGun | Item::EmptyPerk) {
                            self.stats(&mut target, cache, info, m, clip, compare);
                        }
                    }
                }
                _ => {}
            }
        }
        if dim {
            for pixel in target.pixels_mut() {
                for i in 0..3 {
                    pixel[i] = (pixel[i] as f32 * 0.8) as u8;
                }
            }
        }
        for pixel in target.pixels_mut() {
            menu_coverage(pixel);
        }
        target
    }
}

/// Draw one source ItemBox. Hit regions stay at the original hitbox, exactly
/// like Menu.htRaw, rather than expanding to capture neighboring offers.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    ui: &mut OriginalUi,
    c: &mut Commands,
    key: &str,
    item: Item,
    kind: u32,
    base: Matrix,
    delta: [f32; 2],
    grow: Option<f32>,
    open: bool,
    selected: bool,
    store: bool,
    level: Option<u32>,
    compare: Option<&profile::WeaponItem>,
    modal_depth: Option<f32>,
) {
    let modal = modal_depth.is_some();
    let Some(art) = ui.itembox_art.clone() else {
        return;
    };
    let info = Info::new(ui, item, store);
    let open =
        open && !matches!(info.item, Item::EmptyGun | Item::EmptyPerk) && !info.name.is_empty();
    let now = ui.inventory_motion.now();
    let (frame, m, bob, raised, dim) = if modal {
        ((kind as usize - 1) * 12 + 5, base, 0., true, false)
    } else {
        ui.itembox_motion.reset_page(&ui.page);
        ui.itembox_motion
            .sample(key, open, now, base, delta, grow, kind)
    };
    let bob = (bob * 30.) as usize % art.data.bob.len();
    let cachekey = format!("{info:?}:{frame}:{bob}:{selected}:{level:?}:{compare:?}:{open}:{dim}");
    let mut cache = art.cache.lock().unwrap();
    let cached = cache.handles.get(&cachekey).cloned();
    let pixels = cached.is_none().then(|| {
        art.raster(
            &mut cache,
            &info,
            frame,
            bob,
            selected,
            level,
            compare,
            open || modal,
            dim,
        )
    });
    drop(cache);
    let size = Vec2::new(BOX[2] * m[0], BOX[3] * m[3]);
    let z = if let Some(z) = modal_depth {
        z
    } else if raised {
        113.85
    } else {
        109.5
    };
    let base = xy(
        m[4] + (BOX[0] + BOX[2] / 2.) * m[0],
        m[5] + (BOX[1] + BOX[3] / 2.) * m[3],
        z,
    );
    let visual = ((!modal && inventory_ui::has_item_motion(&ui.page))
        || modal_depth.is_some_and(|z| z >= 500.))
    .then(|| {
        inventory_ui::ItemVisual::new(base.translation.x + 400., 300. - base.translation.y, z)
    });
    let transform = visual
        .as_ref()
        .map(|v| v.transform(&ui.inventory_motion))
        .unwrap_or(base);
    let spawn = move |world: &mut bevy::prelude::World, handle: Handle<Image>| {
        let mut entity = world.spawn((
            Sprite {
                image: handle,
                custom_size: Some(size),
                ..default()
            },
            transform,
            OriginalUiArt,
        ));
        if let Some(visual) = visual {
            entity.insert(visual);
        }
    };
    c.queue(move |world: &mut bevy::prelude::World| {
        let handle = cached.unwrap_or_else(|| {
            let image = Image::from_dynamic(
                image::DynamicImage::ImageRgba8(pixels.unwrap()),
                true,
                bevy::asset::RenderAssetUsages::default(),
            );
            let handle = world.resource_mut::<Assets<Image>>().add(image);
            let mut cache = art.cache.lock().unwrap();
            if cache.handles.len() >= 128 {
                cache.handles.clear();
            }
            cache.handles.insert(cachekey, handle.clone());
            handle
        });
        spawn(world, handle);
    });
}
pub(super) fn hero_matrix(ui: &OriginalUi, name: &str) -> Option<Matrix> {
    ui.itembox_art.as_ref()?.data.heroes.get(name).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn info_description_wraps_to_source_field_width_with_original_font_metrics() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let art = Art::load(&root).unwrap();
        let text = "Can be used by Engineers and Medics";
        let wrapped = art.wrap_info(text, 180.);
        assert_eq!(wrapped.replace('\n', " "), text);
        let font = &art.data.fonts["20:12"];
        for line in wrapped.lines() {
            assert!(line.chars().map(|c| font.glyphs[&c].advance).sum::<f32>() <= 180.);
        }
        assert!(wrapped.lines().count() > 1);
    }
    #[test]
    fn source_catalog_loads_all_four_complete_timelines() {
        let data: Catalog =
            serde_json::from_str(include_str!("../../../assets/derived/scripts/itembox.json"))
                .unwrap();
        assert_eq!(data.frames.len(), 47);
        assert_eq!(data.variants.len(), 342);
        assert_eq!(data.heroes.len(), 13);
    }
    #[test]
    fn idle_open_close_and_edge_offsets_follow_itembox_enterframe() {
        let mut motion = Motion::default();
        let base = [1., 0., 0., 1., 278.5, 103.];
        assert_eq!(
            motion.sample("a", false, 0., base, [20., 60.], None, 1).0,
            0
        );
        assert_eq!(
            motion.sample("a", false, 1., base, [20., 60.], None, 1).0,
            0
        );
        let (frame, m, _, _, dim) =
            motion.sample("a", true, 1. + 1. / 30., base, [20., 60.], None, 1);
        assert!(!dim);
        assert_eq!(frame, 1);
        assert!((m[4] - 288.5).abs() < 0.01);
        assert!((m[5] - 133.).abs() < 0.01);
        assert_eq!(motion.sample("a", true, 2., base, [20., 60.], None, 1).0, 5);
        assert_eq!(
            motion
                .sample("a", false, 2. + 1. / 30., base, [20., 60.], None, 1)
                .0,
            6
        );
        assert_eq!(
            motion.sample("a", false, 3., base, [20., 60.], None, 1).0,
            0
        );
        assert_eq!(grid_delta(0, false), [20., 60.]);
        assert_eq!(grid_delta(3, false), [-20., 60.]);
        assert_eq!(grid_delta(20, true), [20., -30.]);
        assert_eq!(grid_delta(23, true), [-20., -30.]);
    }
    #[test]
    fn gun_and_text_are_visible_and_clipped_in_every_source_frame() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let art = Art::load(&root).unwrap();
        let item = profile::WeaponItem {
            id: 100,
            weapon_id: "Honey Badger".into(),
            level: 17,
            rarity: 3,
            upgrades: 31,
        };
        let p = wp::for_item(&item);
        let info = Info {
            item: Item::Gun(item),
            name: p.name,
            description: p.description,
            kind: -1,
            rarity: p.rarity_name.into(),
            rarity_ink: p.rarity_color,
            cost: Some(p.sell_price),
        };
        let mut cache = Cache::default();
        for frame in (0..11).chain(12..23) {
            let image = art.raster(
                &mut cache,
                &info,
                frame,
                0,
                false,
                Some(1),
                None,
                frame % 12 != 0,
                frame % 12 == 0,
            );
            assert!(
                image.pixels().filter(|p| p[3] > 0).count() > 1000,
                "frame{frame}"
            );
            let masks: Vec<_> = art.data.frames[frame]
                .iter()
                .filter(|c| c.clip_depth.is_some())
                .collect();
            for (x, y, pixel) in image.enumerate_pixels().filter(|(_, _, p)| p[3] > 0) {
                let px = (x as f32 + 0.5) / D + BOX[0];
                let py = (y as f32 + 0.5) / D + BOX[1];
                assert!(
                    masks
                        .iter()
                        .any(|c| (px - c.matrix[4]).abs() <= 72. * c.matrix[0] + 1.
                            && (py - c.matrix[5]).abs() <= 40. * c.matrix[3] + 1.),
                    "leaked at{x},{y} frame{frame}: {pixel:?}"
                );
            }
        }
        let closed = art.raster(&mut cache, &info, 0, 0, false, None, None, false, true);
        let opened = art.raster(&mut cache, &info, 5, 0, false, None, None, true, false);
        assert!(
            opened.pixels().filter(|p| p[3] > 0).count()
                > closed.pixels().filter(|p| p[3] > 0).count() * 2
        );
    }
}
