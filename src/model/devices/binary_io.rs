//! Binary switch (input) and binary display (output) models.

use bevy::prelude::*;

use crate::model::{
    devices::device::{Device, DeviceModelBundle},
    pin::{PinModel, PinModelCollection},
    position::Position,
};

#[derive(Component, Reflect, Clone)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct BinarySwitch;

impl Device for BinarySwitch {
    fn create_bundle(position: Position) -> impl Bundle {
        BinarySwitchBundle::new(position)
    }

    fn device_id() -> &'static str {
        "SWITCH"
    }
}

#[derive(Bundle, Clone)]
pub struct BinarySwitchBundle {
    binary_switch: BinarySwitch,
    device_model_bundle: DeviceModelBundle,
    pin_model_collection: PinModelCollection,
}

impl BinarySwitchBundle {
    fn new(position: Position) -> Self {
        Self {
            binary_switch: BinarySwitch,
            device_model_bundle: DeviceModelBundle::new(position),
            pin_model_collection: PinModelCollection(vec![PinModel::new_output("Q".into())]),
        }
    }
}

#[derive(Component, Reflect, Clone)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct BinaryDisplay;

impl Device for BinaryDisplay {
    fn create_bundle(position: Position) -> impl Bundle {
        BinaryDisplayBundle::new(position)
    }

    fn device_id() -> &'static str {
        "DISPLAY"
    }
}

#[derive(Bundle, Clone)]
pub struct BinaryDisplayBundle {
    binary_display: BinaryDisplay,
    device_model_bundle: DeviceModelBundle,
    pin_model_collection: PinModelCollection,
}

impl BinaryDisplayBundle {
    fn new(position: Position) -> Self {
        Self {
            binary_display: BinaryDisplay,
            device_model_bundle: DeviceModelBundle::new(position),
            pin_model_collection: PinModelCollection(vec![PinModel::new_input("Q".into())]),
        }
    }
}
