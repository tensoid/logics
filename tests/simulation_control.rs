//! Pausing, stepping and the speed of the simulation.

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::{
    model::signal::Signal::*,
    simulation::control::{
        ChangeSimulationSpeed, SimulationControl, StepSimulation, ToggleSimulation, SPEEDS,
    },
};

/// switch ── NOT ── display
fn not_circuit() -> (TestCircuit, Entity, Entity) {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", 0.0, 0.0);
    let display = circuit.place("DISPLAY", 0.0, 0.0);
    let pins = [
        circuit.pin(switch, "Q"),
        circuit.pin(not, "A"),
        circuit.pin(not, "Q"),
        circuit.pin(display, "Q"),
    ];
    circuit.wire(pins[0], pins[1]);
    circuit.wire(pins[2], pins[3]);
    circuit.tick(5);
    (circuit, switch, display)
}

fn ticks(circuit: &TestCircuit) -> u64 {
    circuit.app.world().resource::<SimulationControl>().ticks
}

#[test]
fn a_paused_simulation_does_not_tick() {
    let (mut circuit, switch, display) = not_circuit();
    assert_eq!(circuit.pin_signal(display, "Q"), High);

    circuit.send(ToggleSimulation);
    let paused_at = ticks(&circuit);
    circuit.set_switch(switch, High);
    circuit.tick(10);
    assert_eq!(ticks(&circuit), paused_at);
    assert_eq!(
        circuit.pin_signal(display, "Q"),
        High,
        "changed while paused"
    );

    circuit.send(ToggleSimulation);
    circuit.tick(5);
    assert!(ticks(&circuit) > paused_at);
    assert_eq!(circuit.pin_signal(display, "Q"), Low);
}

#[test]
fn a_step_runs_exactly_one_tick_and_pauses() {
    let (mut circuit, switch, display) = not_circuit();
    circuit.set_switch(switch, High);

    // stepping a running simulation pauses it
    let before = ticks(&circuit);
    circuit.send(StepSimulation);
    assert!(circuit.app.world().resource::<SimulationControl>().paused);
    // the update of the step can also contain a regular tick before the pause takes effect
    let after_first_step = ticks(&circuit);
    assert!((before + 1..=before + 2).contains(&after_first_step));

    circuit.tick(10);
    assert_eq!(ticks(&circuit), after_first_step, "ticked while paused");

    // switch → NOT input and NOT → display take one tick each
    circuit.send(StepSimulation);
    assert_eq!(ticks(&circuit), after_first_step + 1);
    circuit.send(StepSimulation);
    assert_eq!(ticks(&circuit), after_first_step + 2);
    assert_eq!(circuit.pin_signal(display, "Q"), Low);
}

#[test]
fn the_speed_changes_the_tick_rate() {
    let mut circuit = TestCircuit::new();
    // every update of the test app takes one tick of real time; measured over many updates,
    // because time that is not enough for a tick is carried over to the next update
    let ticks_per_update = |circuit: &mut TestCircuit| {
        let before = ticks(circuit);
        circuit.tick(40);
        let per_update = (ticks(circuit) - before) as f64 / 40.0;
        // round to the nearest 1/40, a tick may be carried over at the end
        (per_update * 20.0).round() / 20.0
    };
    assert_eq!(ticks_per_update(&mut circuit), 1.0);

    circuit.send(ChangeSimulationSpeed { faster: true });
    assert_eq!(
        circuit.app.world().resource::<SimulationControl>().speed(),
        2.0
    );
    assert_eq!(ticks_per_update(&mut circuit), 2.0);

    circuit.send(ChangeSimulationSpeed { faster: false });
    circuit.send(ChangeSimulationSpeed { faster: false });
    assert_eq!(
        circuit.app.world().resource::<SimulationControl>().speed(),
        0.5
    );
    assert_eq!(ticks_per_update(&mut circuit), 0.5);

    // the speed stays within the presets
    for _ in 0..SPEEDS.len() + 2 {
        circuit.send(ChangeSimulationSpeed { faster: false });
    }
    let control = circuit.app.world().resource::<SimulationControl>();
    assert!(control.is_slowest());
    assert_eq!(control.speed(), SPEEDS[0]);
}

#[test]
fn the_speed_does_not_change_fixed_update() {
    let mut circuit = TestCircuit::new();
    let timestep = |circuit: &TestCircuit| circuit.app.world().resource::<Time<Fixed>>().timestep();
    let default_timestep = timestep(&circuit);

    circuit.send(ChangeSimulationSpeed { faster: true });
    circuit.send(ChangeSimulationSpeed { faster: true });
    assert_eq!(timestep(&circuit), default_timestep);
}

#[test]
fn the_fastest_speed_runs_as_many_ticks_as_fit_into_a_frame() {
    let mut circuit = TestCircuit::new();
    for _ in 0..SPEEDS.len() {
        circuit.send(ChangeSimulationSpeed { faster: true });
    }
    let control = circuit.app.world().resource::<SimulationControl>();
    assert!(control.is_fastest());
    assert!(control.speed().is_infinite());

    // an update of the test app takes one tick of real time, at 1x it runs one tick
    let before = ticks(&circuit);
    circuit.tick(1);
    assert!(
        ticks(&circuit) - before >= 50,
        "at least one batch of ticks per frame"
    );
}
