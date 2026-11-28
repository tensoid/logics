//! The model layer: all saved circuit data and the rules that keep it consistent.
//!
//! Must not depend on any other layer (simulation, view, interaction, ...).
//!
//! Models reference each other with entity relationships
//! (pin → device, segment → pins or nodes), so lookups are direct and despawning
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
    cleanup::cleanup_wires, EndOfSegments, SegmentEnd, SegmentStart, StartOfSegments, WireNode,
    WireSegment,
};

pub struct ModelPlugin;

impl Plugin for ModelPlugin {
    fn build(&self, app: &mut App) {
        // Saved types are registered explicitly, so saving does not depend on
        // bevy's `reflect_auto_register` feature.
        app.add_message::<editor::EditCommitted>()
            .add_message::<crate::notification::Notification>()
            .register_type::<Signal>()
            .register_type::<SignalState>()
            .register_type::<PinType>()
            .register_type::<PinModel>()
            .register_type::<PinOf>()
            .register_type::<DevicePins>()
            .register_type::<WireSegment>()
            .register_type::<WireNode>()
            .register_type::<SegmentStart>()
            .register_type::<SegmentEnd>()
            .register_type::<StartOfSegments>()
            .register_type::<EndOfSegments>()
            .add_plugins(DeviceModelPlugin);

        // after every edit, before it is recorded for undo (in `Last`)
        app.add_systems(
            PostUpdate,
            cleanup_wires.run_if(on_message::<editor::EditCommitted>),
        );
    }
}
