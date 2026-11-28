//! Common device view types and model -> view synchronization.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_core::kind::Kind;
use moonshine_view::prelude::*;

use crate::{
    model::{
        devices::{action::DeviceAction, device::DeviceModel},
        position::Position,
        rotation::Rotation,
    },
    view::{bounding_box::BoundingBox, render_settings::CircuitBoardRenderingSettings},
};

/// The root entity of a device view, all parts of the view are its children.
#[derive(Component)]
#[require(Transform, Visibility)]
pub struct DeviceView {
    /// Size of the device body, before rotation.
    pub extents: Vec2,
}

/// The root of a device view, placed like its model.
pub fn device_view(position: Position, rotation: Rotation, extents: Vec2) -> impl Bundle {
    (
        DeviceView { extents },
        BoundingBox::rect(extents / 2.0),
        Transform {
            translation: position.to_translation(0.0),
            rotation: Quat::from_rotation_z(rotation.0),
            ..default()
        },
    )
}

/// The body of a device: a rounded rectangle with an outline.
pub fn device_body(
    render_settings: &CircuitBoardRenderingSettings,
    extents: Vec2,
    color: Color,
) -> impl Bundle {
    (
        Name::new("Body"),
        ShapeBuilder::with(&shapes::Rectangle {
            extents,
            radii: Some(BorderRadii::single(render_settings.device_border_radius)),
            ..default()
        })
        .fill(color)
        .stroke((
            render_settings.device_stroke_color,
            render_settings.device_stroke_width,
        ))
        .build(),
    )
}

/// A centered text on a device, e.g. the name of a chip.
/// Not pickable, so it does not hide what is below it from the pointer.
pub fn device_label(
    text: impl Into<String>,
    font: &Handle<Font>,
    font_size: f32,
    translation: Vec3,
) -> impl Bundle {
    (
        Name::new("Label"),
        Text2d::new(text),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(font_size),
            ..default()
        },
        TextColor(Color::BLACK),
        TextLayout::justify(Justify::Center),
        Transform::from_translation(translation),
        Pickable::IGNORE,
    )
}

pub struct DeviceViewKind;

/// A part of a device view that performs an action when clicked, e.g. the switch button.
/// Has to be pickable.
#[derive(Component, Clone, Copy)]
pub struct DeviceButton(pub DeviceAction);

impl Kind for DeviceViewKind {
    type Filter = With<DeviceModel>;
}

impl ViewableKind for DeviceViewKind {}

pub fn update_device_positions(
    devices: Query<(&Viewable<DeviceViewKind>, &Position), Changed<Position>>,
    mut transform: Query<&mut Transform>,
) {
    for (viewable, position) in devices.iter() {
        let Ok(mut transform) = transform.get_mut(viewable.view().entity()) else {
            continue;
        };
        transform.translation = position.to_translation(transform.translation.z);
    }
}

pub fn update_device_rotation(
    devices: Query<(&Viewable<DeviceViewKind>, &Rotation), Changed<Rotation>>,
    mut transform: Query<&mut Transform>,
) {
    for (viewable, rotation) in devices.iter() {
        let Ok(mut transform) = transform.get_mut(viewable.view().entity()) else {
            continue;
        };
        transform.rotation = Quat::from_rotation_z(rotation.0);
    }
}
