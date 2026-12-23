//! Status.as filter stack, rasterised over the complete UnitMC alpha mask.
//!
//! Quality-1 blur uses one separable box pass, with source-pixel blur width.
//! Colour, alpha, blur extent, strength, inner/outer flags and filter order
//! follow Status.EnterFrame, with a tighter edge for the team buffs.
use super::*;
use image::Pixel;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct GlowFilter {
    color: [u8; 3],
    alpha: f32,
    blur: f32,
    strength: f32,
    inner: bool,
    horizontal_blur: bool,
    /// Inner BevelFilter light angle in degrees: `color` on the lit edge,
    /// half black on the other, 7px apart.
    bevel: Option<f32>,
}

fn filter(color: u32, alpha: f32, blur: f32, strength: f32, inner: bool) -> GlowFilter {
    GlowFilter {
        color: [(color >> 16) as u8, (color >> 8) as u8, color as u8],
        alpha: alpha.clamp(0., 1.),
        blur,
        strength,
        inner,
        horizontal_blur: false,
        bevel: None,
    }
}

/// Guns.as:582-585, pushed by each shot for one frame: BevelFilter(7,
/// aimRoation + 90, highlight, 1, 0, 0.5, 10, 10, 1, 1). `aim` is in degrees
/// from the x axis (source rotation - 90), so the muzzle side lights up.
pub(super) fn fire_flash(aim: f32, bright: bool) -> GlowFilter {
    GlowFilter {
        bevel: Some(aim + 180.),
        ..filter(if bright { 0xffffcc } else { 0xffff99 }, 1., 10., 1., true)
    }
}

/// Status.as uses an inner GlowFilter with alpha 0.8, width 10 and strength 1.
fn team_buff_filter(color: u32) -> GlowFilter {
    // Concentrate the glow at the silhouette for a readable rim at match scale.
    filter(color, 0.8, 5., 1.35, true)
}

/// Ordered pushes to Unit.MCfilters, Status.as:657-1050.
fn filters(
    status: &sfh_core::StatusEffects,
    armor: f32,
    armor_max: f32,
    juggernaut: bool,
    graph_glow: bool,
) -> Vec<GlowFilter> {
    let on = |ticks: u32| ticks > 10 || ticks % 2 == 1;
    let mut result = Vec::new();
    let mut elemental = |ticks, inner_color, outer_color| {
        if !on(ticks) {
            return;
        }
        if graph_glow {
            result.push(filter(inner_color, 1., 20., 1.5, true));
            result.push(filter(outer_color, 1., 5., 1., false));
        } else {
            result.push(filter(inner_color, 1., 10., 1.5, false));
        }
    };
    elemental(status.rage_ticks, 0xffff00, 0xff0000);
    elemental(status.fire, 0xffb600, 0xffb600);
    elemental(status.acid, 0xaccc00, 0xaccc00);
    elemental(status.ice, 0xccffff, 0xccffff);
    elemental(status.zap, 0x6666ff, 0x6666ff);
    elemental(status.crap, 0x996600, 0x996600);
    if armor > 0. {
        let ratio = armor / armor_max.max(1.);
        if graph_glow {
            result.push(filter(0xffffff, ratio, 10., 1., true));
            result.push(filter(0xffffff, ratio + 0.5, 4., 1., false));
        } else {
            result.push(filter(0xffffff, armor / 120. + 0.5, 10., 1.5, false));
        }
    }
    if status.dodge > 0 {
        result.push(GlowFilter {
            horizontal_blur: true,
            ..filter(0, 0., 5., 1., false)
        });
    }
    if juggernaut {
        result.push(filter(0xff0000, 1., 8., 2., false));
    }
    for (ticks, color) in [(status.crit_boost, 0xff0000), (status.aim_boost, 0xffff00)] {
        if on(ticks) {
            result.push(team_buff_filter(color));
        }
    }
    // Rapid Regen owns the green rim. When Critical Boost is also active,
    // retain its red rim and show Regen through its own particle clip.
    if status.crit_boost == 0 && on(status.regen_boost) {
        result.push(team_buff_filter(0x00ff00));
    }
    result
}

