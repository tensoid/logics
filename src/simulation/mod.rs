//! The simulation layer: advances the circuit state stored in the model.
//!
//! Depends on the model layer only.

pub mod clock;
pub mod logic;
pub mod propagation;

use bevy::prelude::*;

use crate::sets::DesignerSet;
use clock::tick_clocks;
use logic::evaluate_builtin_chips;
use propagation::{apply_signals, propagate_signals};

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                tick_clocks,
                evaluate_builtin_chips,
                propagate_signals,
                apply_signals,
            )
                .chain()
                .in_set(DesignerSet::Simulate),
        );
    }
}
