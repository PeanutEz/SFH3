//! Shared native UI style drawn on top of the source plates.
//!
//! Coordinates are stage pixels (800x600, origin top-left, y down) like the
//! rest of `original_ui`. Every entity spawned here carries `OriginalUiArt`,
//! so the normal menu redraw clears it.
#![allow(dead_code)]
use super::*;

/// The source's yellow, white and grey: grey panels and rows, white text,
/// #ffcc00 (selected tab, CAPTAIN, FUNDS, Lv) for focus/selection.
pub mod palette {
    use bevy::prelude::Color;
    pub const BG: Color = Color::srgba(0.17, 0.17, 0.17, 0.92);
    pub const BG_SOFT: Color = Color::srgba(0.21, 0.21, 0.21, 0.85);
    pub const BG_ROW: Color = Color::srgba(0.26, 0.26, 0.26, 0.92);
    pub const BG_ROW_HOVER: Color = Color::srgba(0.34, 0.33, 0.29, 0.95);
    /// Dialogs and notices: opaque, so nothing behind mixes with the text.
    pub const SURFACE: Color = Color::srgb(0.122, 0.137, 0.149);
    pub const BUTTON: Color = Color::srgb(0.27, 0.29, 0.31);
    /// Fill of a button that quits, deletes or dismisses; use white text.
    pub const DANGER_BG: Color = Color::srgb(0.702, 0.149, 0.118);
    pub const BORDER: Color = Color::srgba(0.47, 0.47, 0.47, 1.0);
    pub const ACCENT: Color = Color::srgb(1.0, 0.8, 0.0);
    pub const ACCENT_DIM: Color = Color::srgba(1.0, 0.8, 0.0, 0.22);
    pub const AMBER: Color = Color::srgb(1.0, 0.71, 0.28);
    pub const TEXT: Color = Color::srgb(1.0, 1.0, 1.0);
    pub const MUTED: Color = Color::srgb(0.8, 0.8, 0.8);
    pub const DISABLED: Color = Color::srgb(0.6, 0.6, 0.6);
    pub const DANGER: Color = Color::srgb(1.0, 0.37, 0.38);
    pub const SUCCESS: Color = Color::srgb(0.37, 0.86, 0.48);
    pub const TRACK: Color = Color::srgba(1.0, 1.0, 1.0, 0.10);
}

/// Font sizes in stage pixels. Nothing readable goes below `SMALL`; sized
/// up for legibility at the 800x600 stage.
pub mod size {
    pub const SMALL: f32 = 10.5;
    pub const BODY: f32 = 12.;
    pub const LABEL: f32 = 13.5;
    pub const TITLE: f32 = 15.;
    pub const HERO: f32 = 22.;
}

pub fn rect_sprite(commands: &mut Commands, rect: [f32; 4], tint: Color, z: f32) -> Entity {
    commands
        .spawn((
            Sprite::from_color(tint, Vec2::new(rect[2].max(0.), rect[3].max(0.))),
            xy(rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5, z),
            OriginalUiArt,
        ))
        .id()
}

/// 1px outline drawn as four strips.
pub fn outline(commands: &mut Commands, rect: [f32; 4], tint: Color, width: f32, z: f32) {
    let [x, y, w, h] = rect;
    rect_sprite(commands, [x, y, w, width], tint, z);
    rect_sprite(commands, [x, y + h - width, w, width], tint, z);
    rect_sprite(commands, [x, y, width, h], tint, z);
    rect_sprite(commands, [x + w - width, y, width, h], tint, z);
}

/// Dark card with a thin border. Use for any grouped block of content.
pub fn panel(commands: &mut Commands, rect: [f32; 4], z: f32) {
    rect_sprite(commands, rect, palette::BG, z);
    outline(commands, rect, palette::BORDER, 1., z + 0.01);
}