struct PoseMask {
    alpha: image::GrayImage,
    color: image::RgbaImage,
    center: [f32; 2],
    size: Vec2,
    density: f32,
}

/// Inverse-transform all part coverage into one mask. Taking the union
/// before filtering prevents false outlines at elbows, necks or overlaps.
fn pose_mask(
    parts: &[Placement],
    textures: &HashMap<String, Handle<Image>>,
    images: &Assets<Image>,
    anchor: [f32; 2],
    padding: f32,
    opacity: f32,
) -> Option<PoseMask> {
    let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for part in parts {
        for x in [-part.part.pivot[0], part.part.width - part.part.pivot[0]] {
            for y in [-part.part.pivot[1], part.part.height - part.part.pivot[1]] {
                let p = point(part.matrix, [x, y]);
                bounds[0] = bounds[0].min(p[0]);
                bounds[1] = bounds[1].min(p[1]);
                bounds[2] = bounds[2].max(p[0]);
                bounds[3] = bounds[3].max(p[1]);
            }
        }
    }
    if !bounds.iter().all(|v| v.is_finite()) {
        return None;
    }
    // UnitMC's rappel rope can extend far off-screen. Bound CPU work while
    // retaining the complete normal actor/weapon pose and its filter margin.
    bounds[0] = (bounds[0] - padding).floor().max(anchor[0] - 240.);
    bounds[1] = (bounds[1] - padding).floor().max(anchor[1] - 360.);
    bounds[2] = (bounds[2] + padding).ceil().min(anchor[0] + 240.);
    bounds[3] = (bounds[3] + padding).ceil().min(anchor[1] + 120.);
    let size = Vec2::new(bounds[2] - bounds[0], bounds[3] - bounds[1]);
    if size.min_element() <= 0. {
        return None;
    }
    let density = 2_f32.min(640. / size.max_element());
    let (width, height) = (
        (size.x * density).ceil() as u32,
        (size.y * density).ceil() as u32,
    );
    let mut alpha = image::GrayImage::new(width, height);
    let mut color = image::RgbaImage::new(width, height);
    let mut ordered: Vec<_> = parts.iter().collect();
    ordered.sort_by(|a, b| a.z.total_cmp(&b.z));
    for part in ordered {
        let source = images.get(textures.get(&part.part.texture)?)?;
        let data = source.data.as_ref()?;
        let sw = source.width();
        let sh = source.height();
        let m = part.matrix;
        let det = m[0] * m[3] - m[1] * m[2];
        let paint = part.color.to_srgba();
        if det.abs() < 0.00001 {
            continue;
        }
        // Per-part bounding box avoids scanning the entire actor canvas for
        // every finger/weapon part.
        let corners = [
            point(m, [-part.part.pivot[0], -part.part.pivot[1]]),
            point(
                m,
                [part.part.width - part.part.pivot[0], -part.part.pivot[1]],
            ),
            point(
                m,
                [-part.part.pivot[0], part.part.height - part.part.pivot[1]],
            ),
            point(
                m,
                [
                    part.part.width - part.part.pivot[0],
                    part.part.height - part.part.pivot[1],
                ],
            ),
        ];
        let span = |axis: usize, lower: bool| {
            let edge = corners.iter().map(|p| p[axis]).fold(
                if lower { f32::MAX } else { f32::MIN },
                |a, b| {
                    if lower { a.min(b) } else { a.max(b) }
                },
            );
            let pixel = (edge - bounds[axis]) * density;
            (if lower { pixel.floor() } else { pixel.ceil() }).max(0.) as u32
        };
        for y in span(1, true).min(height)..span(1, false).min(height) {
            for x in span(0, true).min(width)..span(0, false).min(width) {
                let px = bounds[0] + (x as f32 + 0.5) / density - m[4];
                let py = bounds[1] + (y as f32 + 0.5) / density - m[5];
                let sx = ((m[3] * px - m[2] * py) / det + part.part.pivot[0]) / part.part.width
                    * sw as f32;
                let sy = ((-m[1] * px + m[0] * py) / det + part.part.pivot[1]) / part.part.height
                    * sh as f32;
                if sx < 0. || sy < 0. || sx >= sw as f32 || sy >= sh as f32 {
                    continue;
                }
                let pixel_index = ((sy as u32 * sw + sx as u32) * 4) as usize;
                let source_alpha = *data.get(pixel_index + 3)? as f32;
                let local_alpha = (paint.alpha / opacity.max(0.00001)).clamp(0., 1.);
                let a = (source_alpha * local_alpha).round() as u16;
                if a == 0 {
                    continue;
                }
                let dest = &mut alpha.get_pixel_mut(x, y)[0];
                *dest = (255 - (255 - *dest as u16) * (255 - a) / 255) as u8;
                // Alpha from cloak is applied once to the complete filtered
                // actor when submitted, rather than once per overlapping part.
                let sample = image::Rgba([
                    (data[pixel_index] as f32 * paint.red).round() as u8,
                    (data[pixel_index + 1] as f32 * paint.green).round() as u8,
                    (data[pixel_index + 2] as f32 * paint.blue).round() as u8,
                    a as u8,
                ]);
                if a == 255 {
                    *color.get_pixel_mut(x, y) = sample;
                } else {
                    color.get_pixel_mut(x, y).blend(&sample);
                }
            }
        }
    }
    Some(PoseMask {
        alpha,
        color,
        center: [(bounds[0] + bounds[2]) * 0.5, (bounds[1] + bounds[3]) * 0.5],
        size,
        density,
    })
}

