use bevy::prelude::*;

use crate::model::{
    devices::{device::Device, generic_chip::GenericChip},
    pin::{DevicePins, PinModel},
    position::Position,
};

#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct DFlipFlop;

impl Device for DFlipFlop {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            DFlipFlop,
            GenericChip::new(Self::device_id()),
            position,
            related!(DevicePins[
                PinModel::input("C"),
                PinModel::input("D"),
                PinModel::output("Q")
            ]),
        )
    }

    fn device_id() -> &'static str {
        "D-FF"
    }
}