/// A row/slot state: idle, hovered, or selected (teal bar on the left edge).
pub fn row(commands: &mut Commands, rect: [f32; 4], hovered: bool, selected: bool, z: f32) {
    let tint = if selected || hovered {
        palette::BG_ROW_HOVER
    } else {
        palette::BG_ROW
    };
    rect_sprite(commands, rect, tint, z);
    if selected {
        rect_sprite(
            commands,
            [rect[0], rect[1], 3., rect[3]],
            palette::ACCENT,
            z + 0.01,
        );
        outline(commands, rect, palette::ACCENT_DIM, 1., z + 0.01);
    }
}

/// Widest a text may be drawn, in stage pixels. Longer text is narrowed.
#[derive(Component)]
pub struct FitWidth(pub f32);

/// Horizontal scale that keeps a text of `width` inside `limit`.
fn fit_scale(width: f32, limit: f32) -> f32 {
    if limit > 0. && width > limit {
        limit / width
    } else {
        1.
    }
}

pub fn fit_text(mut texts: Query<(&FitWidth, &bevy::text::TextLayoutInfo, &mut Transform)>) {
    for (limit, layout, mut transform) in &mut texts {
        let scale = fit_scale(layout.size.x / layout.scale_factor.max(0.01), limit.0);
        // Leaves every other text alone, so menu motion can still scale it.
        if scale < 1. {
            transform.scale.x = scale;
            transform.scale.y = scale.max(0.8);
        }
    }
}

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Text vertically centred in `rect`, aligned horizontally inside it.
pub fn label(
    commands: &mut Commands,
    font: &Handle<Font>,
    text: impl Into<String>,
    rect: [f32; 4],
    size: f32,
    tint: Color,
    align: Align,
    z: f32,
) -> Entity {
    let (anchor, justify, x) = match align {
        Align::Left => (bevy::sprite::Anchor::CENTER_LEFT, Justify::Left, rect[0]),
        Align::Center => (
            bevy::sprite::Anchor::CENTER,
            Justify::Center,
            rect[0] + rect[2] * 0.5,
        ),
        Align::Right => (
            bevy::sprite::Anchor::CENTER_RIGHT,
            Justify::Right,
            rect[0] + rect[2],
        ),
    };
    commands
        .spawn((
            Text2d::new(text),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(tint),
            TextLayout::justify(justify),
            anchor,
            xy(x, rect[1] + rect[3] * 0.5, z),
            OriginalUiArt,
        ))
        .id()
}

/// Section header: uppercase title with a short teal underline.
pub fn header(commands: &mut Commands, font: &Handle<Font>, title: &str, rect: [f32; 4], z: f32) {
    label(
        commands,
        font,
        title.to_uppercase(),
        [rect[0], rect[1], rect[2], rect[3] - 3.],
        size::TITLE,
        palette::TEXT,
        Align::Left,
        z,
    );
    rect_sprite(
        commands,
        [rect[0], rect[1] + rect[3] - 2., rect[2], 1.],
        palette::BORDER,
        z,
    );
    rect_sprite(
        commands,
        [rect[0], rect[1] + rect[3] - 2., 28., 2.],
        palette::ACCENT,
        z + 0.01,
    );
}

/// Small rounded-looking pill (flat) such as "LV 17", "EQUIPPED", "NEW".
pub fn chip(
    commands: &mut Commands,
    font: &Handle<Font>,
    text: &str,
    rect: [f32; 4],
    tint: Color,
    z: f32,
) {
    rect_sprite(commands, rect, tint.with_alpha(0.22), z);
    outline(commands, rect, tint.with_alpha(0.7), 1., z + 0.01);
    label(
        commands,
        font,
        text,
        rect,
        size::SMALL,
        tint,
        Align::Center,
        z + 0.02,
    );
}

