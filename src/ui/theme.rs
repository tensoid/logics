//! Colors and sizes of the UI.

use bevy::prelude::*;

/// The look of the UI, derived from the blue-gray of the board.
#[derive(Resource, Clone)]
pub struct UiTheme {
    pub panel_background: Color,
    /// Panel color while a dragged selection would be deleted when dropped onto it.
    pub panel_delete_background: Color,
    pub panel_border: Color,

    pub header_text: Color,
    pub text: Color,

    pub card_background: Color,
    pub card_background_hovered: Color,
    pub card_background_pressed: Color,
    pub card_border: Color,
    /// Border of hovered and pressed cards.
    pub accent: Color,
    /// Border of error notifications.
    pub error: Color,
    pub card_radius: f32,
    /// How fast card colors follow their state, higher is faster.
    pub card_fade_speed: f32,

    pub preview_body: Color,
    pub preview_outline: Color,
    pub preview_pin: Color,

    pub font_size: f32,
    pub header_font_size: f32,
    pub symbol_font_size: f32,
}

impl Default for UiTheme {
    fn default() -> Self {
        Self {
            panel_background: Color::srgba(0.12, 0.13, 0.20, 0.94),
            panel_delete_background: Color::srgba(0.45, 0.10, 0.14, 0.94),
            panel_border: Color::srgb(0.26, 0.28, 0.40),

            header_text: Color::srgb(0.60, 0.63, 0.78),
            text: Color::srgb(0.92, 0.93, 0.97),

            card_background: Color::srgb(0.19, 0.21, 0.31),
            card_background_hovered: Color::srgb(0.26, 0.29, 0.42),
            card_background_pressed: Color::srgb(0.15, 0.16, 0.24),
            card_border: Color::srgb(0.29, 0.32, 0.46),
            accent: Color::srgb(0.45, 0.90, 0.50),
            error: Color::srgb(0.90, 0.30, 0.30),
            card_radius: 6.0,
            card_fade_speed: 18.0,

            preview_body: Color::WHITE,
            preview_outline: Color::BLACK,
            preview_pin: Color::srgb(0.85, 0.87, 0.93),

            font_size: 14.0,
            header_font_size: 12.0,
            symbol_font_size: 12.0,
        }
    }
}
