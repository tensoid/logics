//! Pin views.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;

use crate::{
    model::pin::PinModel,
    view::{device::device_label, render_settings::CircuitBoardRenderingSettings},
};

/// The view of a pin, pointing to its pin model.
#[derive(Component)]
#[relationship(relationship_target = PinViewTarget)]
pub struct PinView(pub Entity);

/// The view of a pin model. Not saved, it is recreated with the view.
#[derive(Component)]
#[relationship_target(relationship = PinView)]
pub struct PinViewTarget(Entity);

impl PinViewTarget {
    pub fn view(&self) -> Entity {
        self.0
    }
}

/// The view of the pin model `pin`: a filled circle at the offset of the pin,
/// as child of the device view.
pub fn pin_view(
    render_settings: &CircuitBoardRenderingSettings,
    pin: Entity,
    model: &PinModel,
    radius: f32,
) -> impl Bundle {
    // bus pins are squares
    let shape = match model.width > 1 {
        true => ShapeBuilder::with(&shapes::Rectangle {
            extents: Vec2::splat(radius * 2.0),
            ..default()
        }),
        false => ShapeBuilder::with(&shapes::Circle {
            radius,
            ..default()
        }),
    };
    (
        Name::new("Pin"),
        PinView(pin),
        shape.fill(render_settings.pin_color).build(),
        // above the device body
        Transform::from_translation(model.offset.extend(0.02)),
    )
}

/// The label next to a pin, `offset` is relative to the pin.
pub fn pin_label(
    render_settings: &CircuitBoardRenderingSettings,
    label: impl Into<String>,
    font: &Handle<Font>,
    offset: Vec2,
) -> impl Bundle {
    device_label(
        label,
        font,
        render_settings.chip_pin_label_font_size,
        offset.extend(0.2),
    )
}
