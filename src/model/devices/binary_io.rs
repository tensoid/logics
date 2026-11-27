//! Binary switch (input) and binary display (output) models.

use bevy::prelude::*;

use crate::model::{
    devices::device::{Device, DeviceModel},
    pin::{DevicePins, PinModel},
    position::Position,
};

#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct BinarySwitch;

impl Device for BinarySwitch {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            BinarySwitch,
            position,
            related!(DevicePins[PinModel::output("Q")]),
        )
    }

    fn device_id() -> &'static str {
        "SWITCH"
    }
}

#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct BinaryDisplay;

impl Device for BinaryDisplay {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            BinaryDisplay,
            position,
            related!(DevicePins[PinModel::input("Q")]),
        )
    }

    fn device_id() -> &'static str {
        "DISPLAY"
    }
}
