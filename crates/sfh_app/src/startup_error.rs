//! Startup problems shown in a window, since players rarely see the console.
//! Uses Bevy's built-in font because the game's own files may be the problem.
use bevy::{app::AppExit, prelude::*};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// Files the game cannot start without. Optional catalogs are not listed.
const REQUIRED: [&str; 14] = [
    "derived/scripts/factory.json",
    "derived/scripts/ui.json",
    "derived/scripts/character.json",
    "derived/scripts/characters.json",
    "derived/scripts/guns.json",
    "derived/scripts/hud_feedback.json",
    "derived/scripts/perks.json",
    "derived/scripts/slots.json",
    "derived/fonts/QTypeSquare-Bold.ttf",
    "derived/fonts/QTypeSquare-Book.ttf",
    "derived/fonts/QTypeSquare-Light.ttf",
    "derived/fonts/QTypeSquare-BlackMajuscles.ttf",
    "derived/fonts/QTypeSquare-Medium.ttf",
    "derived/fonts/Xoireqe.ttf",
];

pub fn missing_assets(root: &Path) -> Vec<&'static str> {
    REQUIRED
        .into_iter()
        .filter(|relative| !root.join(relative).is_file())
        .collect()
}

pub fn missing_assets_message(root: &Path, missing: &[&str]) -> String {
    // Windows' canonical form starts with \\?\, which means nothing to players.
    let folder = root.display().to_string();
    let folder = folder.strip_prefix(r"\\?\").unwrap_or(&folder);
    let more = match missing.len() {
        0 | 1 => String::new(),
        count => format!(" (and {} more)", count - 1),
    };
    format!(
        "The game cannot start because some of its files are missing.\n\nMissing: {}{more}\nLooked in: {folder}\n\nExtract the whole package again and keep the \"assets\" folder next to the game.",
        missing.first().copied().unwrap_or("assets"),
    )
}

/// Set for a normal start by a player. Scripted runs and tests panic instead.
static WINDOW_ON_FAILURE: AtomicBool = AtomicBool::new(false);

pub fn show_window_on_failure() {
    WINDOW_ON_FAILURE.store(true, Ordering::Relaxed);
}

/// Stops the game because a file it needs is damaged. A process can open only
/// one Bevy window, so the message is shown by a second copy of the game.
pub fn fail(problem: String) -> ! {
    if !WINDOW_ON_FAILURE.load(Ordering::Relaxed) {
        panic!("{problem}");
    }
    let message = damaged_message(&problem);
    eprintln!("{message}");
    if let Ok(game) = std::env::current_exe() {
        let shown = std::process::Command::new(game)
            .args([SHOW_ERROR, &message])
            .spawn();
        if let Err(error) = shown {
            eprintln!("Cannot show the message window: {error}");
        }
    }
    std::process::exit(1)
}

/// Command line option that only shows the message after it.
pub const SHOW_ERROR: &str = "--show-error";

fn damaged_message(problem: &str) -> String {
    format!(
        "The game had to stop because one of its files is damaged.\n\n{}\n\nExtract the whole package again, then start the game.",
        problem.replace(r"\\?\", "")
    )
}

/// Blocks until the player closes the window.
pub fn show(message: String, render: bevy::render::RenderPlugin) {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.122, 0.137, 0.149)))
        .add_plugins(DefaultPlugins.set(render).set(WindowPlugin {
            primary_window: Some(Window {
                title: "Strike Force Heroes 3 - cannot start".into(),
                resolution: (680, 340).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, move |mut commands: Commands| {
            commands.spawn(Camera2d);
            commands.spawn((
                Text2d::new(format!("{message}\n\nPress Esc or close this window.")),
                TextFont {
                    font_size: FontSize::Px(17.),
                    ..default()
                },
                bevy::text::TextBounds::new_horizontal(620.),
                // Folder paths have no spaces to break at.
                TextLayout::linebreak(LineBreak::WordOrCharacter),
            ));
        })
        .add_systems(
            Update,
            |keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>| {
                if keys.any_just_pressed([KeyCode::Escape, KeyCode::Enter]) {
                    exit.write(AppExit::Success);
                }
            },
        )
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_files_are_named_with_the_folder_and_the_fix() {
        let empty = std::env::temp_dir().join("sfh3-no-assets-here");
        let missing = missing_assets(&empty);
        assert_eq!(missing.len(), REQUIRED.len());
        let text = missing_assets_message(&empty, &missing);
        assert!(text.contains("factory.json (and 13 more)"));
        assert!(text.contains(&empty.display().to_string()));
        let long = missing_assets_message(Path::new(r"\\?\C:\Games"), &missing);
        assert!(long.contains(r"Looked in: C:\Games"));
    }

    #[test]
    fn damaged_file_message_hides_the_windows_path_prefix() {
        let text = damaged_message(r"Invalid \\?\C:\Games\ui.json: expected value");
        assert!(text.contains(r"Invalid C:\Games\ui.json: expected value"));
        assert!(text.contains("Extract the whole package again"));
    }

    #[test]
    fn the_project_assets_have_every_required_file() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        assert!(missing_assets(&root).is_empty());
    }
}
