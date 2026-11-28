//! Constants, buttons, lights, plexers, registers and counters in circuits.

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::{
    builder::CircuitBuilder,
    io::unsaved::UnsavedChanges,
    model::{
        devices::{
            action::{DeviceAction, PerformDeviceAction},
            hex::{hex_signals, hex_value, HEX_PIN_LABELS},
        },
        signal::{Signal::*, SignalState},
    },
};

fn hex(circuit: &mut TestCircuit, device: Entity) -> Option<u8> {
    let signals: Vec<_> = HEX_PIN_LABELS
        .iter()
        .map(|label| circuit.pin_signal(device, label))
        .collect();
    hex_value(signals)
}

fn set_hex(circuit: &mut TestCircuit, device: Entity, value: u8) {
    for (label, signal) in HEX_PIN_LABELS.iter().zip(hex_signals(value)) {
        let pin = circuit.pin(device, label);
        circuit
            .app
            .world_mut()
            .get_mut::<SignalState>(pin)
            .unwrap()
            .set_signal(signal);
    }
}

/// A rising and a falling edge on a switch used as clock.
fn pulse(circuit: &mut TestCircuit, clock: Entity) {
    circuit.set_switch(clock, High);
    circuit.tick(3);
    circuit.set_switch(clock, Low);
    circuit.tick(3);
}

#[test]
fn a_counter_counts_clock_edges_and_resets() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let reset = builder.place("SWITCH", -250.0, -100.0);
    let clock = builder.place("SWITCH", -250.0, 100.0);
    let counter = builder.place("CNT-4", 0.0, 0.0);
    let display = builder.place("HEX OUT", 250.0, 0.0);
    builder.connect(reset.pin("Q"), counter.pin("R"));
    builder.connect(clock.pin("Q"), counter.pin("C"));
    for bit in 0..4 {
        builder.connect(counter.pin(format!("Q{bit}")), display.bit(bit));
    }
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    let (reset, clock, display) = (
        built.device(reset),
        built.device(clock),
        built.device(display),
    );

    for _ in 0..5 {
        pulse(&mut circuit, clock);
    }
    assert_eq!(hex(&mut circuit, display), Some(5));

    circuit.set_switch(reset, High);
    circuit.tick(3);
    assert_eq!(hex(&mut circuit, display), Some(0));
}

#[test]
fn a_register_keeps_its_value_until_the_next_clock_edge() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let input = builder.place("HEX IN", -250.0, 0.0);
    let clock = builder.place("SWITCH", -250.0, -200.0);
    let register = builder.place("REG-4", 0.0, 0.0);
    let output = builder.place("HEX OUT", 250.0, 0.0);
    builder.connect(clock.pin("Q"), register.pin("C"));
    for bit in 0..4 {
        builder.connect(input.bit(bit), register.pin(format!("D{bit}")));
        builder.connect(register.pin(format!("Q{bit}")), output.bit(bit));
    }
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    let (input, clock, output) = (
        built.device(input),
        built.device(clock),
        built.device(output),
    );

    set_hex(&mut circuit, input, 9);
    circuit.tick(3);
    assert_eq!(hex(&mut circuit, output), Some(0), "not stored yet");
    pulse(&mut circuit, clock);
    assert_eq!(hex(&mut circuit, output), Some(9));

    set_hex(&mut circuit, input, 4);
    circuit.tick(3);
    assert_eq!(
        hex(&mut circuit, output),
        Some(9),
        "kept until the next edge"
    );
    pulse(&mut circuit, clock);
    assert_eq!(hex(&mut circuit, output), Some(4));
}

#[test]
fn a_multiplexer_picks_the_selected_input() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let mux = builder.place("MUX-4", 0.0, 0.0);
    let s0 = builder.place("SWITCH", -300.0, -150.0);
    let s1 = builder.place("SWITCH", -300.0, -250.0);
    // only D2 is high
    for (bit, constant) in ["LOW", "LOW", "HIGH", "LOW"].iter().enumerate() {
        let source = builder.place(constant, -250.0, 100.0 + 75.0 * bit as f32);
        builder.connect(source.pin("Q"), mux.pin(format!("D{bit}")));
    }
    let light = builder.place("LED", 200.0, 0.0);
    builder.connect(s0.pin("Q"), mux.pin("S0"));
    builder.connect(s1.pin("Q"), mux.pin("S1"));
    builder.connect(mux.pin("Q"), light.pin("Q"));
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    let (s0, s1, light) = (built.device(s0), built.device(s1), built.device(light));

    for select in 0..4 {
        circuit.set_switch(s0, if select & 1 == 1 { High } else { Low });
        circuit.set_switch(s1, if select & 2 == 2 { High } else { Low });
        circuit.tick(3);
        let expected = if select == 2 { High } else { Low };
        assert_eq!(circuit.pin_signal(light, "Q"), expected, "select {select}");
    }
}

#[test]
fn a_push_button_is_high_while_held_and_is_no_edit() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let button = builder.place("BUTTON", -150.0, 0.0);
    let light = builder.place("LED", 150.0, 0.0);
    builder.connect(button.pin("Q"), light.pin("Q"));
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    // the built circuit is the saved state
    logics::history::reset(circuit.app.world_mut());
    let (button, light) = (built.device(button), built.device(light));

    let act = |circuit: &mut TestCircuit, action| {
        circuit.app.world_mut().trigger(PerformDeviceAction {
            entity: button,
            action,
        });
        circuit.tick(3);
    };
    act(&mut circuit, DeviceAction::Press);
    assert_eq!(circuit.pin_signal(light, "Q"), High);
    act(&mut circuit, DeviceAction::Release);
    assert_eq!(circuit.pin_signal(light, "Q"), Low);

    assert_eq!(
        *circuit.app.world().resource::<UnsavedChanges>(),
        UnsavedChanges(false),
        "pressing a button is not an edit"
    );
}
