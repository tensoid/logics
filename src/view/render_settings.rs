use bevy::{
    color::palettes::css::{BLACK, BLUE, LIME, RED, WHITE},
    prelude::*,
};

//TODO: settings plugin if this grows
#[derive(Resource, Clone)]
pub struct CircuitBoardRenderingSettings {
    pub background_color: Color,
    pub signal_high_color: Color,
    pub signal_low_color: Color,
    pub signal_conflict_color: Color,
    pub chip_pin_radius: f32,
    pub chip_pin_label_font_size: f32,
    pub chip_label_font_size: f32,
    pub device_name_font_size: f32,
    pub chip_color: Color,
    pub device_stroke_color: Color,
    pub device_stroke_color_selected: Color,
    pub device_stroke_width: f32,
    pub device_border_radius: f32,
    pub device_io_pin_radius: f32,
    pub binary_io_color: Color,
    pub binary_display_font_size: f32,
    pub clock_color: Color,
    pub hex_digit_font_size: f32,
    pub bus_value_font_size: f32,
    pub button_color: Color,
    pub led_body_color: Color,
    pub led_on_color: Color,
    pub led_off_color: Color,
    pub hex_button_color: Color,
    pub hex_display_background: Color,
    pub hex_segment_on_color: Color,
    pub hex_segment_off_color: Color,
    pub clock_label_font_size: f32,
    pub clock_pin_radius: f32,
    pub wire_line_width: f32,
    pub bus_line_width: f32,
    /// Color of a bus with the value 0, and with any other value.
    pub bus_low_color: Color,
    pub bus_high_color: Color,
    /// Color of the wire that is being placed.
    pub wire_preview_color: Color,
    pub wire_junction_radius: f32,
    pub wire_loose_end_radius: f32,
    /// Radius around a wire node in which the pointer points at it.
    pub wire_node_pick_radius: f32,
    pub pin_color: Color,
    pub hovered_pin_color: Color,
    pub selection_box_stroke_color: Color,
    pub selection_box_stroke_width: f32,
    pub selection_box_fill_color: Color,
}

impl Default for CircuitBoardRenderingSettings {
    // LIGHT-MODE
    fn default() -> Self {
        Self {
            background_color: Color::srgb(0.42, 0.45, 0.63),
            signal_low_color: BLACK.into(),
            signal_high_color: LIME.into(),
            signal_conflict_color: RED.into(),
            chip_pin_radius: 7.0,
            chip_pin_label_font_size: 10.0,
            chip_label_font_size: 15.0,
            device_name_font_size: 12.0,
            chip_color: WHITE.into(),
            device_stroke_color: BLACK.into(),
            device_stroke_color_selected: BLUE.into(),
            device_stroke_width: 2.0,
            device_border_radius: 5.0,
            device_io_pin_radius: 7.0,
            binary_io_color: WHITE.into(),
            binary_display_font_size: 15.0,
            clock_color: WHITE.into(),
            hex_digit_font_size: 32.0,
            bus_value_font_size: 18.0,
            button_color: Color::srgb(0.55, 0.55, 0.6),
            led_body_color: Color::srgb(0.2, 0.2, 0.24),
            led_on_color: Color::srgb(1.0, 0.25, 0.2),
            led_off_color: Color::srgb(0.35, 0.12, 0.12),
            hex_button_color: Color::srgb(0.3, 0.3, 0.3),
            hex_display_background: Color::srgb(0.12, 0.12, 0.14),
            hex_segment_on_color: Color::srgb(1.0, 0.3, 0.15),
            hex_segment_off_color: Color::srgba(1.0, 0.3, 0.15, 0.1),
            clock_label_font_size: 15.0,
            clock_pin_radius: 7.0,
            wire_line_width: 4.0,
            bus_line_width: 7.0,
            bus_low_color: Color::srgb(0.10, 0.20, 0.55),
            bus_high_color: Color::srgb(0.25, 0.65, 1.0),
            wire_preview_color: Color::srgba(0.0, 0.0, 0.0, 0.5),
            wire_junction_radius: 5.5,
            wire_loose_end_radius: 3.5,
            wire_node_pick_radius: 7.0,
            pin_color: BLACK.into(),
            hovered_pin_color: Color::srgb(0.4, 0.4, 0.4),
            selection_box_fill_color: Color::srgba(1.0, 1.0, 1.0, 0.1),
            selection_box_stroke_width: 1.0,
            selection_box_stroke_color: BLACK.into(),
        }
    }
}

pub fn init_render_settings(app: &mut App) {
    let render_settings = CircuitBoardRenderingSettings::default();
    app.insert_resource(render_settings.clone())
        .insert_resource(ClearColor(render_settings.background_color));
}
