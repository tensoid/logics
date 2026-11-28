//! Hex input and hex display, and the device actions that set inputs.

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::model::{
    devices::{
        action::{DeviceAction, PerformDeviceAction},
        hex::{hex_value, HexDisplay, HEX_PIN_LABELS},
    },
    signal::Signal::*,
};

fn act(circuit: &mut TestCircuit, device: Entity, action: DeviceAction) {
    circuit.app.world_mut().trigger(PerformDeviceAction {
        entity: device,
        action,
    });
    circuit.tick(2);
}

fn value(circuit: &mut TestCircuit, device: Entity) -> Option<u8> {
    let signals: Vec<_> = HEX_PIN_LABELS
        .iter()
        .map(|label| circuit.pin_signal(device, label))
        .collect();
    hex_value(signals)
}

/// A hex input wired bit by bit to a hex display.
fn input_and_display() -> (TestCircuit, Entity, Entity) {
    let mut circuit = TestCircuit::new();
    let input = circuit.place("HEX IN", 0.0, 0.0);
    let display = circuit.place("HEX OUT", 200.0, 0.0);
    for label in HEX_PIN_LABELS {
        let (from, to) = (circuit.pin(input, label), circuit.pin(display, label));
        circuit.wire(from, to);
    }
    circuit.commit();
    circuit.tick(2);
    (circuit, input, display)
}

#[test]
fn a_hex_input_counts_up_and_down_and_the_display_follows() {
    let (mut circuit, input, display) = input_and_display();
    assert_eq!(value(&mut circuit, display), Some(0));

    for _ in 0..11 {
        act(&mut circuit, input, DeviceAction::Increment);
    }
    assert_eq!(value(&mut circuit, input), Some(0xB));
    assert_eq!(value(&mut circuit, display), Some(0xB));
    assert_eq!(circuit.pin_signal(display, "8"), High);
    assert_eq!(circuit.pin_signal(display, "4"), Low);

    for _ in 0..12 {
        act(&mut circuit, input, DeviceAction::Decrement);
    }
    assert_eq!(
        value(&mut circuit, display),
        Some(0xF),
        "0 - 1 wraps around to F"
    );

    act(&mut circuit, input, DeviceAction::Increment);
    assert_eq!(
        value(&mut circuit, display),
        Some(0),
        "F + 1 wraps around to 0"
    );
}

#[test]
fn stepping_a_hex_input_is_an_undoable_edit() {
    let (mut circuit, input, display) = input_and_display();
    act(&mut circuit, input, DeviceAction::Increment);
    act(&mut circuit, input, DeviceAction::Increment);

    circuit.undo();
    circuit.tick(2);

    // undo restores the circuit as new entities
    assert!(!circuit.exists(display));
    let world = circuit.app.world_mut();
    let display = world
        .query_filtered::<Entity, With<HexDisplay>>()
        .single(world)
        .unwrap();
    assert_eq!(value(&mut circuit, display), Some(1));
}

#[test]
fn actions_only_apply_to_devices_that_have_them() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let input = circuit.place("HEX IN", 200.0, 0.0);

    act(&mut circuit, switch, DeviceAction::Increment);
    assert_eq!(circuit.pin_signal(switch, "Q"), Low);
    act(&mut circuit, input, DeviceAction::Toggle);
    assert_eq!(value(&mut circuit, input), Some(0));

    act(&mut circuit, switch, DeviceAction::Toggle);
    assert_eq!(circuit.pin_signal(switch, "Q"), High);
}
