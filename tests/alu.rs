//! The 8 bit ALU made as custom chip.

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::{
    builder::{
        blocks::{alu_chip, ALU_CHIP, ALU_OPERATIONS},
        CircuitBuilder,
    },
    model::{
        pin::DevicePins,
        signal::{Signal, SignalState, Value},
    },
};

/// What the ALU computes, with the flags Z, C and N.
fn expected(op: u64, a: u64, b: u64) -> (u64, bool, bool, bool) {
    let (y, carry) = match op {
        0 => (a + b, a + b > 0xFF),
        // A + NOT B + 1, the carry is high when there is no borrow
        1 => (a + (!b & 0xFF) + 1, a + (!b & 0xFF) + 1 > 0xFF),
        2 => (a & b, false),
        3 => (a | b, false),
        4 => (a ^ b, false),
        5 => (!a, false),
        6 => (a, false),
        _ => (b, false),
    };
    let y = y & 0xFF;
    (y, y == 0, carry, y >> 7 & 1 == 1)
}

#[test]
fn the_alu_chip_computes_every_operation() {
    let mut circuit = TestCircuit::new();
    let definition = alu_chip(circuit.app.world_mut()).unwrap();
    let pins: Vec<(&str, u8)> = definition
        .inputs
        .iter()
        .chain(&definition.outputs)
        .map(|pin| (pin.label.as_str(), pin.width))
        .collect();
    assert_eq!(
        pins,
        [
            ("OP", 3),
            ("B", 8),
            ("A", 8),
            ("N", 1),
            ("C", 1),
            ("Z", 1),
            ("Y", 8)
        ],
        "inputs and outputs from the bottom"
    );

    let mut builder = CircuitBuilder::new();
    let alu = builder.place(ALU_CHIP, 0.0, 0.0);
    let (a, b, op) = (
        builder.place("BUS IN", -400.0, 200.0),
        builder.place("BUS IN", -400.0, 0.0),
        builder.place("BUS IN", -400.0, -200.0),
    );
    builder.width(op, 3);
    let y = builder.place("BUS OUT", 400.0, 200.0);
    let flags: Vec<_> = (0..3)
        .map(|i| builder.place("LED", 400.0, -50.0 * i as f32))
        .collect();
    builder.connect(a.pin("Q"), alu.pin("A"));
    builder.connect(b.pin("Q"), alu.pin("B"));
    builder.connect(op.pin("Q"), alu.pin("OP"));
    builder.connect(alu.pin("Y"), y.pin("Q"));
    for (flag, light) in ["Z", "C", "N"].iter().zip(&flags) {
        builder.connect(alu.pin(*flag), light.pin("Q"));
    }
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();

    let set = |circuit: &mut TestCircuit, device, bits| {
        let pin = circuit
            .app
            .world()
            .get::<DevicePins>(built.device(device))
            .unwrap()[0];
        circuit
            .app
            .world_mut()
            .get_mut::<SignalState>(pin)
            .unwrap()
            .set_value(Value { bits, conflict: 0 });
    };

    for (a_value, b_value) in [
        (100, 57),
        (200, 100),
        (57, 100),
        (0, 0),
        (255, 1),
        (0x0F, 0xF0),
        (128, 128),
        (1, 1),
    ] {
        for (op_value, name) in ALU_OPERATIONS.iter().enumerate() {
            set(&mut circuit, a, a_value);
            set(&mut circuit, b, b_value);
            set(&mut circuit, op, op_value as u64);
            circuit.tick(30);

            let y_pin = circuit.pin(built.device(y), "Q");
            let result = circuit
                .app
                .world()
                .get::<SignalState>(y_pin)
                .unwrap()
                .get_value();
            let lit: Vec<bool> = flags
                .iter()
                .map(|&light| circuit.pin_signal(built.device(light), "Q") == Signal::High)
                .collect();
            let (want, zero, carry, negative) = expected(op_value as u64, a_value, b_value);
            assert_eq!(
                result,
                Value {
                    bits: want,
                    conflict: 0
                },
                "{name} with A = {a_value}, B = {b_value}"
            );
            assert_eq!(
                lit[0], zero,
                "Z of {name} with A = {a_value}, B = {b_value}"
            );
            assert_eq!(
                lit[2], negative,
                "N of {name} with A = {a_value}, B = {b_value}"
            );
            if op_value < 2 {
                assert_eq!(
                    lit[1], carry,
                    "C of {name} with A = {a_value}, B = {b_value}"
                );
            }
        }
    }
}
