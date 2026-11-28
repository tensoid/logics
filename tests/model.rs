//! Consistency rules of the model: what is despawned together.

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::model::{
    pin::PinModel,
    position::Position,
    wire::{JointOf, StartOfWires, WireJointModel, WireModel},
};

/// switch ── (joint) ── AND.A
struct Circuit {
    circuit: TestCircuit,
    switch: Entity,
    and: Entity,
    wire: Entity,
    joint: Entity,
}

impl Circuit {
    fn new() -> Self {
        let mut circuit = TestCircuit::new();
        let switch = circuit.place("SWITCH", -100.0, 0.0);
        let and = circuit.place("AND-2", 100.0, 0.0);
        let (switch_out, and_a) = (circuit.pin(switch, "Q"), circuit.pin(and, "A"));
        let wire = circuit.wire(switch_out, and_a);
        let joint = circuit
            .app
            .world_mut()
            .spawn((
                WireJointModel,
                Position(Vec2::new(0.0, 50.0)),
                JointOf(wire),
            ))
            .id();

        Self {
            circuit,
            switch,
            and,
            wire,
            joint,
        }
    }
}

#[test]
fn deleting_a_device_deletes_its_pins_wires_and_joints() {
    let Circuit {
        mut circuit,
        switch,
        and,
        wire,
        joint,
    } = Circuit::new();
    let and_pins: Vec<Entity> = ["A", "B", "Q"]
        .iter()
        .map(|label| circuit.pin(and, label))
        .collect();
    let switch_out = circuit.pin(switch, "Q");

    circuit.app.world_mut().despawn(and);

    for pin in and_pins {
        assert!(
            !circuit.exists(pin),
            "pin of the deleted device still exists"
        );
    }
    assert!(
        !circuit.exists(wire),
        "wire to the deleted device still exists"
    );
    assert!(
        !circuit.exists(joint),
        "joint of the deleted wire still exists"
    );

    // the other end of the wire is untouched, and no longer lists the wire
    assert!(circuit.exists(switch_out));
    assert!(circuit
        .app
        .world()
        .get::<StartOfWires>(switch_out)
        .is_none());
    assert_eq!(circuit.count::<With<PinModel>>(), 1);
}

#[test]
fn deleting_a_wire_deletes_its_joints_but_not_its_pins() {
    let Circuit {
        mut circuit,
        switch,
        and,
        wire,
        joint,
    } = Circuit::new();

    circuit.app.world_mut().despawn(wire);

    assert!(!circuit.exists(joint));
    assert!(circuit.exists(switch) && circuit.exists(and));
    assert_eq!(circuit.count::<With<PinModel>>(), 4);
    assert_eq!(circuit.count::<With<WireModel>>(), 0);
}
