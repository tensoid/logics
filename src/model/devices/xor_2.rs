use bevy::prelude::*;

use crate::model::{
    devices::{device::Device, generic_chip::GenericChip},
    pin::{DevicePins, PinModel},
    position::Position,
};

#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct Xor2;

impl Device for Xor2 {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            Xor2,
            GenericChip::new(Self::device_id()),
            position,
            related!(DevicePins[
                PinModel::input("B"),
                PinModel::input("A"),
                PinModel::output("Q")
            ]),
        )
    }

    fn device_id() -> &'static str {
        "XOR-2"
    }
}