/// Quality-1 blur: one separable box pass. Sliding sums keep the cost
/// independent of radius, with zero coverage beyond the padded canvas.
fn box_blur(source: &image::GrayImage, blur: f32, density: f32) -> image::GrayImage {
    let radius = (blur * density * 0.5).round().max(1.) as i32;
    let length = (radius * 2 + 1) as u32;
    let (width, height) = source.dimensions();
    let mut horizontal = image::GrayImage::new(width, height);
    for y in 0..height {
        let mut sum: u32 = (0..=radius.min(width as i32 - 1))
            .map(|x| source.get_pixel(x as u32, y)[0] as u32)
            .sum();
        for x in 0..width as i32 {
            horizontal.put_pixel(x as u32, y, image::Luma([(sum / length) as u8]));
            if x - radius >= 0 {
                sum -= source.get_pixel((x - radius) as u32, y)[0] as u32;
            }
            if x + radius + 1 < width as i32 {
                sum += source.get_pixel((x + radius + 1) as u32, y)[0] as u32;
            }
        }
    }
    let mut result = image::GrayImage::new(width, height);
    for x in 0..width {
        let mut sum: u32 = (0..=radius.min(height as i32 - 1))
            .map(|y| horizontal.get_pixel(x, y as u32)[0] as u32)
            .sum();
        for y in 0..height as i32 {
            result.put_pixel(x, y as u32, image::Luma([(sum / length) as u8]));
            if y - radius >= 0 {
                sum -= horizontal.get_pixel(x, (y - radius) as u32)[0] as u32;
            }
            if y + radius + 1 < height as i32 {
                sum += horizontal.get_pixel(x, (y + radius + 1) as u32)[0] as u32;
            }
        }
    }
    result
}
/// BlurFilter(5,0,1): horizontal only, using premultiplied channels so
/// transparent padding cannot create a black fringe.
fn dodge_blur(source: &image::RgbaImage, density: f32) -> image::RgbaImage {
    let radius = (5. * density * 0.5).round().max(1.) as i32;
    let length = (radius * 2 + 1) as f32;
    let mut output = image::RgbaImage::new(source.width(), source.height());
    for y in 0..source.height() {
        let mut sum = [0_f32; 4];
        let accumulate = |sum: &mut [f32; 4], sx: i32, sign: f32| {
            let pixel = source.get_pixel(sx as u32, y);
            let alpha = pixel[3] as f32 / 255.;
            for channel in 0..3 {
                sum[channel] += pixel[channel] as f32 * alpha * sign;
            }
            sum[3] += alpha * sign;
        };
        for sx in 0..=radius.min(source.width() as i32 - 1) {
            accumulate(&mut sum, sx, 1.);
        }
        for x in 0..source.width() as i32 {
            if sum[3] > 0. {
                let dest = output.get_pixel_mut(x as u32, y);
                for channel in 0..3 {
                    dest[channel] = (sum[channel] / sum[3]).round() as u8;
                }
                dest[3] = (sum[3] / length * 255.).round() as u8;
            }
            if x - radius >= 0 {
                accumulate(&mut sum, x - radius, -1.);
            }
            if x + radius + 1 < source.width() as i32 {
                accumulate(&mut sum, x + radius + 1, 1.);
            }
        }
    }
    output
}

