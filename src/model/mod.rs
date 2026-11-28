//! The model layer: all saved circuit data and the rules that keep it consistent.
//!
//! Must not depend on any other layer (simulation, view, interaction, ...).
//!
//! Models reference each other with entity relationships
//! (pin → device, wire → pins, joint → wire), so lookups are direct and despawning
//! a model despawns everything that depends on it.
//!
//! All reflected model types use `#[type_path = "logics"]`.
//! Save files store the type path of every component, so pinning it keeps
//! save files compatible when types are moved between modules.

pub mod chips;
pub mod devices;
pub mod editor;
pub mod grid;
pub mod pin;
pub mod position;
pub mod rotation;
pub mod signal;
pub mod wire;

use bevy::prelude::*;

use devices::DeviceModelPlugin;
use pin::{DevicePins, PinModel, PinOf, PinType};
use signal::{Signal, SignalState};
use wire::{
    EndOfWires, JointOf, StartOfWires, WireEnd, WireJointModel, WireJoints, WireModel, WireStart,
};

pub struct ModelPlugin;

impl Plugin for ModelPlugin {
    fn build(&self, app: &mut App) {
        // Saved types are registered explicitly, so saving does not depend on
        // bevy's `reflect_auto_register` feature.
        app.add_message::<editor::EditCommitted>()
            .register_type::<Signal>()
            .register_type::<SignalState>()
            .register_type::<PinType>()
            .register_type::<PinModel>()
            .register_type::<PinOf>()
            .register_type::<DevicePins>()
            .register_type::<WireModel>()
            .register_type::<WireStart>()
            .register_type::<WireEnd>()
            .register_type::<StartOfWires>()
            .register_type::<EndOfWires>()
            .register_type::<WireJointModel>()
            .register_type::<JointOf>()
            .register_type::<WireJoints>()
            .add_plugins(DeviceModelPlugin);
    }
}
