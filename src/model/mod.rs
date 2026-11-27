//! The model layer: all saved circuit data and the rules that keep it consistent.
//!
//! Must not depend on any other layer (simulation, view, interaction, ...).
//!
//! All reflected model types use `#[type_path = "logics"]`.
//! Save files store the type path of every component, so pinning it keeps
//! save files compatible when types are moved between modules.

pub mod base;
pub mod devices;
pub mod editor;
pub mod pin;
pub mod position;
pub mod rotation;
pub mod signal;
pub mod wire;

use bevy::prelude::*;

use base::{ModelId, ModelRegistry};
use devices::DeviceModelPlugin;
use pin::on_remove_pin_model_collection;
use signal::SignalState;
use wire::{on_remove_wire, WireJointModel, WireModel, WireNodes};

pub struct ModelPlugin;

impl Plugin for ModelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ModelRegistry>()
            .register_type::<SignalState>()
            .register_type::<ModelId>()
            .register_type::<ModelRegistry>()
            .register_type::<WireNodes>()
            .register_type::<WireJointModel>()
            .register_type::<WireModel>()
            .add_observer(on_remove_pin_model_collection)
            .add_observer(on_remove_wire)
            .add_plugins(DeviceModelPlugin);
    }
}