/// Labelled horizontal bar: "label ......[####----] value".
/// `fraction` is clamped to 0..=1; `bonus` draws a lighter tail past it.
pub fn stat_bar(
    commands: &mut Commands,
    font: &Handle<Font>,
    rect: [f32; 4],
    name: &str,
    value: &str,
    fraction: f32,
    bonus: f32,
    tint: Color,
    z: f32,
) {
    let [x, y, w, h] = rect;
    let name_w = (w * 0.30).min(70.);
    let value_w = 34.;
    label(
        commands,
        font,
        name,
        [x, y, name_w, h],
        size::BODY,
        palette::MUTED,
        Align::Left,
        z,
    );
    let track = [
        x + name_w + 4.,
        y + h * 0.5 - 3.,
        w - name_w - value_w - 8.,
        6.,
    ];
    rect_sprite(commands, track, palette::TRACK, z);
    let fill = fraction.clamp(0., 1.);
    let extra = (fraction + bonus).clamp(0., 1.);
    if extra > fill {
        rect_sprite(
            commands,
            [track[0], track[1], track[2] * extra, track[3]],
            tint.with_alpha(0.35),
            z + 0.01,
        );
    }
    rect_sprite(
        commands,
        [track[0], track[1], track[2] * fill, track[3]],
        tint,
        z + 0.02,
    );
    label(
        commands,
        font,
        value,
        [x + w - value_w, y, value_w, h],
        size::LABEL,
        palette::TEXT,
        Align::Right,
        z,
    );
}

/// Tooltip box anchored next to `at`, flipped to stay on the 800x600 stage.
/// Body text is wrapped by the caller with `\n`.
pub fn tooltip(
    commands: &mut Commands,
    font: &Handle<Font>,
    at: Vec2,
    title: &str,
    body: &str,
    z: f32,
) {
    let lines = body
        .lines()
        .count()
        .max(if body.is_empty() { 0 } else { 1 }) as f32;
    let longest = std::iter::once(title.chars().count() as f32 * 1.1)
        .chain(body.lines().map(|l| l.chars().count() as f32))
        .fold(0., f32::max);
    let w = (longest * size::BODY * 0.62 + 20.).clamp(120., 300.);
    let h = 24. + lines * (size::BODY + 4.) + 8.;
    let mut x = at.x + 14.;
    let mut y = at.y + 10.;
    if x + w > 796. {
        x = at.x - w - 14.;
    }
    if y + h > 596. {
        y = 596. - h;
    }
    let rect = [x.max(4.), y.max(4.), w, h];
    rect_sprite(commands, rect, Color::srgba(0.14, 0.14, 0.14, 0.96), z);
    outline(commands, rect, palette::BORDER, 1., z + 0.01);
    rect_sprite(
        commands,
        [rect[0], rect[1], rect[2], 2.],
        palette::ACCENT,
        z + 0.02,
    );
    label(
        commands,
        font,
        title,
        [rect[0] + 10., rect[1] + 5., rect[2] - 20., 16.],
        size::LABEL,
        palette::TEXT,
        Align::Left,
        z + 0.03,
    );
    for (i, line) in body.lines().enumerate() {
        label(
            commands,
            font,
            line,
            [
                rect[0] + 10.,
                rect[1] + 24. + i as f32 * (size::BODY + 4.),
                rect[2] - 20.,
                size::BODY + 4.,
            ],
            size::BODY,
            palette::MUTED,
            Align::Left,
            z + 0.03,
        );
    }
}

/// Greedy word wrap to at most `width` characters per line.
pub fn wrap(text: &str, width: usize) -> String {
    let mut out = String::new();
    let mut line = 0;
    for word in text.split_whitespace() {
        let n = word.chars().count();
        if line > 0 && line + 1 + n > width {
            out.push('\n');
            line = 0;
        } else if line > 0 {
            out.push(' ');
            line += 1;
        }
        out.push_str(word);
        line += n;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{fit_scale, wrap};

    #[test]
    fn only_text_wider_than_its_field_is_narrowed() {
        assert_eq!(fit_scale(80., 100.), 1.);
        assert_eq!(fit_scale(200., 100.), 0.5);
        assert_eq!(fit_scale(200., 0.), 1.);
    }

    #[test]
    fn wrap_breaks_on_word_boundaries() {
        assert_eq!(
            wrap("Can be used by Engineers and Medics", 16),
            "Can be used by\nEngineers and\nMedics"
        );
        assert_eq!(wrap("", 10), "");
    }
}
