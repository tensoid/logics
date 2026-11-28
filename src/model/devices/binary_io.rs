//! Binary switch (input) and binary display (output) models.

use bevy::prelude::*;

use crate::model::{
    devices::{
        device::{Device, DeviceCategory, DeviceInfo, DeviceModel, DeviceSymbol},
        layout::{middle_pin_offset, Side, BUTTON_SIZE, DISPLAY_SIZE, LED_SIZE, SWITCH_SIZE},
    },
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
            related!(
                DevicePins[PinModel::output("Q", middle_pin_offset(SWITCH_SIZE, Side::Right))]
            ),
        )
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "SWITCH",
            category: DeviceCategory::InputOutput,
            inputs: 0,
            outputs: 1,
            symbol: DeviceSymbol::Power,
            size: SWITCH_SIZE,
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
            related!(DevicePins[PinModel::input("Q", middle_pin_offset(DISPLAY_SIZE, Side::Left))]),
        )
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "DISPLAY",
            category: DeviceCategory::InputOutput,
            inputs: 1,
            outputs: 0,
            symbol: DeviceSymbol::Text("0"),
            size: DISPLAY_SIZE,
        }
    }
}

/// A push button: its output is high while it is held down.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct PushButton;

impl Device for PushButton {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            PushButton,
            position,
            related!(
                DevicePins[PinModel::output("Q", middle_pin_offset(BUTTON_SIZE, Side::Right))]
            ),
        )
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "BUTTON",
            category: DeviceCategory::InputOutput,
            inputs: 0,
            outputs: 1,
            symbol: DeviceSymbol::Text("o"),
            size: BUTTON_SIZE,
        }
    }
}

/// A light that is on while its input is high.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct Led;

impl Device for Led {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            Led,
            position,
            related!(DevicePins[PinModel::input("Q", middle_pin_offset(LED_SIZE, Side::Left))]),
        )
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "LED",
            category: DeviceCategory::InputOutput,
            inputs: 1,
            outputs: 0,
            symbol: DeviceSymbol::Text("*"),
            size: LED_SIZE,
        }
    }
}
