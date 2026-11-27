//! Pin views.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use uuid::Uuid;

use crate::view::{bounding_box::BoundingBox, render_settings::CircuitBoardRenderingSettings};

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

#[derive(Component)]
pub struct PinView {
    pub uuid: Uuid,
}

impl PinView {
    pub fn new(uuid: Uuid) -> Self {
        Self { uuid }
    }
}

#[derive(Bundle)]
pub struct PinViewBundle {
    pin_view: PinView,
    shape: Shape,
    transform: Transform,
    bounding_box: BoundingBox,
}

impl PinViewBundle {
    pub fn new(
        render_settings: &CircuitBoardRenderingSettings,
        uuid: Uuid,
        radius: f32,
        translation: Vec3,
    ) -> Self {
        Self {
            pin_view: PinView::new(uuid),
            shape: ShapeBuilder::with(&shapes::Circle {
                radius,
                ..default()
            })
            .fill(render_settings.pin_color)
            .build(),
            transform: Transform::from_translation(translation),
            bounding_box: BoundingBox::circle_new(radius, false),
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
}

impl PinLabelBundle {
    pub fn new(
        label: String,
        text_color: TextColor,
        text_font: TextFont,
        translation: Vec3,
    ) -> Self {
        Self {
            pin_label: PinLabel,
            text_2d: Text2d(label),
            text_layout: TextLayout::justify(Justify::Center),
            text_color,
            text_font,
            transform: Transform::from_translation(translation),
        }
    }
}
