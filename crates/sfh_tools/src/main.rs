//! Offline rasterizer for derived assets. Never writes into SFH3_datas.
use std::{error::Error, path::PathBuf};
mod arena;
mod audit;
mod matches;
mod simulation;

fn rasterize(args: &[String]) -> Result<(), Box<dyn Error>> {
    if args.len() != 2 && args.len() != 4 {
        return Err("usage: sfh_tools rasterize input.svg output.png [width height]".into());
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
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
        .ok_or("invalid or oversized raster dimensions")?;
    let transform = resvg::tiny_skia::Transform::from_scale(
        width as f32 / native.width(),
        height as f32 / native.height(),
    );
    resvg::render(&tree, transform, &mut pixmap.as_mut());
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
        _ => Err(format!("usage: sfh_tools rasterize input.svg output.png [width height]\n       sfh_tools simulate assets-directory [ticks] [report.json]\n       sfh_tools audit assets-directory [ticks] [report.json] [mode-id] [map-id]\n       sfh_tools audit-source assets-directory [ticks] [report.json] [mode-id] [map-id]\n       {}", matches::USAGE).into()),
    };
    if let Err(error) = result {
        eprintln!("sfh_tools: {error}");
        std::process::exit(1);
    }
}
