//! Keeps startup memory bounded while the menus load thousands of textures.
//!
//! Files are read whole, inside one poll of their load task.
//! Bevy's default reader wraps every open file in an async pipe with an 8 MiB
//! buffer, and on Windows nothing limits how many are open. The menus request
//! thousands of textures at startup, which committed about 18 GB and aborted
//! the game. Reading synchronously on the I/O pool never leaves a half-read file
//! behind, so the number of open files cannot exceed the number of pool threads.
use bevy::{
    asset::RenderAssetUsages,
    asset::io::{
        AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader,
        VecReader,
    },
    image::ImageLoaderSettings,
    prelude::*,
};
use std::{
    io,
    path::{Path, PathBuf},
};

struct WholeFileReader {
    root: PathBuf,
}

impl WholeFileReader {
    fn load(&self, path: &Path) -> Result<VecReader, AssetReaderError> {
        let path = self.root.join(path);
        match std::fs::read(&path) {
            Ok(bytes) => Ok(VecReader::new(bytes)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Err(AssetReaderError::NotFound(path))
            }
            Err(error) => Err(error.into()),
        }
    }
}

impl AssetReader for WholeFileReader {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        self.load(path)
    }

    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let mut meta = path.as_os_str().to_owned();
        meta.push(".meta");
        self.load(Path::new(&meta))
    }

    /// The game only loads files named in its catalogs, never whole folders.
    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("Folder loading is not supported: {}", path.display()),
        )
        .into())
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        Ok(self.root.join(path).is_dir())
    }
}

// Do not cap uploads with `RenderAssetBytesPerFrame`: with Bevy 0.20.1 that
// left menu plates and map art undrawn in most test runs.

/// Loads a texture that is only drawn: its pixels leave RAM once the GPU has
/// them. Do not use it for textures whose pixels are read on the CPU, such as
/// the actor parts outlined by `gameplay_status`.
pub fn display_texture(assets: &AssetServer, path: impl Into<String>) -> Handle<Image> {
    assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
        })
        .load(path.into())
}

/// Must be added before `DefaultPlugins`, which otherwise installs its own reader.
pub struct WholeFileAssets(pub PathBuf);

impl Plugin for WholeFileAssets {
    fn build(&self, app: &mut App) {
        let root = self.0.clone();
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || Box::new(WholeFileReader { root: root.clone() })),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::tasks::{block_on, poll_once};

    fn reader() -> WholeFileReader {
        WholeFileReader {
            root: PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        }
    }

    #[test]
    fn a_file_is_complete_after_one_poll() {
        let reader = reader();
        let bytes = block_on(poll_once(async {
            let mut file = reader.read(Path::new("Cargo.toml")).await.unwrap();
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes).await.unwrap();
            bytes
        }))
        .expect("reading must not suspend and leave the file open");
        assert_eq!(
            bytes,
            std::fs::read(reader.root.join("Cargo.toml")).unwrap()
        );
    }

    #[test]
    fn missing_files_and_metadata_report_not_found() {
        let reader = reader();
        assert!(matches!(
            block_on(reader.read(Path::new("no-such-file.png"))).err(),
            Some(AssetReaderError::NotFound(_))
        ));
        assert!(matches!(
            block_on(reader.read_meta(Path::new("Cargo.toml"))).err(),
            Some(AssetReaderError::NotFound(path)) if path.ends_with("Cargo.toml.meta")
        ));
    }
}
