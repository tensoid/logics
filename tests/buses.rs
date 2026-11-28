//! Buses: bus inputs and outputs, splitters, bus parts and widths.

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::{
    builder::{BuiltCircuit, CircuitBuilder, DeviceRef},
    model::{
        devices::{
            action::{DeviceAction, PerformDeviceAction},
            width::set_device_width,
        },
        signal::{Signal::*, SignalState, Value},
        wire::{NetWidth, WireSegment},
    },
};

fn build(circuit: &mut TestCircuit, builder: CircuitBuilder) -> BuiltCircuit {
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    built
}

/// Sets the value of a bus input (or any single pin output device).
fn set(circuit: &mut TestCircuit, device: Entity, bits: u64) {
    let pin = circuit
        .app
        .world()
        .get::<logics::model::pin::DevicePins>(device)
        .unwrap()[0];
    circuit
        .app
        .world_mut()
        .get_mut::<SignalState>(pin)
        .unwrap()
        .set_value(Value { bits, conflict: 0 });
    circuit.tick(4);
}

fn value(circuit: &mut TestCircuit, device: Entity, label: &str) -> Value {
    let pin = circuit.pin(device, label);
    circuit
        .app
        .world()
        .get::<SignalState>(pin)
        .unwrap()
        .get_value()
}

fn device(built: &BuiltCircuit, device: DeviceRef) -> Entity {
    built.device(device)
}

#[test]
fn a_bus_passes_its_value_and_wraps_at_its_width() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let input = builder.place("BUS IN", -200.0, 0.0);
    let output = builder.place("BUS OUT", 200.0, 0.0);
    builder.connect(input.pin("Q"), output.pin("Q"));
    let built = build(&mut circuit, builder);
    let (input, output) = (device(&built, input), device(&built, output));

    set(&mut circuit, input, 0xA5);
    assert_eq!(value(&mut circuit, output, "Q").bits, 0xA5);

    // 4 bits: 15 + 1 wraps around to 0
    for device in [input, output] {
        set_device_width(circuit.app.world_mut(), device, 4).unwrap();
    }
    circuit.commit();
    set(&mut circuit, input, 15);
    circuit.app.world_mut().trigger(PerformDeviceAction {
        entity: input,
        action: DeviceAction::Increment,
    });
    circuit.tick(4);
    assert_eq!(value(&mut circuit, output, "Q").bits, 0);
}

#[test]
fn a_splitter_works_in_both_directions() {
    // bus in -> split -> 4 wires -> split -> bus out
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let input = builder.place("BUS IN", -400.0, 0.0);
    let split = builder.place("SPLIT", -200.0, 0.0);
    let merge = builder.place_rotated("SPLIT", 200.0, 0.0, 2);
    let output = builder.place("BUS OUT", 400.0, 0.0);
    let lights: Vec<DeviceRef> = (0..8)
        .map(|bit| builder.place("LED", 0.0, -300.0 - 50.0 * bit as f32))
        .collect();
    builder.connect(input.pin("Q"), split.pin("B"));
    for (bit, light) in lights.iter().enumerate() {
        builder.connect_all([
            split.pin(bit.to_string()),
            merge.pin(bit.to_string()),
            light.pin("Q"),
        ]);
    }
    builder.connect(merge.pin("B"), output.pin("Q"));
    let built = build(&mut circuit, builder);
    let (input, output) = (device(&built, input), device(&built, output));

    set(&mut circuit, input, 0b1001_0110);
    for (bit, &light) in lights.iter().enumerate() {
        let expected = if 0b1001_0110 >> bit & 1 == 1 {
            High
        } else {
            Low
        };
        assert_eq!(
            circuit.pin_signal(device(&built, light), "Q"),
            expected,
            "bit {bit}"
        );
    }
    assert_eq!(value(&mut circuit, output, "Q").bits, 0b1001_0110);
}

