//! The simulation layer: advances the circuit state stored in the model.
//!
//! Depends on the model layer only.
//!
//! The simulation runs on its own clock, so it is independent of the frame rate.
//! It can be paused, stepped and run at different speeds, see [`control`]. Every tick:
//! 1. clocks toggle their output (see [`clock`]),
//! 2. chips compute their outputs from their inputs (see [`step::evaluate_chips`]),
//! 3. every net passes the signal of its drivers to its readers (see [`step::resolve_nets`]).
//!
//! So a signal passes one chip per tick.

pub mod clock;
pub mod control;
pub mod netlist;
pub mod step;

use bevy::prelude::*;

use clock::tick_clocks;
use control::{
    advance_simulation, count_tick, handle_simulation_controls, ChangeSimulationSpeed,
    SimulationClock, SimulationControl, SimulationTick, StepSimulation, ToggleSimulation,
};
use netlist::{
    mark_netlist_dirty, mark_netlist_dirty_on_load, mark_netlist_dirty_on_remove, netlist_is_dirty,
    rebuild_netlist, Netlist,
};
use step::{evaluate_chips, resolve_nets};

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Netlist>()
            .init_resource::<SimulationClock>()
            .init_resource::<SimulationControl>()
            .add_message::<ToggleSimulation>()
            .add_message::<StepSimulation>()
            .add_message::<ChangeSimulationSpeed>()
            .add_observer(mark_netlist_dirty)
            .add_observer(mark_netlist_dirty_on_remove)
            .add_observer(mark_netlist_dirty_on_load)
            .add_systems(
                SimulationTick,
                (
                    rebuild_netlist.run_if(netlist_is_dirty),
                    tick_clocks,
                    evaluate_chips,
                    resolve_nets,
                    count_tick,
                )
                    .chain(),
            )
            // before Update, so the views show the result of the ticks in the same frame
            .add_systems(PreUpdate, advance_simulation)
            .add_systems(Update, handle_simulation_controls);
    }
}
