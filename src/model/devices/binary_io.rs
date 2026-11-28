//! Binary switch (input) and binary display (output) models.

use bevy::prelude::*;

use crate::model::{
    devices::device::{Device, DeviceCategory, DeviceInfo, DeviceModel, DeviceSymbol},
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

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "SWITCH",
            category: DeviceCategory::InputOutput,
            inputs: 0,
            outputs: 1,
            symbol: DeviceSymbol::Power,
        }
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

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "DISPLAY",
            category: DeviceCategory::InputOutput,
            inputs: 1,
            outputs: 0,
            symbol: DeviceSymbol::Text("0"),
        }
    }
}
