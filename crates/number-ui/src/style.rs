use bevy::prelude::*;
use bevy::text::{FontSize, FontSource, FontWeight};

const UI_FONT_FAMILIES: &str =
    "Nunito, Helvetica Neue, Arial, Segoe UI, Noto Sans, DejaVu Sans, sans-serif";

pub fn ui_font(size: f32) -> TextFont {
    TextFont {
        font: FontSource::families(UI_FONT_FAMILIES),
        font_size: FontSize::Px(size),
        weight: FontWeight::SEMIBOLD,
        ..default()
    }
}

pub fn ui_font_bold(size: f32) -> TextFont {
    TextFont {
        font: FontSource::families(UI_FONT_FAMILIES),
        font_size: FontSize::Px(size),
        weight: FontWeight::BLACK,
        ..default()
    }
}

/// Returns a warm storybook badge color and short playful monogram for each animal avatar.
pub fn avatar_badge_style(avatar_id: &str) -> (Color, &'static str) {
    match avatar_id {
        "fox" => (Color::srgb(0.90, 0.45, 0.18), "F"),
        "owl" => (Color::srgb(0.46, 0.36, 0.68), "O"),
        "lion" => (Color::srgb(0.88, 0.66, 0.16), "L"),
        "rabbit" => (Color::srgb(0.32, 0.66, 0.72), "R"),
        "cat" => (Color::srgb(0.82, 0.38, 0.52), "C"),
        "panda" => (Color::srgb(0.24, 0.30, 0.38), "P"),
        _ => (Color::srgb(0.35, 0.58, 0.42), "★"),
    }
}

pub mod palette {
    use bevy::prelude::Color;

    pub const INK_DARK: Color = Color::srgb(0.15, 0.19, 0.29);
    pub const INK_MUTED: Color = Color::srgb(0.38, 0.43, 0.54);
    pub const CREAM_BG: Color = Color::srgb(0.99, 0.97, 0.92);
    pub const CARD_BG: Color = Color::srgba(0.99, 0.97, 0.92, 0.95);
    pub const CARD_BORDER: Color = Color::srgb(0.82, 0.72, 0.56);
    pub const DRUM_BG: Color = Color::srgb(1.0, 0.99, 0.96);
    pub const DRUM_WINDOW: Color = Color::srgba(0.99, 0.85, 0.42, 0.34);
    pub const DRUM_WINDOW_BORDER: Color = Color::srgb(0.88, 0.67, 0.22);
    pub const STEP_BTN_BG: Color = Color::srgb(0.92, 0.87, 0.77);
    pub const STEP_BTN_HOVER: Color = Color::srgb(0.86, 0.79, 0.66);

    pub const ANSWER_BTN_BG: Color = Color::srgb(0.18, 0.66, 0.39);
    pub const ANSWER_BTN_HOVER: Color = Color::srgb(0.22, 0.74, 0.45);
    pub const ANSWER_BTN_BORDER: Color = Color::srgb(0.11, 0.45, 0.25);
    pub const ANSWER_BTN_DISABLED: Color = Color::srgb(0.84, 0.85, 0.87);
    pub const ANSWER_BTN_DISABLED_BORDER: Color = Color::srgb(0.68, 0.70, 0.74);

    pub const SUCCESS_BG: Color = Color::srgb(0.84, 0.96, 0.87);
    pub const SUCCESS_BORDER: Color = Color::srgb(0.20, 0.66, 0.38);
    pub const ERROR_BG: Color = Color::srgb(0.99, 0.88, 0.84);
    pub const ERROR_BORDER: Color = Color::srgb(0.86, 0.34, 0.24);

    pub const HUD_PILL_BG: Color = Color::srgba(0.99, 0.97, 0.92, 0.93);
    pub const HUD_PILL_HOVER: Color = Color::srgba(1.0, 0.99, 0.96, 0.99);
    pub const LEVEL_BADGE_BG: Color = Color::srgb(0.98, 0.83, 0.36);
    pub const LEVEL_BADGE_BORDER: Color = Color::srgb(0.82, 0.60, 0.16);

    pub const MODAL_BACKDROP: Color = Color::srgba(0.08, 0.10, 0.18, 0.62);
    pub const TAB_ACTIVE_BG: Color = Color::srgb(0.22, 0.50, 0.82);
    pub const TAB_INACTIVE_BG: Color = Color::srgb(0.92, 0.88, 0.80);
    pub const PRIMARY_BTN: Color = Color::srgb(0.22, 0.50, 0.82);
    pub const DANGER_BTN: Color = Color::srgb(0.82, 0.30, 0.28);
}