#[test]
fn an_adder_and_a_comparator_work_on_buses() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let a = builder.place("BUS IN", -300.0, 100.0);
    let b = builder.place("BUS IN", -300.0, -100.0);
    let add = builder.place("ADD", 0.0, 200.0);
    let compare = builder.place("CMP", 0.0, -200.0);
    let sum = builder.place("BUS OUT", 300.0, 200.0);
    let (less, equal, greater) = (
        builder.place("LED", 300.0, -150.0),
        builder.place("LED", 300.0, -200.0),
        builder.place("LED", 300.0, -250.0),
    );
    let carry = builder.place("LED", 300.0, 100.0);
    builder.connect_all([a.pin("Q"), add.pin("A"), compare.pin("A")]);
    builder.connect_all([b.pin("Q"), add.pin("B"), compare.pin("B")]);
    builder.connect(add.pin("S"), sum.pin("Q"));
    builder.connect(add.pin("COUT"), carry.pin("Q"));
    builder.connect(compare.pin("LT"), less.pin("Q"));
    builder.connect(compare.pin("EQ"), equal.pin("Q"));
    builder.connect(compare.pin("GT"), greater.pin("Q"));
    let built = build(&mut circuit, builder);
    let d = |reference| device(&built, reference);

    set(&mut circuit, d(a), 100);
    set(&mut circuit, d(b), 120);
    assert_eq!(value(&mut circuit, d(sum), "Q").bits, 220);
    assert_eq!(circuit.pin_signal(d(carry), "Q"), Low);
    assert_eq!(circuit.pin_signal(d(less), "Q"), High);

    set(&mut circuit, d(a), 200);
    assert_eq!(value(&mut circuit, d(sum), "Q").bits, 64, "320 - 256");
    assert_eq!(circuit.pin_signal(d(carry), "Q"), High);
    assert_eq!(circuit.pin_signal(d(greater), "Q"), High);
}

#[test]
fn pins_of_different_widths_on_one_net_are_an_error() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let input = builder.place("BUS IN", -200.0, 0.0);
    let output = builder.place("BUS OUT", 200.0, 0.0);
    builder.connect(input.pin("Q"), output.pin("Q"));
    let built = build(&mut circuit, builder);
    let (input, output) = (device(&built, input), device(&built, output));
    set(&mut circuit, input, 3);

    // the wire stays connected to the narrower pin
    set_device_width(circuit.app.world_mut(), output, 4).unwrap();
    circuit.commit();
    circuit.tick(4);

    assert_eq!(circuit.count::<With<WireSegment>>(), 1);
    let world = circuit.app.world_mut();
    let width = *world
        .query_filtered::<&NetWidth, With<WireSegment>>()
        .single(world)
        .unwrap();
    assert!(width.error);
    assert_ne!(value(&mut circuit, output, "Q").conflict, 0);

    // fixed again
    set_device_width(circuit.app.world_mut(), input, 4).unwrap();
    circuit.commit();
    circuit.tick(4);
    assert_eq!(
        value(&mut circuit, output, "Q"),
        Value {
            bits: 3,
            conflict: 0
        }
    );
}

#[test]
fn a_bus_register_follows_its_width() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let input = builder.place("BUS IN", -300.0, 0.0);
    let clock = builder.place("SWITCH", -300.0, -150.0);
    let register = builder.place("BUS REG", 0.0, 0.0);
    let output = builder.place("BUS OUT", 300.0, 0.0);
    builder.connect(input.pin("Q"), register.pin("D"));
    builder.connect(clock.pin("Q"), register.pin("C"));
    builder.connect(register.pin("Q"), output.pin("Q"));
    let built = build(&mut circuit, builder);
    let (input, clock, register, output) = (
        device(&built, input),
        device(&built, clock),
        device(&built, register),
        device(&built, output),
    );

    let segments = circuit.count::<With<WireSegment>>();
    for device in [input, register, output] {
        set_device_width(circuit.app.world_mut(), device, 16).unwrap();
    }
    circuit.commit();
    assert_eq!(
        circuit.count::<With<WireSegment>>(),
        segments,
        "the wires are kept"
    );

    set(&mut circuit, input, 0xBEEF);
    circuit.set_switch(clock, High);
    circuit.tick(4);
    assert_eq!(value(&mut circuit, output, "Q").bits, 0xBEEF);
}
