//! Source Menu actor2090: display-list parts and menu-only readiness poses.
use super::*;
use image::Pixel;
use std::sync::{Arc, Mutex};
#[derive(Deserialize, Clone)]
struct Part {
    texture: String,
    width: f32,
    height: f32,
    pivot: [f32; 2],
}
#[derive(Deserialize, Clone)]
struct Tint {
    mult: [f32; 4],
    add: [f32; 4],
}
#[derive(Deserialize, Clone)]
struct Node {
    #[serde(default)]
    name: String,
    symbol: u32,
    matrix: [f32; 6],
    depth: u32,
    #[serde(default)]
    color_transform: Option<Tint>,
    #[serde(default)]
    visible: Option<bool>,
    #[serde(default)]
    draw_before_parent: bool,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    part_id: Option<String>,
}
#[derive(Deserialize)]
struct Frame {
    nodes: Vec<Node>,
}
#[derive(Deserialize)]
struct Pose {
    frames: Vec<Frame>,
}
#[derive(Deserialize)]
struct WeaponRule {
    pose: String,
    secondary_slot: String,
}
#[derive(Deserialize)]
struct Catalog {
    #[serde(default)]
    weapon_rules: HashMap<String, WeaponRule>,
    poses: HashMap<String, Pose>,
    body_parts: HashMap<String, Part>,
    heads: HashMap<String, Vec<Node>>,
    faces: HashMap<String, Part>,
    hairs: HashMap<String, Part>,
    textures: HashMap<String, Part>,
    holsters: HashMap<String, Vec<Node>>,
    roster_icons: HashMap<String, Part>,
    #[serde(default)]
    roster_layers: Option<RosterLayers>,
}
#[derive(Deserialize)]
struct RosterLayers {
    backgrounds: HashMap<String, Part>,
    head_matrix: [f32; 6],
    class_matrix: [f32; 6],
    #[serde(default)]
    mask: Option<Part>,
    #[serde(default)]
    classes: HashMap<String, Part>,
}
#[derive(Default)]
struct RosterCache {
    handles: HashMap<String, Handle<Image>>,
    pixels: HashMap<String, image::RgbaImage>,
    hud_cards: HashMap<String, Arc<image::RgbaImage>>,
}
#[derive(Clone)]
struct PortraitAppearance {
    head: u32,
    color: u32,
    face: u32,
    skin: u32,
    hair: u32,
    status: u32,
    class_id: String,
}
impl From<&profile::HeroRecord> for PortraitAppearance {
    fn from(hero: &profile::HeroRecord) -> Self {
        Self {
            head: hero.head as u32,
            color: hero.color as u32,
            face: hero.face as u32,
            skin: hero.skin as u32,
            hair: hero.hair as u32,
            status: hero.status,
            class_id: hero.class_id.clone(),
        }
    }
}
impl From<&sfh_core::HeroConfig> for PortraitAppearance {
    fn from(hero: &sfh_core::HeroConfig) -> Self {
        Self {
            head: hero.head_frame,
            color: hero.color,
            face: hero.face,
            skin: hero.skin,
            hair: hero.hair,
            status: hero.status,
            class_id: hero.class.id().into(),
        }
    }
}
/// Flash blends its 76/255 status fill in encoded sRGB. Bevy blends sprite
/// alpha in linear light: leaving alpha at 76/255 makes green over black
/// appear at sRGB 148/255. Encoding the alpha as linear light restores
/// 76/255 over black. Other scenery colours remain an approximation until
/// the renderer supports Flash's framebuffer-aware sRGB compositing.
fn flash_background_alpha(alpha: u8) -> u8 {
    let encoded = alpha as f32 / 255.;
    let linear = if encoded <= 0.04045 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    };
    (linear * 255.).round() as u8
}
/// Source class glyph GlowFilter: black, blur4, strength4, quality1.
/// Keep the six-pixel pad at density3, then transform the complete filtered
/// glyph by mc_class's authored matrix before applying the portrait mask.
fn class_glow_pixels(source: &image::RgbaImage) -> image::RgbaImage {
    let pad = 6_u32;
    let mut alpha = image::GrayImage::new(source.width() + pad * 2, source.height() + pad * 2);
    for (x, y, pixel) in source.enumerate_pixels() {
        alpha.put_pixel(x + pad, y + pad, image::Luma([pixel[3]]));
    }
    let radius = 6_i32;
    let mut horizontal = image::GrayImage::new(alpha.width(), alpha.height());
    for y in 0..alpha.height() {
        for x in 0..alpha.width() {
            let sum: u32 = (-radius..=radius)
                .map(|dx| {
                    let sx = x as i32 + dx;
                    if sx >= 0 && sx < alpha.width() as i32 {
                        alpha.get_pixel(sx as u32, y)[0] as u32
                    } else {
                        0
                    }
                })
                .sum();
            horizontal.put_pixel(x, y, image::Luma([(sum / 13) as u8]));
        }
    }
    image::RgbaImage::from_fn(alpha.width(), alpha.height(), |x, y| {
        let sum: u32 = (-radius..=radius)
            .map(|dy| {
                let sy = y as i32 + dy;
                if sy >= 0 && sy < alpha.height() as i32 {
                    horizontal.get_pixel(x, sy as u32)[0] as u32
                } else {
                    0
                }
            })
            .sum();
        image::Rgba([0, 0, 0, ((sum / 13) * 4).min(255) as u8])
    })
}
#[derive(Deserialize)]
struct Cosmetics {
    body_parts: HashMap<String, Part>,
    heads: HashMap<String, Vec<Node>>,
    faces: HashMap<String, Part>,
    hairs: HashMap<String, Part>,
    textures: HashMap<String, Part>,
    holsters: HashMap<String, Vec<Node>>,
}
#[derive(Deserialize)]
struct GunVariant {
    id: String,
    rarity: u8,
    menu: Part,
    #[serde(default)]
    holster: Option<Part>,
    #[cfg(test)]
    #[serde(default)]
    item_layers: Vec<ItemWeaponLayer>,
}
#[cfg(test)]
#[derive(Deserialize)]
struct ItemWeaponLayer {
    #[serde(default)]
    instance: String,
    depth: u32,
    matrix: [f32; 6],
}
#[derive(Deserialize)]
struct SourceGun {
    id: String,
    #[serde(rename = "type")]
    family: u8,
    extra: serde_json::Value,
}
#[derive(Deserialize)]
struct GunCatalog {
    variants: Vec<GunVariant>,
    weapons: Vec<SourceGun>,
}
pub(crate) struct MenuActors {
    catalog: Catalog,
    guns: HashMap<(String, u8), GunVariant>,
    sources: HashMap<String, SourceGun>,
    images: HashMap<String, Handle<Image>>,
    root: PathBuf,
    roster_cache: Arc<Mutex<RosterCache>>,
}
// Keep the actor's display-list sprites alive while advancing the source 30 Hz
// timeline. Recreating the entire menu also recreated every text layout.
#[derive(Component)]
pub(crate) struct MenuActorAnimation {
    frames: Vec<Option<(Sprite, Transform)>>,
    /// Leading frames that play once from `start` (Menu.hiredHero "hire").
    intro: usize,
    start: u32,
}
impl MenuActorAnimation {
    fn index(&self, tick: u32) -> usize {
        let since = tick.wrapping_sub(self.start) as usize;
        if since < self.intro {
            since
        } else {
            self.intro + tick as usize % (self.frames.len() - self.intro).max(1)
        }
    }
}

