//! Common device view types and model -> view synchronization.

use bevy::prelude::*;
use moonshine_core::kind::Kind;
use moonshine_view::prelude::*;

use crate::{
    model::{devices::device::DeviceModel, position::Position, rotation::Rotation},
    view::bounding_box::BoundingBox,
};

#[derive(Component)]
pub struct DeviceView;

#[derive(Bundle)]
pub struct DeviceViewBundle {
    device_view: DeviceView,
    bounding_box: BoundingBox,
    transform: Transform,
    visibility: Visibility,
}

impl DeviceViewBundle {
    pub fn new(position: Position, rotation: Rotation, extents: Vec2) -> Self {
        Self {
            device_view: DeviceView,
            bounding_box: BoundingBox::rect_with_offset(
                extents / Vec2::new(2.0, 2.0),
                Vec2::ZERO,
                true,
            ),
            transform: Transform {
                translation: position.to_translation(0.0),
                rotation: Quat::from_rotation_z(rotation.0),
                ..default()
            },
            visibility: Visibility::default(),
        }
    }
}

pub struct DeviceViewKind;

impl Kind for DeviceViewKind {
    type Filter = With<DeviceModel>;
}

impl ViewableKind for DeviceViewKind {}

pub fn update_device_positions(
    devices: Query<(&Viewable<DeviceViewKind>, &Position), Changed<Position>>,
    mut transform: Query<&mut Transform>,
) {
    for (viewable, position) in devices.iter() {
        let view = viewable.view();
        let mut transform = transform.get_mut(view.entity()).unwrap();
        transform.translation = position.to_translation(transform.translation.z);
    }
}

pub fn update_device_rotation(
    devices: Query<(&Viewable<DeviceViewKind>, &Rotation), Changed<Rotation>>,
    mut transform: Query<&mut Transform>,
) {
    for (viewable, rotation) in devices.iter() {
        let view = viewable.view();
        let mut transform = transform.get_mut(view.entity()).unwrap();
        transform.rotation = Quat::from_rotation_z(rotation.0);
    }
}
