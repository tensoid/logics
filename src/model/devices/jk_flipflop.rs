use bevy::prelude::*;

use crate::model::{
    devices::{device::Device, generic_chip::GenericChip},
    pin::{DevicePins, PinModel},
    position::Position,
};

#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct JKFlipFlop;

impl Device for JKFlipFlop {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            JKFlipFlop,
            GenericChip::new(Self::device_id()),
            position,
            related!(DevicePins[
                PinModel::input("K"),
                PinModel::input("C"),
                PinModel::input("J"),
                PinModel::output("Q")
            ]),
        )
    }

    fn device_id() -> &'static str {
        "JK-FF"
    }
}
