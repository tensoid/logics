//! The clock and its period.

mod common;

use bevy::prelude::*;
use common::{temp_save_path, TestCircuit};
use logics::{
    builder::CircuitBuilder,
    model::{devices::clock::Clock, signal::Signal},
    simulation::clock::{clock_period, set_clock_period},
};

/// The output of `clock` over the next `ticks` ticks.
fn signals(circuit: &mut TestCircuit, clock: Entity, ticks: usize) -> Vec<Signal> {
    (0..ticks)
        .map(|_| {
            circuit.tick(1);
            circuit.pin_signal(clock, "Q")
        })
        .collect()
}

/// How many ticks the output stays the same, from its first change on.
fn half_periods(signals: &[Signal]) -> Vec<usize> {
    let mut lengths = Vec::new();
    let mut run = 0;
    for pair in signals.windows(2) {
        run += 1;
        if pair[0] != pair[1] {
            lengths.push(run);
            run = 0;
        }
    }
    // the first run started before the signals were recorded
    lengths.into_iter().skip(1).collect()
}

#[test]
fn a_placed_clock_has_a_period_of_24_ticks() {
    let mut circuit = TestCircuit::new();
    let clock = circuit.place("CLOCK", 0.0, 0.0);
    let world = circuit.app.world();
    assert_eq!(clock_period(world.get::<Clock>(clock).unwrap()), 24);
    let signals = signals(&mut circuit, clock, 100);
    assert!(half_periods(&signals).iter().all(|&half| half == 12));
}

#[test]
fn the_period_can_be_set_in_ticks() {
    let mut circuit = TestCircuit::new();
    let clock = circuit.place("CLOCK", 0.0, 0.0);
    set_clock_period(circuit.app.world_mut(), clock, 4).unwrap();
    let signals = signals(&mut circuit, clock, 40);
    let halves = half_periods(&signals);
    assert!(halves.len() > 10);
    assert!(halves.iter().all(|&half| half == 2), "{halves:?}");

    let world = circuit.app.world_mut();
    for wrong in [0, 1, 3, 7, 100_000] {
        assert!(set_clock_period(world, clock, wrong).is_err(), "{wrong}");
    }
    assert_eq!(clock_period(world.get::<Clock>(clock).unwrap()), 4);
}

#[test]
fn the_period_is_saved() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let clock = builder.place("CLOCK", 0.0, 0.0);
    builder.period(clock, 10);
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    let world = circuit.app.world();
    assert_eq!(
        clock_period(world.get::<Clock>(built.device(clock)).unwrap()),
        10
    );

    let path = temp_save_path("clock-period");
    circuit.save(&path);
    let mut loaded = TestCircuit::new();
    assert!(loaded.load(&path));
    let world = loaded.app.world_mut();
    let clock = world.query::<&Clock>().single(world).unwrap();
    assert_eq!(clock_period(clock), 10);
}