/// Poses of a pointing hand (symbol2553) placed by `matrix`: its clip slides
/// the hand to and fro, mirrored placements slide the other way.
fn hand_poses(matrix: [f32; 6], slide: &[f32], size: Vec2, z: f32) -> Vec<Transform> {
    slide
        .iter()
        .map(|travel| {
            let mut transform = xy(
                matrix[4] + matrix[0] * (travel + size.x * 0.5),
                matrix[5] + matrix[3] * size.y * 0.5,
                z,
            );
            transform.scale = Vec3::new(matrix[0], matrix[3], 1.);
            transform
        })
        .collect()
}
pub(super) fn draw_tutorial_hands(
    commands: &mut Commands,
    ui: &super::OriginalUi,
    tutorial: &str,
    z: f32,
) {
    let (Some(image), Some(hand), Some(screen)) = (
        ui.images.get("tutorial_hand"),
        ui.screens.get("tutorial_hand"),
        ui.screens.get(tutorial),
    ) else {
        return;
    };
    let size = Vec2::new(hand.width, hand.height);
    for matrix in &screen.hands {
        let sprite = Sprite {
            image: image.clone(),
            custom_size: Some(size),
            ..default()
        };
        let frames: Vec<_> = hand_poses(*matrix, &hand.slide, size, z)
            .into_iter()
            .map(|transform| Some((sprite.clone(), transform)))
            .collect();
        let animation = MenuActorAnimation {
            frames,
            intro: 0,
            start: 0,
        };
        let Some(Some((sprite, transform))) = animation
            .frames
            .get(animation.index(ui.animation_tick))
            .cloned()
        else {
            continue;
        };
        commands.spawn((sprite, transform, animation, OriginalUiArt));
    }
}

pub(super) fn draw_unlock_shine(
    commands: &mut Commands,
    image: &Handle<Image>,
    piece: &super::UiScreen,
    tick: u32,
) {
    let center = xy(390.95, 243.4, 120.).translation;
    draw_spinning(commands, image, piece, center, 0, tick);
}
/// A clip that turns `piece` about its pivot, on its first frame at `start`.
pub(super) fn draw_spinning(
    commands: &mut Commands,
    image: &Handle<Image>,
    piece: &super::UiScreen,
    center: Vec3,
    start: u32,
    tick: u32,
) {
    if piece.angles.is_empty() {
        return;
    }
    let size = Vec2::new(piece.width, piece.height);
    let offset = Vec2::new(size.x * 0.5 - piece.pivot[0], piece.pivot[1] - size.y * 0.5);
    let sprite = Sprite {
        image: image.clone(),
        custom_size: Some(size),
        ..default()
    };
    let mut frames: Vec<_> = piece
        .angles
        .iter()
        .map(|angle| {
            let rotation = Quat::from_rotation_z(-angle);
            let translation = center + rotation * offset.extend(0.);
            Some((
                sprite.clone(),
                Transform::from_translation(translation).with_rotation(rotation),
            ))
        })
        .collect();
    // The animation shows frame `tick % len`.
    let count = frames.len();
    frames.rotate_right(start as usize % count);
    let (sprite, transform) = frames[tick as usize % count].as_ref().unwrap().clone();
    commands.spawn((
        sprite,
        transform,
        MenuActorAnimation {
            frames,
            intro: 0,
            start: 0,
        },
        OriginalUiArt,
    ));
}

