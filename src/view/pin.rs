//! Pin views.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;

use crate::view::render_settings::CircuitBoardRenderingSettings;

#[derive(Component)]
pub struct PinViewCollection;

#[derive(Bundle)]
pub struct PinViewCollectionBundle {
    pin_view_collection: PinViewCollection,
    transform: Transform,
    visibility: Visibility,
}

impl PinViewCollectionBundle {
    pub fn new() -> Self {
        Self {
            pin_view_collection: PinViewCollection,
            transform: Transform::default(),
            visibility: Visibility::default(),
        }
    }
}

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

#[derive(Bundle)]
pub struct PinViewBundle {
    pin_view: PinView,
    shape: Shape,
    transform: Transform,
}

impl PinViewBundle {
    pub fn new(
        render_settings: &CircuitBoardRenderingSettings,
        pin: Entity,
        radius: f32,
        translation: Vec3,
    ) -> Self {
        Self {
            pin_view: PinView(pin),
            shape: ShapeBuilder::with(&shapes::Circle {
                radius,
                ..default()
            })
            .fill(render_settings.pin_color)
            .build(),
            transform: Transform::from_translation(translation),
        }
    }
}

#[derive(Component)]
pub struct PinLabel;

#[derive(Bundle)]
pub struct PinLabelBundle {
    pin_label: PinLabel,
    text_2d: Text2d,
    text_color: TextColor,
    text_font: TextFont,
    text_layout: TextLayout,
    transform: Transform,
    /// drawn on top, but should not block picking of what is below
    pickable: Pickable,
}

impl PinLabelBundle {
    pub fn new(
        label: String,
        text_color: TextColor,
        text_font: TextFont,
        translation: Vec3,
    ) -> Self {
        Self {
            pickable: Pickable::IGNORE,
            pin_label: PinLabel,
            text_2d: Text2d(label),
            text_layout: TextLayout::justify(Justify::Center),
            text_color,
            text_font,
            transform: Transform::from_translation(translation),
        }
    }
}