/// Execute the ordered filter list on the already composited UnitMC. Each
/// outer glow updates alpha before the next filter; inner glows preserve
/// coverage and blend only the blurred inner edge in encoded source colour.
fn filtered_pixels(mask: &PoseMask, filters: &[GlowFilter]) -> image::RgbaImage {
    let mut current = mask.color.clone();
    let mut revision = 0u32;
    let mut blurs = HashMap::<(u32, u32), image::GrayImage>::new();
    for spec in filters {
        if spec.horizontal_blur {
            current = dodge_blur(&current, mask.density);
            revision += 1;
            continue;
        }
        let blurred = blurs
            .entry((spec.blur.to_bits(), revision))
            .or_insert_with(|| {
                let alpha = if revision == 0 {
                    mask.alpha.clone()
                } else {
                    image::GrayImage::from_fn(current.width(), current.height(), |x, y| {
                        image::Luma([current.get_pixel(x, y)[3]])
                    })
                };
                box_blur(&alpha, spec.blur, mask.density)
            });
        if let Some(angle) = spec.bevel {
            let (sin, cos) = angle.to_radians().sin_cos();
            let shift = 7. * mask.density;
            let (dx, dy) = ((cos * shift).round() as i32, (sin * shift).round() as i32);
            let at = |x: i32, y: i32| {
                u32::try_from(x)
                    .ok()
                    .zip(u32::try_from(y).ok())
                    .and_then(|(x, y)| blurred.get_pixel_checked(x, y))
                    .map_or(0., |p| p[0] as f32 / 255.)
            };
            for (x, y, pixel) in current.enumerate_pixels_mut() {
                if pixel[3] == 0 {
                    continue;
                }
                let (x, y) = (x as i32, y as i32);
                // Positive on the edge the light comes from.
                let slope = (at(x + dx, y + dy) - at(x - dx, y - dy)) * spec.strength;
                let (tint, mix) = if slope > 0. {
                    (spec.color, slope.min(1.) * spec.alpha)
                } else {
                    ([0; 3], (-slope).min(1.) * 0.5)
                };
                for channel in 0..3 {
                    pixel[channel] = (pixel[channel] as f32 * (1. - mix)
                        + tint[channel] as f32 * mix)
                        .round() as u8;
                }
            }
            continue;
        }
        for (x, y, pixel) in current.enumerate_pixels_mut() {
            let blur = blurred.get_pixel(x, y)[0] as f32 / 255.;
            if spec.inner {
                if pixel[3] == 0 {
                    continue;
                }
                let mix = ((1. - blur) * spec.strength * spec.alpha).clamp(0., 1.);
                if mix == 0. {
                    continue;
                }
                for channel in 0..3 {
                    pixel[channel] = (pixel[channel] as f32 * (1. - mix)
                        + spec.color[channel] as f32 * mix)
                        .round() as u8;
                }
            } else {
                if pixel[3] == 255 {
                    continue;
                }
                let alpha = (blur * spec.strength * spec.alpha).clamp(0., 1.);
                if alpha == 0. {
                    continue;
                }
                let original = *pixel;
                *pixel = image::Rgba([
                    spec.color[0],
                    spec.color[1],
                    spec.color[2],
                    (alpha * 255.).round() as u8,
                ]);
                pixel.blend(&original);
            }
        }
        if !spec.inner {
            revision += 1;
        }
    }
    current
}