pub(super) fn animate(
    tick: u32,
    actors: &mut Query<
        (
            &MenuActorAnimation,
            &mut Sprite,
            &mut Transform,
            &mut Visibility,
        ),
        (
            Without<Label>,
            Without<MenuDecoration>,
            Without<NativeButtonVisual>,
        ),
    >,
) {
    for (animation, mut sprite, mut transform, mut visibility) in actors.iter_mut() {
        match &animation.frames[animation.index(tick).min(animation.frames.len() - 1)] {
            Some((frame_sprite, frame_transform)) => {
                *sprite = frame_sprite.clone();
                *transform = *frame_transform;
                *visibility = Visibility::Inherited;
            }
            None => *visibility = Visibility::Hidden,
        }
    }
}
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
pub(super) fn status(status: u32) -> (&'static str, u32, &'static str) {
    match status {
        301..=u32::MAX => ("", 0x00ff66, ""),
        201..=300 => ("TIRED", 0xffcc33, "injured"),
        101..=200 => ("INJURED", 0xff6600, "tired"),
        _ => ("CRITICAL", 0xff3300, "critical"),
    }
}
pub(super) fn rgb(value: u32) -> Color {
    color(
        ((value >> 16) & 255) as f32 / 255.,
        ((value >> 8) & 255) as f32 / 255.,
        (value & 255) as f32 / 255.,
    )
}
impl MenuActors {
    pub(super) fn load(root: &std::path::Path, assets: &AssetServer) -> Option<Self> {
        if !root.join("derived/scripts/menu_actors.json").exists()
            || !root.join("derived/scripts/weapon_variants.json").exists()
        {
            return None;
        }
        let catalog = Self::catalog(root);
        let gun_catalog: GunCatalog = read_json(root.join("derived/scripts/weapon_variants.json"));
        let mut images = HashMap::new();
        for part in catalog
            .body_parts
            .values()
            .chain(catalog.faces.values())
            .chain(catalog.hairs.values())
            .chain(catalog.textures.values())
            .chain(catalog.roster_icons.values())
        {
            images
                .entry(part.texture.clone())
                .or_insert_with(|| assets.load(part.texture.clone()));
        }
        for gun in &gun_catalog.variants {
            for part in std::iter::once(&gun.menu).chain(gun.holster.iter()) {
                images
                    .entry(part.texture.clone())
                    .or_insert_with(|| assets.load(part.texture.clone()));
            }
        }
        Some(Self {
            catalog,
            guns: gun_catalog
                .variants
                .into_iter()
                .map(|gun| ((gun.id.clone(), gun.rarity), gun))
                .collect(),
            sources: gun_catalog
                .weapons
                .into_iter()
                .map(|gun| (gun.id.clone(), gun))
                .collect(),
            images,
            root: root.to_path_buf(),
            roster_cache: Arc::new(Mutex::new(RosterCache::default())),
        })
    }
    fn catalog(root: &std::path::Path) -> Catalog {
        let mut catalog: Catalog = read_json(root.join("derived/scripts/menu_actors.json"));
        if let Ok(bytes) = std::fs::read(root.join("derived/scripts/gameplay_actors.json"))
            && let Ok(extra) = serde_json::from_slice::<Cosmetics>(&bytes)
        {
            catalog.body_parts.extend(extra.body_parts);
            catalog.heads.extend(extra.heads);
            catalog.faces.extend(extra.faces);
            catalog.hairs.extend(extra.hairs);
            catalog.textures.extend(extra.textures);
            catalog.holsters.extend(extra.holsters);
        }
        catalog
    }
    fn sample(
        &self,
        part: &Part,
        m: [f32; 6],
        z: f32,
        tint: Option<&Tint>,
    ) -> Option<(Sprite, Transform)> {
        let image = self.images.get(&part.texture)?;
        let cx = part.width * 0.5 - part.pivot[0];
        let cy = part.height * 0.5 - part.pivot[1];
        let sx = m[0].hypot(m[1]);
        if sx < 0.0001 {
            return None;
        }
        let sy = (m[0] * m[3] - m[1] * m[2]) / sx;
        let mut transform = xy(
            m[4] + m[0] * cx + m[2] * cy,
            m[5] + m[1] * cx + m[3] * cy,
            z,
        );
        transform.scale = Vec3::new(sx, sy, 1.);
        transform.rotation = Quat::from_rotation_z(-m[1].atan2(m[0]));
        let color = tint
            .map(|t| {
                color(
                    (t.mult[0] + t.add[0] / 255.).clamp(0., 1.),
                    (t.mult[1] + t.add[1] / 255.).clamp(0., 1.),
                    (t.mult[2] + t.add[2] / 255.).clamp(0., 1.),
                )
                .with_alpha(t.mult[3].clamp(0., 1.))
            })
            .unwrap_or(Color::WHITE);
        Some((
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::new(part.width, part.height)),
                color,
                ..default()
            },
            transform,
        ))
    }
    #[cfg(test)]
    pub(crate) fn item_weapon_samples(
        &self,
        id: &str,
        rarity: u8,
        origin: [f32; 2],
        z: f32,
    ) -> Option<Vec<(Sprite, Transform)>> {
        let gun = self.guns.get(&(id.into(), rarity))?;
        if gun.item_layers.is_empty() {
            return None;
        }
        let root = [0.964_981, 0., 0., 0.964_981, origin[0], origin[1]];
        gun.item_layers
            .iter()
            .map(|layer| {
                self.sample(
                    &gun.menu,
                    compose(root, layer.matrix),
                    z + layer.depth as f32 * 0.0001,
                    None,
                )
            })
            .collect()
    }
    pub(super) fn roster(
        &self,
        commands: &mut Commands,
        hero: &profile::HeroRecord,
        rect: [f32; 4],
    ) -> bool {
        self.roster_inner(commands, &PortraitAppearance::from(hero), rect, false)
    }
    pub(super) fn postgame_roster(
        &self,
        commands: &mut Commands,
        hero: &profile::HeroRecord,
        rect: [f32; 4],
    ) -> bool {
        let mut appearance = PortraitAppearance::from(hero);
        // Readiness is displayed separately in the results row.
        appearance.status = 400;
        self.roster_inner(commands, &appearance, rect, false)
    }
    /// Hud.head0..4 uses the same symbol2076 as the Heroes roster. Keep the
    /// authored head zoom/crop instead of fitting the whole head into a tile.
    pub(crate) fn hud_roster(
        &self,
        commands: &mut Commands,
        hero: &sfh_core::HeroConfig,
        center: [f32; 2],
    ) -> bool {
        self.roster_inner(
            commands,
            &PortraitAppearance::from(hero),
            [center[0] - 20., center[1] - 20., 40., 40.],
            true,
        )
    }
    fn roster_inner(
        &self,
        commands: &mut Commands,
        hero: &PortraitAppearance,
        rect: [f32; 4],
        hud: bool,
    ) -> bool {
        let frame = hero.head + hero.color.saturating_sub(1);
        let status = hero.status.div_ceil(100).clamp(1, 4);
        let key = format!(
            "{frame}:{}:{}:{}:{status}:{}:{hud}",
            hero.face, hero.skin, hero.hair, hero.class_id
        );
        let Ok(mut cache) = self.roster_cache.lock() else {
            return false;
        };
        let transform = xy(
            rect[0] + rect[2] * 0.5,
            rect[1] + rect[3] * 0.5,
            if hud { 90. } else { 110. },
        );
        let size = Vec2::new(rect[2], rect[3]);
        if let Some(handle) = cache.handles.get(&key) {
            let entity = commands
                .spawn((
                    Sprite {
                        image: handle.clone(),
                        custom_size: Some(size),
                        ..default()
                    },
                    transform,
                ))
                .id();
            if hud {
                commands.entity(entity).insert(OriginalHudArt);
            } else {
                commands.entity(entity).insert(OriginalUiArt);
            }
            return true;
        }
        let Some(pixels) = self.portrait_pixels(hero, &mut cache.pixels, !hud) else {
            return false;
        };
        drop(cache);
        let cache = self.roster_cache.clone();
        commands.queue(move |world: &mut bevy::prelude::World| {
            let image = Image::from_dynamic(
                image::DynamicImage::ImageRgba8(pixels),
                true,
                bevy::asset::RenderAssetUsages::default(),
            );
            let handle = world.resource_mut::<Assets<Image>>().add(image);
            if let Ok(mut cache) = cache.lock() {
                cache.handles.insert(key, handle.clone());
            }
            let entity = world
                .spawn((
                    Sprite {
                        image: handle,
                        custom_size: Some(size),
                        ..default()
                    },
                    transform,
                ))
                .id();
            if hud {
                world.entity_mut(entity).insert(OriginalHudArt);
            } else {
                world.entity_mut(entity).insert(OriginalUiArt);
            }
        });
        true
    }
    #[cfg(test)]
    fn roster_pixels(
        &self,
        hero: &profile::HeroRecord,
        pixels: &mut HashMap<String, image::RgbaImage>,
    ) -> Option<image::RgbaImage> {
        self.portrait_pixels(&PortraitAppearance::from(hero), pixels, true)
    }
    fn portrait_pixels(
        &self,
        hero: &PortraitAppearance,
        pixels: &mut HashMap<String, image::RgbaImage>,
        class: bool,
    ) -> Option<image::RgbaImage> {
        self.portrait_pixels_inner(hero, pixels, class, class, false)
    }
    fn portrait_pixels_inner(
        &self,
        hero: &PortraitAppearance,
        pixels: &mut HashMap<String, image::RgbaImage>,
        class: bool,
        compensate: bool,
        class_glow: bool,
    ) -> Option<image::RgbaImage> {
        let layers = self.catalog.roster_layers.as_ref()?;
        let frame = hero.head + hero.color.saturating_sub(1);
        let status = hero.status.div_ceil(100).clamp(1, 4);
        let mut background = image::RgbaImage::new(120, 120);
        let identity = [1., 0., 0., 1., 0., 0.];
        self.composite(
            &mut background,
            layers.backgrounds.get(&status.to_string())?,
            identity,
            None,
            pixels,
        )?;
        // Only the transparent status background needs this compensation.
        // Keep the source head/outfit RGB and their coverage untouched.
        if compensate {
            for pixel in background.pixels_mut() {
                pixel[3] = flash_background_alpha(pixel[3]);
            }
        }
        let mut foreground = image::RgbaImage::new(120, 120);
        for node in self.catalog.heads.get(&frame.to_string())? {
            if node.visible == Some(false) {
                continue;
            }
            let part = match node.kind.as_str() {
                "face" => self
                    .catalog
                    .faces
                    .get(&format!("{}:{}:{}", node.symbol, hero.face, hero.skin)),
                "hair" => self
                    .catalog
                    .hairs
                    .get(&format!("{}:{}", node.symbol, hero.hair)),
                _ => node
                    .part_id
                    .as_ref()
                    .and_then(|id| self.catalog.textures.get(id)),
            }?;
            self.composite(
                &mut foreground,
                part,
                compose(layers.head_matrix, node.matrix),
                node.color_transform.as_ref(),
                pixels,
            )?;
        }
        if class {
            if class_glow {
                let part = layers.classes.get(&hero.class_id)?;
                let key = format!("hud_class_glow:{}", hero.class_id);
                if !pixels.contains_key(&key) {
                    let source = image::open(self.root.join(&part.texture))
                        .ok()?
                        .into_rgba8();
                    pixels.insert(key.clone(), class_glow_pixels(&source));
                }
                let glow = Part {
                    texture: key,
                    width: part.width + 4.,
                    height: part.height + 4.,
                    pivot: [part.pivot[0] + 2., part.pivot[1] + 2.],
                };
                self.composite(&mut foreground, &glow, layers.class_matrix, None, pixels)?;
            }
            self.composite(
                &mut foreground,
                layers.classes.get(&hero.class_id)?,
                layers.class_matrix,
                None,
                pixels,
            )?;
        }
        let mut mask = image::RgbaImage::new(120, 120);
        self.composite(&mut mask, layers.mask.as_ref()?, identity, None, pixels)?;
        for (pixel, clip) in foreground.pixels_mut().zip(mask.pixels()) {
            pixel[3] = (pixel[3] as u16 * clip[3] as u16 / 255) as u8;
        }
        image::imageops::overlay(&mut background, &foreground, 0, 0);
        Some(background)
    }
    /// Full source2076 HUD card in encoded sRGB. Unlike menu sprites, this
    /// preserves source alpha76 for framebuffer-aware post compositing.
    pub(crate) fn hud_card_pixels(
        &self,
        hero: &sfh_core::HeroConfig,
        selected: bool,
    ) -> Option<Arc<image::RgbaImage>> {
        let appearance = PortraitAppearance::from(hero);
        let key = format!(
            "{}:{}:{}:{}:{}:{}:{}:{selected}",
            appearance.head,
            appearance.color,
            appearance.face,
            appearance.skin,
            appearance.hair,
            appearance.status.div_ceil(100).clamp(1, 4),
            appearance.class_id
        );
        let mut cache = self.roster_cache.lock().ok()?;
        if let Some(pixels) = cache.hud_cards.get(&key) {
            return Some(pixels.clone());
        }
        let mut card =
            self.portrait_pixels_inner(&appearance, &mut cache.pixels, true, false, true)?;
        if selected {
            let selection = "derived/images/ui_panel_hero_selected_tile.png";
            if !cache.pixels.contains_key(selection) {
                cache.pixels.insert(
                    selection.into(),
                    image::open(self.root.join(selection)).ok()?.into_rgba8(),
                );
            }
            let selection = image::imageops::resize(
                &cache.pixels[selection],
                120,
                120,
                image::imageops::FilterType::Triangle,
            );
            image::imageops::overlay(&mut card, &selection, 0, 0);
        }
        let card = Arc::new(card);
        cache.hud_cards.insert(key, card.clone());
        Some(card)
    }
    fn composite(
        &self,
        target: &mut image::RgbaImage,
        part: &Part,
        m: [f32; 6],
        tint: Option<&Tint>,
        pixels: &mut HashMap<String, image::RgbaImage>,
    ) -> Option<()> {
        if !pixels.contains_key(&part.texture) {
            pixels.insert(
                part.texture.clone(),
                image::open(self.root.join(&part.texture))
                    .ok()?
                    .into_rgba8(),
            );
        }
        let source = &pixels[&part.texture];
        let det = m[0] * m[3] - m[1] * m[2];
        if det.abs() < 0.00001 {
            return Some(());
        }
        for (x, y, pixel) in target.enumerate_pixels_mut() {
            let px = (x as f32 + 0.5) / 3. - 20. - m[4];
            let py = (y as f32 + 0.5) / 3. - 20. - m[5];
            let sx = ((m[3] * px - m[2] * py) / det + part.pivot[0]) * source.width() as f32
                / part.width;
            let sy = ((-m[1] * px + m[0] * py) / det + part.pivot[1]) * source.height() as f32
                / part.height;
            if sx < 0. || sy < 0. || sx >= source.width() as f32 || sy >= source.height() as f32 {
                continue;
            }
            let mut sample = *source.get_pixel(sx as u32, sy as u32);
            if let Some(t) = tint {
                for channel in 0..4 {
                    sample[channel] = (sample[channel] as f32 * t.mult[channel] + t.add[channel])
                        .clamp(0., 255.) as u8;
                }
            }
            pixel.blend(&sample);
        }
        Some(())
    }
    pub(super) fn draw_unarmed(
        &self,
        commands: &mut Commands,
        hero: &profile::HeroRecord,
        origin: [f32; 2],
        scale: f32,
        tick: u32,
        levelup_start: Option<u32>,
    ) -> bool {
        self.draw_inner(
            commands,
            None,
            hero,
            origin,
            scale,
            tick,
            true,
            108.,
            levelup_start.map(|start| ("levelup", start)),
        )
    }
    pub(super) fn draw(
        &self,
        commands: &mut Commands,
        profile: &profile::Profile,
        hero: &profile::HeroRecord,
        origin: [f32; 2],
        scale: f32,
        tick: u32,
    ) -> bool {
        self.draw_at(commands, profile, hero, origin, scale, tick, 108.)
    }
    /// `draw` with the parts stacked from `base_z`, for pages that layer
    /// several chars (Deploy char3 < char1 < char4 < char2 < char0).
    pub(super) fn draw_at(
        &self,
        commands: &mut Commands,
        profile: &profile::Profile,
        hero: &profile::HeroRecord,
        origin: [f32; 2],
        scale: f32,
        tick: u32,
        base_z: f32,
    ) -> bool {
        self.draw_inner(
            commands,
            Some(profile),
            hero,
            origin,
            scale,
            tick,
            false,
            base_z,
            None,
        )
    }
    /// `draw` led by the one-shot Menu.hiredHero timeline started at `start`.
    pub(super) fn draw_hired(
        &self,
        commands: &mut Commands,
        profile: &profile::Profile,
        hero: &profile::HeroRecord,
        origin: [f32; 2],
        scale: f32,
        tick: u32,
        start: u32,
    ) -> bool {
        let pose = if hero.class_id == "gun" {
            "hire_akimbo"
        } else {
            "hire"
        };
        self.draw_inner(
            commands,
            Some(profile),
            hero,
            origin,
            scale,
            tick,
            false,
            108.,
            Some((pose, start)),
        )
    }
    fn draw_inner(
        &self,
        commands: &mut Commands,
        profile: Option<&profile::Profile>,
        hero: &profile::HeroRecord,
        origin: [f32; 2],
        scale: f32,
        tick: u32,
        unarmed: bool,
        base_z: f32,
        intro: Option<(&str, u32)>,
    ) -> bool {
        let body = hero.body as u32 + hero.color.saturating_sub(1) as u32;
        let head = hero.head as u32 + hero.color.saturating_sub(1) as u32;
        let primary = hero
            .primary_item
            .and_then(|id| profile.and_then(|p| p.item(id)));
        let secondary = hero
            .secondary_item
            .and_then(|id| profile.and_then(|p| p.item(id)));
        let primary_id = primary
            .map(|item| item.weapon_id.as_str())
            .unwrap_or(profile::default_weapon_id(&hero.class_id, false));
        let secondary_id = secondary
            .map(|item| item.weapon_id.as_str())
            .unwrap_or(profile::default_weapon_id(&hero.class_id, true));
        let readiness = status(hero.status).2;
        let source = self.sources.get(primary_id);
        let pose = if unarmed {
            "idle_post"
        } else if readiness.is_empty() {
            self.catalog
                .weapon_rules
                .get(primary_id)
                .map(|rule| rule.pose.as_str())
                .or_else(|| {
                    source
                        .and_then(|gun| gun.extra.get("frameMenu").and_then(|value| value.as_str()))
                })
                .unwrap_or_else(|| match source.map(|gun| gun.family) {
                    Some(4) => "idle_akimbo",
                    Some(7 | 9 | 10) => "idle_undermount",
                    Some(8) => "idle_launcher",
                    _ => "idle",
                })
        } else {
            readiness
        };
        let Some(looped) = self.catalog.poses.get(pose) else {
            return false;
        };
        if looped.frames.is_empty() {
            return false;
        }
        let lead = intro
            .and_then(|(name, start)| self.catalog.poses.get(name).map(|p| (&p.frames, start)))
            .filter(|(frames, start)| (tick.wrapping_sub(*start) as usize) < frames.len());
        let (intro_len, start) = lead.map_or((0, 0), |(frames, start)| (frames.len(), start));
        let root = [scale, 0., 0., scale.abs(), origin[0], origin[1]];
        let mut frames = Vec::with_capacity(intro_len + looped.frames.len());
        for frame in lead
            .into_iter()
            .flat_map(|(frames, _)| frames.iter())
            .chain(&looped.frames)
        {
            let mut parts = Vec::new();
            let mut draw_part = |part: &Part, matrix, z, tint: Option<&Tint>| {
                parts.push(self.sample(part, matrix, z, tint));
            };
            for node in &frame.nodes {
                if node.visible == Some(false) {
                    continue;
                }
                let matrix = compose(root, node.matrix);
                let z = base_z + node.depth as f32 * 0.001;
                if node.symbol == 2089 {
                    if let Some(part) = self.catalog.textures.get("2089") {
                        draw_part(part, matrix, z, node.color_transform.as_ref());
                    }
                    continue;
                }
                if node.name == "gun" || node.name == "gun2" {
                    if unarmed {
                        continue;
                    }
                    if let Some(gun) = self
                        .guns
                        .get(&(primary_id.into(), primary.map_or(0, |item| item.rarity)))
                    {
                        draw_part(&gun.menu, matrix, z, node.color_transform.as_ref());
                    }
                    continue;
                }
                if node.name == "head" {
                    if let Some(nodes) = self.catalog.heads.get(&head.to_string()) {
                        for sub in nodes {
                            let part = match sub.kind.as_str() {
                                "face" => self
                                    .catalog
                                    .faces
                                    .get(&format!("{}:{}:{}", sub.symbol, hero.face, hero.skin)),
                                "hair" => self
                                    .catalog
                                    .hairs
                                    .get(&format!("{}:{}", sub.symbol, hero.hair))
                                    .or_else(|| {
                                        self.catalog.hairs.get(&format!(
                                            "{}:{}",
                                            sub.symbol,
                                            if matches!(sub.symbol, 1755 | 1776) {
                                                hero.hair.min(12)
                                            } else {
                                                hero.hair
                                            }
                                        ))
                                    }),
                                _ => sub
                                    .part_id
                                    .as_ref()
                                    .and_then(|id| self.catalog.textures.get(id)),
                            };
                            if let Some(part) = part {
                                draw_part(
                                    part,
                                    compose(matrix, sub.matrix),
                                    z + sub.depth as f32 * 0.00001,
                                    sub.color_transform
                                        .as_ref()
                                        .or(node.color_transform.as_ref()),
                                );
                            }
                        }
                    }
                    continue;
                }
                if let Some(part) = self
                    .catalog
                    .body_parts
                    .get(&format!("{}:{body}:{}", node.symbol, hero.skin))
                    .or_else(|| {
                        self.catalog
                            .body_parts
                            .get(&format!("{}:{body}:1", node.symbol))
                    })
                {
                    draw_part(part, matrix, z, node.color_transform.as_ref());
                }
                if unarmed {
                    continue;
                }
                let holster_slot = self
                    .catalog
                    .weapon_rules
                    .get(secondary_id)
                    .map(|rule| rule.secondary_slot.as_str())
                    .or_else(|| {
                        self.sources
                            .get(secondary_id)
                            .and_then(|gun| gun.extra.get("unequip").and_then(|v| v.as_str()))
                    })
                    .unwrap_or_else(|| {
                        if self
                            .sources
                            .get(secondary_id)
                            .is_some_and(|gun| matches!(gun.family, 0 | 2 | 4))
                        {
                            "legup1"
                        } else {
                            "body"
                        }
                    });
                let holster_slot = if holster_slot == "legup1" {
                    "frontLeg"
                } else {
                    holster_slot
                };
                if node.name == holster_slot
                    && let (Some(nodes), Some(gun)) = (
                        self.catalog.holsters.get(&format!("{body}:{holster_slot}")),
                        self.guns
                            .get(&(secondary_id.into(), secondary.map_or(0, |item| item.rarity))),
                    )
                {
                    for sub in nodes {
                        let part = if sub.symbol == 1362 {
                            gun.holster.as_ref().unwrap_or(&gun.menu)
                        } else {
                            &gun.menu
                        };
                        draw_part(
                            part,
                            compose(matrix, sub.matrix),
                            z + if sub.draw_before_parent {
                                -0.0001
                            } else {
                                0.0001
                            },
                            node.color_transform.as_ref(),
                        );
                    }
                }
            }
            frames.push(parts);
        }
        let slots = frames.iter().map(Vec::len).max().unwrap_or(0);
        for slot in 0..slots {
            let samples: Vec<_> = frames
                .iter()
                .map(|frame| frame.get(slot).cloned().flatten())
                .collect();
            let animation = MenuActorAnimation {
                frames: samples,
                intro: intro_len,
                start,
            };
            let current = &animation.frames[animation.index(tick).min(animation.frames.len() - 1)];
            let (sprite, transform) = current.clone().unwrap_or_default();
            commands.spawn((
                sprite,
                transform,
                if current.is_some() {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
                animation,
                OriginalUiArt,
            ));
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tutorial_hand_points_ten_units_to_and_fro_and_mirrors() {
        let catalog: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/derived/scripts/ui.json")).unwrap();
        let screen = |id: &str| -> super::super::UiScreen {
            let found = catalog["screens"].as_array().unwrap();
            let found = found.iter().find(|s| s["id"] == id).unwrap();
            serde_json::from_value(found.clone()).unwrap()
        };
        let hand = screen("tutorial_hand");
        let size = Vec2::new(hand.width, hand.height);
        let counts: Vec<_> = (1..=6)
            .map(|frame| screen(&format!("menu_tutorial_{frame}")).hands.len())
            .collect();
        assert_eq!(counts, [1, 1, 1, 1, 1, 2]);
        // Frame 2 sits right of the HEROES tab and is mirrored.
        let place = screen("menu_tutorial_2").hands[0];
        let poses = hand_poses(place, &hand.slide, size, 0.);
        assert_eq!(poses.len(), 30);
        assert_eq!(poses[0].scale.x, -1.);
        let travel = |i: usize| poses[i].translation.x - poses[0].translation.x;
        assert!((travel(14) - 10.05).abs() < 0.01, "{}", travel(14));
        assert!(
            poses
                .iter()
                .all(|p| p.translation.y == poses[0].translation.y)
        );
    }
    #[test]
    fn hire_intro_plays_once_from_its_start_then_loops_the_idle_pose() {
        let animation = MenuActorAnimation {
            frames: vec![None; 40 + 58],
            intro: 40,
            start: 100,
        };
        assert_eq!(animation.index(100), 0);
        assert_eq!(animation.index(139), 39);
        // Afterwards only the looping idle frames (40..98) are used.
        for tick in 140..400 {
            assert!((40..98).contains(&animation.index(tick)));
        }
    }
    #[test]
    fn source_status_labels_use_original_menu_pose_order() {
        assert_eq!(status(400), ("", 0x00ff66, ""));
        assert_eq!(status(300), ("TIRED", 0xffcc33, "injured"));
        assert_eq!(status(200), ("INJURED", 0xff6600, "tired"));
        assert_eq!(status(100), ("CRITICAL", 0xff3300, "critical"));
    }
    #[test]
    fn nested_source_transforms_preserve_affine_registration() {
        assert_eq!(
            compose([3., 0., 0., 3., 388., 497.], [0., 1., -1., 0., 2., -10.]),
            [0., 3., -3., 0., 394., 467.]
        );
    }
    #[test]
    fn roster_portrait_uses_saved_skin_face_hair_and_clips_to_source_square() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let actors = MenuActors {
            catalog: MenuActors::catalog(&root),
            guns: HashMap::new(),
            sources: HashMap::new(),
            images: HashMap::new(),
            root,
            roster_cache: Arc::new(Mutex::new(RosterCache::default())),
        };
        let mut hero = profile::Profile::default().heroes[0].clone();
        hero.head = 81;
        hero.color = 3;
        hero.face = 3;
        hero.hair = 13;
        hero.skin = 1;
        let mut pixels = HashMap::new();
        let light = actors.roster_pixels(&hero, &mut pixels).unwrap();
        hero.skin = 8;
        let dark = actors.roster_pixels(&hero, &mut pixels).unwrap();
        assert_eq!(dark.dimensions(), (120, 120));
        assert!(
            light
                .pixels()
                .zip(dark.pixels())
                .filter(|(a, b)| a != b)
                .count()
                > 100,
            "saved skin8 must not reuse Wesley's baked skin2 portrait"
        );
        hero.name = "A different name".into();
        assert_eq!(
            actors.roster_pixels(&hero, &mut pixels).unwrap(),
            dark,
            "portrait appearance must be independent of hero name"
        );
        hero.status = 100;
        assert_ne!(
            actors.roster_pixels(&hero, &mut pixels).unwrap(),
            dark,
            "source readiness background remains visible"
        );
        for class in sfh_core::ClassId::ALL {
            hero.class_id = class.id().into();
            hero.head = class.frames()[0] as u16;
            assert!(
                actors.roster_pixels(&hero, &mut pixels).is_some(),
                "{}",
                class.id()
            );
        }
        hero.head = 241;
        hero.color = 1;
        assert!(
            actors.roster_pixels(&hero, &mut pixels).is_some(),
            "source named heroes keep their own head"
        );
    }
    #[test]
    fn status_background_compensates_linear_blending_without_recoloring_the_head() {
        assert_eq!(flash_background_alpha(0), 0);
        assert_eq!(flash_background_alpha(255), 255);
        let compensated = flash_background_alpha(76) as f32 / 255.;
        let displayed = 1.055 * compensated.powf(1. / 2.4) - 0.055;
        assert!((displayed * 255. - 76.).abs() < 2.);
        let uncompensated = 1.055 * (76_f32 / 255.).powf(1. / 2.4) - 0.055;
        assert!(
            uncompensated * 255. > 140.,
            "linear blend makes the source fill too bright"
        );
    }
    #[test]
    fn hud_portrait_keeps_the_original_cropped_head_registration() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let actors = MenuActors {
            catalog: MenuActors::catalog(&root),
            guns: HashMap::new(),
            sources: HashMap::new(),
            images: HashMap::new(),
            root,
            roster_cache: Arc::new(Mutex::new(RosterCache::default())),
        };
        let hero = sfh_core::HeroConfig {
            head_frame: 81,
            color: 1,
            face: 1,
            skin: 1,
            hair: 1,
            ..default()
        };
        let actual = actors
            .portrait_pixels(&PortraitAppearance::from(&hero), &mut HashMap::new(), false)
            .unwrap();
        // Independent source2076 raster: the full clip was flattened by the
        // converter, whereas the runtime composes separate face/hair layers.
        let part = &actors.catalog.roster_icons["81:4"];
        let source = image::open(actors.root.join(&part.texture))
            .unwrap()
            .into_rgba8();
        let mut compared = 0u32;
        let mut difference = 0u64;
        for (x, y, pixel) in actual.enumerate_pixels() {
            // Exclude the source class glyph at bottom left (drawn separately
            // in HUD so its black GlowFilter remains available).
            if x < 48 && y > 66 {
                continue;
            }
            let sx = ((x as f32 + 0.5) / 3. - 20. + part.pivot[0]) * 3.;
            let sy = ((y as f32 + 0.5) / 3. - 20. + part.pivot[1]) * 3.;
            let reference = source.get_pixel(sx as u32, sy as u32);
            if pixel[3] == 255 && reference[3] == 255 {
                compared += 1;
                for channel in 0..3 {
                    difference += pixel[channel].abs_diff(reference[channel]) as u64;
                }
            }
        }
        assert!(compared > 2000, "the original head fills the cropped tile");
        assert!(
            difference as f64 / ((compared * 3) as f64) < 12.,
            "head art must retain the source colours and registration"
        );
    }
    #[test]
    fn item_weapon_preserves_source_single_and_dual_layers_and_native_geometry() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let guns: GunCatalog = read_json(root.join("derived/scripts/weapon_variants.json"));
        let mut actors = MenuActors {
            catalog: MenuActors::catalog(&root),
            guns: guns
                .variants
                .into_iter()
                .map(|gun| ((gun.id.clone(), gun.rarity), gun))
                .collect(),
            sources: HashMap::new(),
            images: HashMap::new(),
            root,
            roster_cache: Arc::new(Mutex::new(RosterCache::default())),
        };
        for id in ["XM8A1", "BM9"] {
            let gun = &actors.guns[&(id.into(), 0)];
            actors
                .images
                .insert(gun.menu.texture.clone(), Handle::default());
        }
        let single = actors
            .item_weapon_samples("XM8A1", 0, [125., 175.], 110.)
            .unwrap();
        let dual = actors
            .item_weapon_samples("BM9", 0, [125., 175.], 110.)
            .unwrap();
        assert_eq!(single.len(), 1);
        assert_eq!(dual.len(), 2);
        let gun = &actors.guns[&("BM9".into(), 0)];
        assert_eq!(gun.item_layers[0].instance, "gun2");
        assert_eq!(gun.item_layers[1].instance, "gun");
        for (sprite, _) in &dual {
            assert_eq!(
                sprite.custom_size,
                Some(Vec2::new(gun.menu.width, gun.menu.height))
            );
        }
        assert!(dual[0].1.translation.z < dual[1].1.translation.z);
        assert!(dual[0].1.rotation.z > 0. && dual[1].1.rotation.z < 0.);
        // A source registration change must move the drawn gun accordingly,
        // proving ItemBox metadata is used rather than a card-fit heuristic.
        actors.guns.get_mut(&("BM9".into(), 0)).unwrap().item_layers[0].matrix[4] += 10.;
        let shifted = actors
            .item_weapon_samples("BM9", 0, [125., 175.], 110.)
            .unwrap();
        assert!((shifted[0].1.translation.x - dual[0].1.translation.x - 9.64981).abs() < 0.001);
        assert_eq!(shifted[1].1, dual[1].1);
        actors
            .guns
            .get_mut(&("BM9".into(), 0))
            .unwrap()
            .item_layers
            .clear();
        assert!(
            actors
                .item_weapon_samples("BM9", 0, [125., 175.], 110.)
                .is_none()
        );
    }
}
