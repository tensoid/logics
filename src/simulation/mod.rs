//! The simulation layer: advances the circuit state stored in the model.
//!
//! Depends on the model layer only.
//!
//! The simulation runs in [`FixedUpdate`] at [`TICKS_PER_SECOND`], so it is independent
//! of the frame rate. Every tick:
//! 1. clocks toggle their output (see [`clock`]),
//! 2. chips compute their outputs from their inputs (see [`step::evaluate_chips`]),
//! 3. every net passes the signal of its drivers to its readers (see [`step::resolve_nets`]).
//!
//! So a signal passes one chip per tick.

pub mod clock;
pub mod netlist;
pub mod step;

use bevy::prelude::*;

use clock::tick_clocks;
use netlist::{
    mark_netlist_dirty, mark_netlist_dirty_on_load, mark_netlist_dirty_on_remove, netlist_is_dirty,
    rebuild_netlist, Netlist,
};
use step::{evaluate_chips, resolve_nets};

/// Simulation steps per second.
pub const TICKS_PER_SECOND: f64 = 60.0;

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND))
            .init_resource::<Netlist>()
            .add_observer(mark_netlist_dirty)
            .add_observer(mark_netlist_dirty_on_remove)
            .add_observer(mark_netlist_dirty_on_load)
            .add_systems(
                FixedUpdate,
                (
                    rebuild_netlist.run_if(netlist_is_dirty),
                    tick_clocks,
                    evaluate_chips,
                    resolve_nets,
                )
                    .chain(),
            );
    }
}