#[derive(Default)]
pub(crate) struct PoseFilterCache {
    tick: Option<u64>,
    filters: Vec<GlowFilter>,
    handle: Option<Handle<Image>>,
    offset: [f32; 2],
    size: Vec2,
    pose: u64,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    cache: &mut PoseFilterCache,
    tick: u64,
    status: &sfh_core::StatusEffects,
    armor: f32,
    armor_max: f32,
    juggernaut: bool,
    graph_glow: bool,
    flash: Option<GlowFilter>,
    parts: &[Placement],
    textures: &HashMap<String, Handle<Image>>,
    images: &mut Assets<Image>,
    anchor: [f32; 2],
    opacity: f32,
) -> (Vec<(Sprite, Transform)>, bool) {
    // shoot() runs before Status.EnterFrame pushes its filters.
    let mut filters = filters(status, armor, armor_max, juggernaut, graph_glow);
    filters.splice(0..0, flash);
    if filters.is_empty() || opacity <= 0. {
        return (Vec::new(), false);
    }
    use std::hash::{Hash, Hasher};
    let mut signature = std::collections::hash_map::DefaultHasher::new();
    for part in parts {
        part.part.texture.hash(&mut signature);
        for value in part.matrix[..4].iter().copied().chain([
            part.matrix[4] - anchor[0],
            part.matrix[5] - anchor[1],
            part.color.alpha(),
        ]) {
            value.to_bits().hash(&mut signature);
        }
    }
    let pose = signature.finish();
    if cache.tick != Some(tick) || cache.filters != filters || cache.pose != pose {
        // Each outer filter expands the image used by subsequent filters.
        let padding = filters
            .iter()
            .filter(|f| !f.inner)
            .map(|f| f.blur * 0.5)
            .sum::<f32>()
            + 4.;
        let Some(mask) = pose_mask(parts, textures, images, anchor, padding, opacity) else {
            return (Vec::new(), false);
        };
        let pixels = filtered_pixels(&mask, &filters);
        let image = Image::from_dynamic(
            image::DynamicImage::ImageRgba8(pixels),
            true,
            bevy::asset::RenderAssetUsages::default(),
        );
        if let Some(handle) = &cache.handle {
            if let Some(mut stored) = images.get_mut(handle) {
                *stored = image;
            }
        } else {
            cache.handle = Some(images.add(image));
        }
        cache.tick = Some(tick);
        cache.filters = filters;
        cache.pose = pose;
        cache.offset = [mask.center[0] - anchor[0], mask.center[1] - anchor[1]];
        cache.size = mask.size;
    }
    let front = parts.iter().map(|p| p.z).fold(f32::MIN, f32::max);
    let Some(image) = cache.handle.as_ref() else {
        return (Vec::new(), false);
    };
    (
        vec![(
            Sprite {
                image: image.clone(),
                custom_size: Some(cache.size),
                color: Color::WHITE.with_alpha(opacity),
                ..default()
            },
            xy(
                anchor[0] + cache.offset[0],
                anchor[1] + cache.offset[1],
                front,
            ),
        )],
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_filters_stack_with_exact_colors_armor_and_graphics_branches() {
        let mut status = sfh_core::StatusEffects::default();
        status.rage_ticks = 60;
        status.fire = 60;
        status.acid = 60;
        status.ice = 60;
        status.zap = 60;
        status.crit_boost = 60;
        status.aim_boost = 60;
        status.regen_boost = 60;
        let high = filters(&status, 30., 120., true, true);
        assert_eq!(high.len(), 15);
        assert_eq!(high[0], filter(0xffff00, 1., 20., 1.5, true));
        assert_eq!(high[1], filter(0xff0000, 1., 5., 1., false));
        assert_eq!(high[2].color, [255, 182, 0]);
        assert_eq!(high[4].color, [172, 204, 0]);
        assert_eq!(high[6].color, [204, 255, 255]);
        assert_eq!(high[8].color, [102, 102, 255]);
        assert_eq!(high[10], filter(0xffffff, 0.25, 10., 1., true));
        assert_eq!(high[11], filter(0xffffff, 0.75, 4., 1., false));
        assert_eq!(high[12], filter(0xff0000, 1., 8., 2., false));
        assert_eq!(
            high[13..],
            [team_buff_filter(0xff0000), team_buff_filter(0xffff00),]
        );
        let low = filters(&status, 30., 120., false, false);
        assert_eq!(low.len(), 8);
        assert_eq!(low[0], filter(0xffff00, 1., 10., 1.5, false));
        assert_eq!(low[5], filter(0xffffff, 0.75, 10., 1.5, false));
        status.crap = 60;
        status.dodge = 20;
        let complete = filters(&status, 30., 120., true, true);
        assert_eq!(complete[10].color, [153, 102, 0]);
        assert!(complete[14].horizontal_blur);
        assert_eq!(complete[15], filter(0xff0000, 1., 8., 2., false));
    }
    fn square_mask() -> PoseMask {
        let mut alpha = image::GrayImage::new(80, 80);
        let mut color = image::RgbaImage::new(80, 80);
        for y in 15..65 {
            for x in 15..65 {
                alpha.put_pixel(x, y, image::Luma([255]));
                color.put_pixel(x, y, image::Rgba([70, 100, 120, 255]));
            }
        }
        PoseMask {
            alpha,
            color,
            center: [0.; 2],
            size: Vec2::splat(80.),
            density: 1.,
        }
    }
    #[test]
    fn buff_inner_glow_stays_close_to_the_silhouette() {
        let result = filtered_pixels(&square_mask(), &[team_buff_filter(0x00ff00)]);
        assert_eq!(result.get_pixel(10, 40)[3], 0);
        assert_eq!(result.get_pixel(16, 40)[3], 255);
        assert!(result.get_pixel(15, 40)[1] > 155);
        assert!(result.get_pixel(16, 40)[1] < result.get_pixel(15, 40)[1]);
        assert_eq!(result.get_pixel(18, 40).0, [70, 100, 120, 255]);
        assert_eq!(result.get_pixel(40, 40).0, [70, 100, 120, 255]);
    }
    #[test]
    fn elements_and_buffs_coexist_and_blink_independently() {
        let mut status = sfh_core::StatusEffects::default();
        status.fire = 9;
        status.crit_boost = 8;
        assert_eq!(filters(&status, 0., 100., false, true).len(), 2);
        status.crit_boost = 9;
        assert_eq!(filters(&status, 0., 100., false, true).len(), 3);
        status.fire = 8;
        assert_eq!(
            filters(&status, 0., 100., false, true),
            vec![team_buff_filter(0xff0000)]
        );
        status.regen_boost = 60;
        assert_eq!(filters(&status, 0., 100., false, true).len(), 1);
        status.crit_boost = 0;
        assert_eq!(
            filters(&status, 0., 100., false, true),
            vec![team_buff_filter(0x00ff00)]
        );
    }
    #[test]
    fn outer_glow_expands_alpha_for_the_next_filter_and_preserves_original_center() {
        let first = filtered_pixels(&square_mask(), &[filter(0xffb600, 1., 5., 1., false)]);
        assert!(first.get_pixel(14, 40)[3] > first.get_pixel(12, 40)[3]);
        assert!(first.get_pixel(12, 40)[3] > 0);
        assert_eq!(first.get_pixel(40, 40).0, [70, 100, 120, 255]);
        let second = filtered_pixels(
            &square_mask(),
            &[
                filter(0xffb600, 1., 5., 1., false),
                filter(0x6666ff, 1., 5., 1., false),
            ],
        );
        assert_eq!(first.get_pixel(10, 40)[3], 0);
        assert!(
            second.get_pixel(10, 40)[3] > 0,
            "later filters operate on expanded coverage"
        );
        let reversed = filtered_pixels(
            &square_mask(),
            &[
                filter(0x6666ff, 1., 5., 1., false),
                filter(0xffb600, 1., 5., 1., false),
            ],
        );
        assert_ne!(
            second.get_pixel(13, 40),
            reversed.get_pixel(13, 40),
            "filter order must change the rendered stack"
        );
    }
    fn joined_parts() -> (
        Vec<Placement>,
        HashMap<String, Handle<Image>>,
        Assets<Image>,
    ) {
        let mut images = Assets::<Image>::default();
        let texture = images.add(Image::from_dynamic(
            image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
                24,
                30,
                image::Rgba([70, 100, 120, 255]),
            )),
            true,
            bevy::asset::RenderAssetUsages::default(),
        ));
        let part = Part {
            texture: "part".into(),
            width: 24.,
            height: 30.,
            pivot: [0.; 2],
        };
        let parts = [0., 24.]
            .into_iter()
            .enumerate()
            .map(|(index, x)| Placement {
                part: part.clone(),
                matrix: [1., 0., 0., 1., x, 0.],
                z: index as f32,
                color: Color::WHITE,
            })
            .collect();
        (parts, HashMap::from([("part".into(), texture)]), images)
    }
    #[test]
    fn connected_pose_has_no_false_glow_seam_and_reuses_image_handle() {
        let (parts, textures, mut images) = joined_parts();
        let mask = pose_mask(&parts, &textures, &images, [0.; 2], 22., 1.).unwrap();
        let result = filtered_pixels(&mask, &[team_buff_filter(0x00ff00)]);
        let x = ((24. - mask.center[0] + mask.size.x * 0.5) * mask.density) as u32;
        let y = ((15. - mask.center[1] + mask.size.y * 0.5) * mask.density) as u32;
        assert_eq!(
            result.get_pixel(x, y).0,
            [70, 100, 120, 255],
            "joined limbs must not outline their shared edge"
        );
        let mut cache = PoseFilterCache::default();
        let mut status = sfh_core::StatusEffects::default();
        status.fire = 60;
        let (first, replaces) = render(
            &mut cache,
            1,
            &status,
            0.,
            100.,
            false,
            true,
            None,
            &parts,
            &textures,
            &mut images,
            [0.; 2],
            1.,
        );
        assert!(replaces);
        assert_eq!(first.len(), 1);
        let count = images.len();
        for tick in 2..12 {
            let (next, _) = render(
                &mut cache,
                tick,
                &status,
                0.,
                100.,
                false,
                true,
                None,
                &parts,
                &textures,
                &mut images,
                [0.; 2],
                1.,
            );
            assert_eq!(next[0].0.image, first[0].0.image);
            assert_eq!(
                images.len(),
                count,
                "each actor owns one fixed filter image slot"
            );
        }
    }
    #[test]
    fn a_shot_lights_the_muzzle_side_and_shades_the_back() {
        // Aiming right: the right edge takes the highlight colour.
        let flash = fire_flash(0., true);
        assert_eq!(flash.color, [255, 255, 204]);
        let result = filtered_pixels(&square_mask(), &[flash]);
        assert!(result.get_pixel(63, 40)[0] > 150);
        assert!(result.get_pixel(16, 40)[0] < 60);
        assert_eq!(result.get_pixel(40, 40).0, [70, 100, 120, 255]);
        assert_eq!(result.get_pixel(10, 40)[3], 0, "inner: no halo");
    }
    #[test]
    fn dodge_blurs_whole_actor_horizontally_without_dark_fringe() {
        let mut source = image::RgbaImage::new(25, 25);
        source.put_pixel(12, 12, image::Rgba([255, 128, 32, 255]));
        let blurred = dodge_blur(&source, 1.);
        assert!(blurred.get_pixel(10, 12)[3] > 0);
        assert_eq!(blurred.get_pixel(12, 10)[3], 0);
        assert_eq!(&blurred.get_pixel(10, 12).0[..3], &[255, 128, 32]);
        assert!(blurred.get_pixel(12, 12)[3] < 255);
    }
}
