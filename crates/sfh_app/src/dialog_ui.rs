//! App-level dialogs the Flash original did not need: leaving the program and
//! problems with the save file. While one is open it owns mouse and keyboard.
use super::*;
use ui_theme::{Align, palette, size};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dialog {
    Quit,
    /// Something the player must acknowledge.
    Notice {
        title: String,
        body: String,
    },
}

#[derive(Clone, Debug)]
pub struct Open {
    dialog: Dialog,
    /// Index into [`Dialog::buttons`].
    focus: usize,
}
impl Open {
    pub fn new(dialog: Dialog) -> Self {
        // The first button never loses anything.
        Self { dialog, focus: 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Close,
    Quit,
}

const CARD_WIDTH: f32 = 460.;
const LINE: f32 = 17.;
/// Fits capitals and digits, the widest glyphs, inside the card.
const LINE_CHARS: usize = 46;
const BUTTON: [f32; 2] = [130., 32.];
/// Above every menu layer, below the loading screen and cinematics.
const Z: f32 = 140.;

impl Dialog {
    fn buttons(&self) -> &'static [(&'static str, Choice)] {
        match self {
            Dialog::Quit => &[("CANCEL", Choice::Close), ("QUIT", Choice::Quit)],
            Dialog::Notice { .. } => &[("OK", Choice::Close)],
        }
    }
    fn text(&self) -> (&str, String) {
        match self {
            Dialog::Quit => ("Quit game?", "Your progress is already saved.".into()),
            Dialog::Notice { title, body } => (
                title,
                body.lines()
                    .map(|line| ui_theme::wrap(&break_long_words(line, LINE_CHARS), LINE_CHARS))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
        }
    }
    fn card(&self) -> [f32; 4] {
        let lines = self.text().1.lines().count() as f32;
        let height = 62. + lines * LINE + 24. + BUTTON[1] + 20.;
        [
            (800. - CARD_WIDTH) * 0.5,
            (600. - height) * 0.5,
            CARD_WIDTH,
            height,
        ]
    }
    fn button_rect(&self, index: usize) -> [f32; 4] {
        let [_, y, _, h] = self.card();
        let count = self.buttons().len() as f32;
        let gap = 16.;
        let width = count * BUTTON[0] + (count - 1.) * gap;
        [
            400. - width * 0.5 + index as f32 * (BUTTON[0] + gap),
            y + h - 20. - BUTTON[1],
            BUTTON[0],
            BUTTON[1],
        ]
    }
}

/// Paths have no spaces to wrap at, so give them some.
fn break_long_words(text: &str, width: usize) -> String {
    text.split(' ')
        .map(|word| {
            let chars: Vec<char> = word.chars().collect();
            chars
                .chunks(width)
                .map(|part| part.iter().collect::<String>())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn contains(rect: [f32; 4], point: Vec2) -> bool {
    point.x >= rect[0]
        && point.x <= rect[0] + rect[2]
        && point.y >= rect[1]
        && point.y <= rect[1] + rect[3]
}

/// Returns true while a dialog is open, so no other control sees the input.
pub fn input(
    ui: &mut OriginalUi,
    game: &Match,
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    commands: &mut Commands,
) -> bool {
    let Some(open) = ui.dialog.as_mut() else {
        return false;
    };
    let buttons = open.dialog.buttons();
    let before = open.focus;
    let hovered = (0..buttons.len()).find(|index| {
        game.pointer_inside && contains(open.dialog.button_rect(*index), game.pointer)
    });
    if let Some(index) = hovered {
        open.focus = index;
    } else if keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::ArrowDown, KeyCode::Tab]) {
        open.focus = (open.focus + 1) % buttons.len();
    } else if keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::ArrowUp]) {
        open.focus = (open.focus + buttons.len() - 1) % buttons.len();
    }
    let focus = open.focus;
    let choice = if keys.just_pressed(KeyCode::Escape) {
        Some(Choice::Close)
    } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space])
        || (mouse.just_pressed(MouseButton::Left) && hovered.is_some())
    {
        Some(buttons[focus].1)
    } else {
        None
    };
    if focus != before {
        ui.dirty = true;
    }
    match choice {
        Some(Choice::Close) => {
            ui.dialog = None;
            ui.dirty = true;
            ui.sounds.push("S_Click");
        }
        Some(Choice::Quit) => {
            commands.write_message(AppExit::Success);
        }
        None => {}
    }
    true
}

pub(super) fn draw(ui: &mut OriginalUi, c: &mut Commands) {
    let Some(open) = ui.dialog.clone() else {
        return;
    };
    // Nothing under the dialog may react to the pointer.
    ui.hits.clear();
    ui.inventory_motion.clear_hits();
    let card = open.dialog.card();
    let [x, y, w, _] = card;
    ui_theme::rect_sprite(c, [0., 0., 800., 600.], Color::BLACK.with_alpha(0.6), Z);
    ui_theme::rect_sprite(c, card, palette::SURFACE, Z + 0.1);
    ui_theme::outline(c, card, palette::BORDER, 1., Z + 0.2);
    ui_theme::rect_sprite(c, [x, y, w, 3.], palette::ACCENT, Z + 0.3);
    let (title, body) = open.dialog.text();
    ui_theme::label(
        c,
        &ui.font,
        title,
        [x + 24., y + 18., w - 48., 26.],
        size::HERO,
        palette::TEXT,
        Align::Left,
        Z + 0.4,
    );
    for (index, line) in body.lines().enumerate() {
        ui_theme::label(
            c,
            &ui.font_medium,
            line,
            [x + 24., y + 58. + index as f32 * LINE, w - 48., LINE],
            size::LABEL,
            palette::MUTED,
            Align::Left,
            Z + 0.4,
        );
    }
    for (index, (label, choice)) in open.dialog.buttons().iter().enumerate() {
        let rect = open.dialog.button_rect(index);
        let fill = match choice {
            Choice::Quit => palette::DANGER_BG,
            Choice::Close => palette::BUTTON,
        };
        if index == open.focus {
            let [x, y, w, h] = rect;
            ui_theme::rect_sprite(
                c,
                [x - 4., y - 4., w + 8., h + 8.],
                palette::ACCENT,
                Z + 0.4,
            );
            ui_theme::rect_sprite(
                c,
                [x - 2., y - 2., w + 4., h + 4.],
                palette::SURFACE,
                Z + 0.5,
            );
        }
        ui_theme::rect_sprite(c, rect, fill, Z + 0.6);
        ui_theme::label(
            c,
            &ui.font,
            *label,
            rect,
            size::TITLE,
            palette::TEXT,
            Align::Center,
            Z + 0.7,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_paths_wrap_inside_the_card() {
        let dialog = Dialog::Notice {
            title: "Save file damaged".into(),
            body: format!("File:\nC:\\{}\\profile.json", "very-long-folder".repeat(9)),
        };
        assert!(
            dialog
                .text()
                .1
                .lines()
                .all(|line| line.chars().count() <= LINE_CHARS)
        );
        let card = dialog.card();
        assert!(card[1] > 0. && card[1] + card[3] < 600.);
    }

    #[test]
    fn buttons_stay_inside_the_card_and_never_overlap() {
        let card = Dialog::Quit.card();
        let (cancel, quit) = (Dialog::Quit.button_rect(0), Dialog::Quit.button_rect(1));
        assert!(cancel[0] >= card[0] && cancel[0] + cancel[2] < quit[0]);
        assert!(quit[0] + quit[2] <= card[0] + card[2]);
        assert!(quit[1] + quit[3] < card[1] + card[3]);
    }
}
