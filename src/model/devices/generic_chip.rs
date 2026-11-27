//! Generic chip model, shared by all builtin logic chips.

use bevy::prelude::*;

use crate::model::{
    devices::device::DeviceModelBundle, pin::PinModelCollection, position::Position,
};

#[derive(Component, Clone, Reflect)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct GenericChip {
    pub name: String,
}

#[derive(Bundle, Clone)]
pub struct GenericChipBundle {
    chip: GenericChip,
    pin_model_collection: PinModelCollection,
    model_bundle: DeviceModelBundle,
}

impl GenericChipBundle {
    pub fn new(position: Position, pin_model_collection: PinModelCollection, name: String) -> Self {
        Self {
            chip: GenericChip { name },
            pin_model_collection,
            model_bundle: DeviceModelBundle::new(position),
        }
    }
}
