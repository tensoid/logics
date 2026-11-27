use bevy::prelude::*;

use crate::model::{
    devices::{device::Device, generic_chip::GenericChip},
    pin::{DevicePins, PinModel},
    position::Position,
};

#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct TFlipFlop;

impl Device for TFlipFlop {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            TFlipFlop,
            GenericChip::new(Self::device_id()),
            position,
            related!(DevicePins[
                PinModel::input("C"),
                PinModel::input("T"),
                PinModel::output("Q")
            ]),
        )
    }

    fn device_id() -> &'static str {
        "T-FF"
    }
}
