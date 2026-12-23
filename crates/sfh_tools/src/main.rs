//! Offline rasterizer for derived assets. Never writes into SFH3_datas.
use std::{error::Error, path::PathBuf};
mod arena;
mod audit;
mod matches;
mod simulation;

/// Samples per axis for `--seamless`.
const SAMPLES: u32 = 8;

/// Average SAMPLES x SAMPLES premultiplied pixels into one.
fn downsample(source: &resvg::tiny_skia::Pixmap) -> Option<resvg::tiny_skia::Pixmap> {
    let (width, height) = (source.width() / SAMPLES, source.height() / SAMPLES);
    let mut target = resvg::tiny_skia::Pixmap::new(width, height)?;
    let stride = source.width() as usize * 4;
    let samples = SAMPLES as usize;
    for (index, pixel) in target
        .data_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .enumerate()
    {
        let (x, y) = (index % width as usize, index / width as usize);
        let mut sum = [0u32; 4];
        for row in 0..samples {
            let start = (y * samples + row) * stride + x * samples * 4;
            for sample in source.data()[start..start + samples * 4].as_chunks::<4>().0 {
                for (total, channel) in sum.iter_mut().zip(sample) {
                    *total += *channel as u32;
                }
            }
        }
        for (channel, total) in pixel.iter_mut().zip(sum) {
            *channel = ((total + SAMPLES * SAMPLES / 2) / (SAMPLES * SAMPLES)) as u8;
        }
    }
    Some(target)
}

/// `--seamless` draws without per-shape anti-aliasing at 8x and averages the
/// result. Anti-aliasing each shape alone leaves see-through seams where two
/// fills share an edge, which Flash's rasterizer does not.
fn rasterize(args: &[String]) -> Result<(), Box<dyn Error>> {
    let seamless = args.last().is_some_and(|arg| arg == "--seamless");
    let args = &args[..args.len() - seamless as usize];
    if args.len() != 2 && args.len() != 4 {
        return Err(
            "usage: sfh_tools rasterize input.svg output.png [width height] [--seamless]".into(),
        );
    }
    let input = std::fs::canonicalize(&args[0])?;
    let output = PathBuf::from(&args[1]);
    if output
        .components()
        .any(|p| p.as_os_str().eq_ignore_ascii_case("SFH3_datas"))
    {
        return Err("refusing to write into original asset directory SFH3_datas".into());
    }
    let mut options = resvg::usvg::Options {
        resources_dir: input.parent().map(|p| p.to_path_buf()),
        shape_rendering: if seamless {
            resvg::usvg::ShapeRendering::CrispEdges
        } else {
            resvg::usvg::ShapeRendering::default()
        },
        ..Default::default()
    };
    // Use only the original extracted fonts; system substitution would hide missing assets.
    let fonts = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../SFH3_datas/fonts");
    options.fontdb_mut().load_fonts_dir(fonts);
    let data = std::fs::read(&input)?;
    let tree = resvg::usvg::Tree::from_data(&data, &options)?;
    let native = tree.size();
    let (width, height) = if args.len() == 4 {
        (args[2].parse::<u32>()?, args[3].parse::<u32>()?)
    } else {
        let size = native.to_int_size();
        (size.width(), size.height())
    };
    let scale = if seamless { SAMPLES } else { 1 };
    let mut pixmap = width
        .checked_mul(scale)
        .zip(height.checked_mul(scale))
        .and_then(|(width, height)| resvg::tiny_skia::Pixmap::new(width, height))
        .ok_or("invalid or oversized raster dimensions")?;
    let transform = resvg::tiny_skia::Transform::from_scale(
        (width * scale) as f32 / native.width(),
        (height * scale) as f32 / native.height(),
    );
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    if seamless {
        pixmap = downsample(&pixmap).ok_or("invalid or oversized raster dimensions")?;
    }
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    pixmap.save_png(output)?;
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("rasterize") => rasterize(&args[1..]),
        Some("simulate") => simulation::run(&args[1..]),
        Some("matches") => matches::run(&args[1..]),
        Some("replay") => matches::replay(&args[1..]),
        Some("audit") => audit::run(&args[1..]),
        Some("audit-source") => audit::run_source(&args[1..]),
        _ => Err(format!("usage: sfh_tools rasterize input.svg output.png [width height] [--seamless]\n       sfh_tools simulate assets-directory [ticks] [report.json]\n       sfh_tools audit assets-directory [ticks] [report.json] [mode-id] [map-id]\n       sfh_tools audit-source assets-directory [ticks] [report.json] [mode-id] [map-id]\n       {}", matches::USAGE).into()),
    };
    if let Err(error) = result {
        eprintln!("sfh_tools: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seamless_drawing_closes_the_edge_between_two_fills() {
        let folder = std::env::temp_dir().join(format!("sfh-seam-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (svg, png) = (folder.join("part.svg"), folder.join("part.png"));
        std::fs::write(
            &svg,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="4"><path d="M0 0H4.5V4H0Z" fill="#102030"/><path d="M4.5 0H9V4H4.5Z" fill="#405060"/></svg>"##,
        )
        .unwrap();
        let edge = |extra: &[&str]| {
            let mut args = vec![svg.display().to_string(), png.display().to_string()];
            args.extend(extra.iter().map(|arg| arg.to_string()));
            rasterize(&args).unwrap();
            let image = resvg::tiny_skia::Pixmap::load_png(&png).unwrap();
            assert_eq!((image.width(), image.height()), (9, 4));
            image.pixel(4, 2).unwrap().alpha()
        };
        assert!(edge(&[]) < 255, "plain drawing shows the seam");
        assert_eq!(edge(&["--seamless"]), 255);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
