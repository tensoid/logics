//! Building circuits from code with automatically routed wires.

mod common;

use bevy::{ecs::system::RunSystemOnce, prelude::*};
use common::TestCircuit;
use logics::{
    builder::{blocks::adder, BuildError, CircuitBuilder},
    model::{
        devices::hex::{hex_signals, hex_value, HEX_PIN_LABELS},
        grid::snap_to_grid,
        signal::{Signal, SignalState},
        wire::{WireGraph, WireSegment},
    },
};

/// Every segment is horizontal or vertical and ends on grid points.
fn assert_wires_are_tidy(circuit: &mut TestCircuit) {
    let world = circuit.app.world_mut();
    let segments: Vec<Entity> = world
        .query_filtered::<Entity, With<WireSegment>>()
        .iter(world)
        .collect();
    let points: Vec<[Vec2; 2]> = world
        .run_system_once(move |graph: WireGraph| -> Vec<[Vec2; 2]> {
            segments.iter().filter_map(|&s| graph.points(s)).collect()
        })
        .unwrap();
    for [a, b] in points {
        assert!(a.x == b.x || a.y == b.y, "diagonal segment from {a} to {b}");
        assert_eq!(a, snap_to_grid(a));
        assert_eq!(b, snap_to_grid(b));
    }
}

#[test]
fn a_built_circuit_works() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let switch = builder.place("SWITCH", -200.0, 0.0);
    // not in a straight line, the wire needs bends
    let not = builder.place("NOT", 0.0, 100.0);
    let display = builder.place("DISPLAY", 200.0, -50.0);
    builder.connect(switch.pin("Q"), not.pin("A"));
    builder.connect(not.pin("Q"), display.pin("Q"));

    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    assert_wires_are_tidy(&mut circuit);

    let (switch, display) = (built.device(switch), built.device(display));
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(display, "Q"), Signal::High);
    circuit.set_switch(switch, Signal::High);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(display, "Q"), Signal::Low);
}

#[test]
fn a_built_4_bit_adder_adds() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let adder = adder(&mut builder, 4);
    let (a, b, sum, carry_out) = (adder.a[0], adder.b[0], adder.sum[0], adder.carry_out);

    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    assert_wires_are_tidy(&mut circuit);

    let (a, b, sum, carry_out) = (
        built.device(a),
        built.device(b),
        built.device(sum),
        built.device(carry_out),
    );
    for x in 0..16u8 {
        for y in 0..16u8 {
            for (device, value) in [(a, x), (b, y)] {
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
            circuit.tick(16);
            let bits: Vec<_> = HEX_PIN_LABELS
                .iter()
                .map(|label| circuit.pin_signal(sum, label))
                .collect();
            let carry = circuit.pin_signal(carry_out, "Q") == Signal::High;
            let result = hex_value(bits).unwrap() as u16 + if carry { 16 } else { 0 };
            assert_eq!(result, (x + y) as u16, "{x} + {y}");
        }
    }
}

#[test]
fn mistakes_are_reported() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    builder.place("FOO", 0.0, 0.0);
    assert!(matches!(
        builder.build(circuit.app.world_mut()),
        Err(BuildError::UnknownDevice(_))
    ));

    let mut builder = CircuitBuilder::new();
    let not = builder.place("NOT", 0.0, 0.0);
    let other = builder.place("NOT", 200.0, 0.0);
    builder.connect(not.pin("X"), other.pin("A"));
    assert!(matches!(
        builder.build(circuit.app.world_mut()),
        Err(BuildError::UnknownPin { .. })
    ));

    let mut builder = CircuitBuilder::new();
    builder.place("NOT", 0.0, 0.0);
    builder.place("NOT", 25.0, 0.0);
    assert!(matches!(
        builder.build(circuit.app.world_mut()),
        Err(BuildError::Overlap { .. })
    ));
}

#[test]
fn a_built_8_bit_adder_adds() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let adder = adder(&mut builder, 8);
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    assert_wires_are_tidy(&mut circuit);

    let digits = |devices: &[logics::builder::DeviceRef]| -> Vec<Entity> {
        devices.iter().map(|&device| built.device(device)).collect()
    };
    let (a, b, sum) = (digits(&adder.a), digits(&adder.b), digits(&adder.sum));
    let carry_out = built.device(adder.carry_out);

    check_8_bit_adder(&mut circuit, &a, &b, &sum, carry_out);
}

/// Checks an 8-bit adder with two hex digits per number on edge cases and a spread of values.
fn check_8_bit_adder(
    circuit: &mut TestCircuit,
    a: &[Entity],
    b: &[Entity],
    sum: &[Entity],
    carry_out: Entity,
) {
    let set = |circuit: &mut TestCircuit, inputs: &[Entity], value: u16| {
        for (digit, &device) in inputs.iter().enumerate() {
            let nibble = (value >> (4 * digit) & 0xF) as u8;
            for (label, signal) in HEX_PIN_LABELS.iter().zip(hex_signals(nibble)) {
                let pin = circuit.pin(device, label);
                circuit
                    .app
                    .world_mut()
                    .get_mut::<SignalState>(pin)
                    .unwrap()
                    .set_signal(signal);
            }
        }
    };

    // edge cases and a spread of other values
    let values: Vec<u16> = [0, 1, 0x0F, 0x10, 0x7F, 0x80, 0xFE, 0xFF]
        .into_iter()
        .chain((0..256).step_by(37))
        .collect();
    for &x in &values {
        for &y in &values {
            set(circuit, a, x);
            set(circuit, b, y);
            circuit.tick(30);
            let mut result = 0u16;
            for (digit, &device) in sum.iter().enumerate() {
                let bits: Vec<_> = HEX_PIN_LABELS
                    .iter()
                    .map(|label| circuit.pin_signal(device, label))
                    .collect();
                result |= (hex_value(bits).unwrap() as u16) << (4 * digit);
            }
            if circuit.pin_signal(carry_out, "Q") == Signal::High {
                result |= 0x100;
            }
            assert_eq!(result, x + y, "{x} + {y}");
        }
    }
}

#[test]
fn an_adder_from_full_adder_chips_adds() {
    use logics::builder::blocks::{adder_from_chips, full_adder_chip};

    let mut circuit = TestCircuit::new();
    full_adder_chip(circuit.app.world_mut()).unwrap();
    let mut builder = CircuitBuilder::new();
    let adder = adder_from_chips(&mut builder, 8);
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    assert_wires_are_tidy(&mut circuit);

    let digits = |devices: &[logics::builder::DeviceRef]| -> Vec<Entity> {
        devices.iter().map(|&device| built.device(device)).collect()
    };
    check_8_bit_adder(
        &mut circuit,
        &digits(&adder.a),
        &digits(&adder.b),
        &digits(&adder.sum),
        built.device(adder.carry_out),
    );
}
