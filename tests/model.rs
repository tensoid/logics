//! Consistency rules of the model: what is despawned together.

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::model::{
    pin::PinModel,
    wire::{StartOfSegments, WireNode, WireSegment},
};

/// switch ── (bend) ── AND.A
struct Circuit {
    circuit: TestCircuit,
    switch: Entity,
    and: Entity,
}

impl Circuit {
    fn new() -> Self {
        let mut circuit = TestCircuit::new();
        let switch = circuit.place("SWITCH", -100.0, 0.0);
        let and = circuit.place("AND-2", 100.0, 0.0);
        let (switch_out, and_a) = (circuit.pin(switch, "Q"), circuit.pin(and, "A"));
        let (from, to) = (circuit.position(switch_out), circuit.position(and_a));
        circuit.draw(&[from, Vec2::new(from.x, 50.0), Vec2::new(to.x, 50.0), to]);
        assert_eq!(circuit.count::<With<WireSegment>>(), 3);
        assert_eq!(circuit.count::<With<WireNode>>(), 2);

        Self {
            circuit,
            switch,
            and,
        }
    }
}

#[test]
fn deleting_a_device_deletes_its_pins_and_segments() {
    let Circuit {
        mut circuit,
        switch,
        and,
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
    assert_eq!(
        circuit.count::<With<WireSegment>>(),
        2,
        "the segment at the deleted pin still exists"
    );

    // the rest of the wire stays as a loose end
    circuit.commit();
    assert_eq!(circuit.count::<With<WireSegment>>(), 2);
    assert_eq!(circuit.count::<With<WireNode>>(), 2);
    assert!(circuit.exists(switch_out));
    assert_eq!(circuit.count::<With<PinModel>>(), 1);
}

#[test]
fn deleting_a_segment_keeps_pins_and_removes_unused_nodes() {
    let Circuit {
        mut circuit,
        switch,
        and,
    } = Circuit::new();
    let switch_out = circuit.pin(switch, "Q");
    let first = circuit.segments_at(switch_out)[0];

    circuit.app.world_mut().despawn(first);
    assert!(circuit
        .app
        .world()
        .get::<StartOfSegments>(switch_out)
        .is_none());

    // the bend at the deleted segment is now a loose end, nothing is unused yet
    circuit.commit();
    assert!(circuit.exists(switch) && circuit.exists(and));
    assert_eq!(circuit.count::<With<PinModel>>(), 4);
    assert_eq!(circuit.count::<With<WireSegment>>(), 2);
    assert_eq!(circuit.count::<With<WireNode>>(), 2);

    // deleting the rest of the wire removes its nodes
    let segments: Vec<Entity> = circuit
        .app
        .world_mut()
        .query_filtered::<Entity, With<WireSegment>>()
        .iter(circuit.app.world())
        .collect();
    for segment in segments {
        circuit.app.world_mut().despawn(segment);
    }
    circuit.commit();
    assert_eq!(circuit.count::<With<WireNode>>(), 0);
    assert_eq!(circuit.count::<With<PinModel>>(), 4);
}
