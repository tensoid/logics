//! Generic chip model, shared by all builtin logic chips.

use bevy::prelude::*;

use crate::model::devices::device::DeviceModel;

#[derive(Component, Clone, Reflect)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct GenericChip {
    pub name: String,
}

impl GenericChip {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}
