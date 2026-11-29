//! The simulation layer: advances the circuit state stored in the model.
//!
//! Depends on the model layer only.
//!
//! The simulation runs on its own clock, so it is independent of the frame rate.
//! It can be paused, stepped and run at different speeds, see [`control`]. Every tick:
//! 1. clocks toggle their output (see [`clock`]),
//! 2. the outputs set from outside (switches, clocks, ...) are read into the netlist,
//! 3. chips compute their outputs from their inputs (see [`step::evaluate_chips`]),
//! 4. every net passes the signal of its drivers to its readers (see [`step::resolve_nets`]).
//!
//! So a signal passes one chip per tick. The simulation works on the compiled [`netlist`],
//! the signals are written to the models once per frame.
//!
//! [`timing`] finds how fast the clock of a circuit may run.

pub mod clock;
pub mod control;
pub mod netlist;
pub mod step;
pub mod timing;

use bevy::prelude::*;

use clock::tick_clocks;
use control::{
    advance_simulation, count_tick, handle_simulation_controls, ChangeSimulationSpeed,
    SimulationClock, SimulationControl, SimulationTick, StepSimulation, ToggleSimulation,
};
use netlist::{
    mark_netlist_dirty, mark_netlist_dirty_on_load, mark_netlist_dirty_on_remove, netlist_changed,
    netlist_is_dirty, read_external_drivers, rebuild_netlist, write_back_signals, Netlist,
};
use step::{evaluate_chips, evaluate_memories, resolve_nets};
use timing::{handle_analyze_timing, AnalyzeTiming};

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Netlist>()
            .init_resource::<SimulationClock>()
            .init_resource::<SimulationControl>()
            .add_message::<ToggleSimulation>()
            .add_message::<StepSimulation>()
            .add_message::<ChangeSimulationSpeed>()
            .add_message::<AnalyzeTiming>()
            .add_observer(mark_netlist_dirty)
            .add_observer(mark_netlist_dirty_on_remove)
            .add_observer(mark_netlist_dirty_on_load)
            .add_systems(
                SimulationTick,
                (
                    rebuild_netlist.run_if(netlist_is_dirty),
                    tick_clocks,
                    read_external_drivers,
                    evaluate_chips,
                    evaluate_memories,
                    resolve_nets,
                    count_tick,
                )
                    .chain(),
            )
            // before Update, so the views show the result of the ticks in the same frame
            .add_systems(
                PreUpdate,
                (
                    advance_simulation,
                    write_back_signals.run_if(netlist_changed),
                )
                    .chain(),
            )
            // a single step is run by a command in Update
            .add_systems(
                Update,
                (
                    handle_simulation_controls,
                    handle_analyze_timing.run_if(on_message::<AnalyzeTiming>),
                ),
            )
            .add_systems(PostUpdate, write_back_signals.run_if(netlist_changed));
    }
}
