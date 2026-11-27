use bevy::prelude::*;

use crate::model::{
    devices::{device::Device, generic_chip::GenericChip},
    pin::{DevicePins, PinModel},
    position::Position,
};

#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct Not;

impl Device for Not {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            Not,
            GenericChip::new(Self::device_id()),
            position,
            related!(DevicePins[
                PinModel::input("A"),
                PinModel::output("Q")
            ]),
        )
    }

    fn device_id() -> &'static str {
        "NOT"
    }
}
