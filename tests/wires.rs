//! Drawing wires: what they connect to and how the wire graph is cleaned up.
//!
//! A switch at (0, 0) has its output at (37.5, 0),
//! a NOT at (x, y) has its input at (x - 25, y) and its output at (x + 25, y).

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::model::{
    position::Position,
    signal::Signal::*,
    wire::{WireNode, WireSegment},
};

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// The wire node at a point.
fn node_at(circuit: &mut TestCircuit, point: Vec2) -> Option<Entity> {
    let world = circuit.app.world_mut();
    world
        .query_filtered::<(Entity, &Position), With<WireNode>>()
        .iter(world)
        .find(|(_, position)| position.0 == point)
        .map(|(node, _)| node)
}

#[test]
fn a_drawn_wire_connects_the_pins_at_its_ends() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", 150.0, 0.0);
    let switch_out = circuit.pin(switch, "Q");

    circuit.draw(&[
        v(37.5, 0.0),
        v(75.0, 0.0),
        v(75.0, 50.0),
        v(125.0, 50.0),
        v(125.0, 0.0),
    ]);

    // the ends became the pins, the bends stay nodes
    assert_eq!(circuit.count::<With<WireNode>>(), 3);
    assert_eq!(circuit.count::<With<WireSegment>>(), 4);
    assert_eq!(circuit.segments_at(switch_out).len(), 1);

    circuit.tick(3);
    assert_eq!(circuit.pin_signal(not, "Q"), High);
    circuit.set_switch(switch, High);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(not, "Q"), Low);
}

#[test]
fn bends_in_a_straight_line_are_removed() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", 150.0, 0.0);

    circuit.draw(&[v(37.5, 0.0), v(75.0, 0.0), v(100.0, 0.0), v(125.0, 0.0)]);

    assert_eq!(circuit.count::<With<WireNode>>(), 0);
    assert_eq!(circuit.count::<With<WireSegment>>(), 1);
    let (switch_out, not_in) = (circuit.pin(switch, "Q"), circuit.pin(not, "A"));
    assert_eq!(circuit.segments_at(switch_out), circuit.segments_at(not_in));
}

#[test]
fn a_wire_ending_on_a_segment_makes_a_junction() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not_1 = circuit.place("NOT", 200.0, 0.0);
    let not_2 = circuit.place("NOT", 200.0, 100.0);
    circuit.draw(&[v(37.5, 0.0), v(175.0, 0.0)]);

    // from the second NOT down onto the first wire
    circuit.draw(&[v(175.0, 100.0), v(100.0, 100.0), v(100.0, 0.0)]);

    let junction = node_at(&mut circuit, v(100.0, 0.0)).expect("no junction");
    assert_eq!(circuit.segments_at(junction).len(), 3);
    assert_eq!(circuit.count::<With<WireSegment>>(), 4);

    circuit.set_switch(switch, High);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(not_1, "Q"), Low);
    assert_eq!(circuit.pin_signal(not_2, "Q"), Low);
}

#[test]
fn wire_ends_at_the_same_point_are_connected() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", 200.0, 0.0);

    // two loose wires that meet at (100, 50)
    circuit.draw(&[v(37.5, 0.0), v(100.0, 0.0), v(100.0, 50.0)]);
    circuit.draw(&[v(175.0, 0.0), v(175.0, 50.0), v(100.0, 50.0)]);

    let corner = node_at(&mut circuit, v(100.0, 50.0)).expect("no corner");
    assert_eq!(circuit.segments_at(corner).len(), 2);
    assert_eq!(circuit.count::<With<WireNode>>(), 3);

    circuit.set_switch(switch, High);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(not, "Q"), Low);
}

#[test]
fn crossing_wires_are_not_connected() {
    let mut circuit = TestCircuit::new();
    let switch_1 = circuit.place("SWITCH", 0.0, 0.0);
    let not_1 = circuit.place("NOT", 200.0, 0.0);
    circuit.place("SWITCH", 100.0, -100.0);
    let not_2 = circuit.place("NOT", 200.0, 100.0);

    circuit.draw(&[v(37.5, 0.0), v(175.0, 0.0)]);
    // crosses the first wire at (137.5, 0)
    circuit.draw(&[v(137.5, -100.0), v(137.5, 100.0), v(175.0, 100.0)]);

    assert_eq!(circuit.count::<With<WireSegment>>(), 3);
    circuit.set_switch(switch_1, High);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(not_1, "Q"), Low);
    assert_eq!(
        circuit.pin_signal(not_2, "Q"),
        High,
        "the crossing connected"
    );
}

#[test]
fn moving_a_pin_onto_a_loose_end_connects_it() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", 300.0, 0.0);
    circuit.draw(&[v(37.5, 0.0), v(100.0, 0.0), v(150.0, 0.0)]);
    assert_eq!(circuit.count::<With<WireNode>>(), 1, "only the loose end");

    // the input of the NOT is now at the loose end
    circuit.app.world_mut().get_mut::<Position>(not).unwrap().0 = v(175.0, 0.0);
    circuit.commit();

    assert_eq!(circuit.count::<With<WireNode>>(), 0);
    circuit.set_switch(switch, High);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(not, "Q"), Low);
}

#[test]
fn drawing_over_an_existing_wire_does_not_duplicate_it() {
    let mut circuit = TestCircuit::new();
    circuit.place("SWITCH", 0.0, 0.0);
    circuit.place("NOT", 150.0, 0.0);
    circuit.draw(&[v(37.5, 0.0), v(125.0, 0.0)]);

    circuit.draw(&[v(37.5, 0.0), v(100.0, 0.0)]);

    assert_eq!(circuit.count::<With<WireSegment>>(), 1);
    assert_eq!(circuit.count::<With<WireNode>>(), 0);
}

#[test]
fn rotated_devices_connect_at_their_rotated_pins() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", 100.0, 100.0);
    // a quarter turn counterclockwise: the input of the NOT points down
    circuit
        .app
        .world_mut()
        .get_mut::<logics::model::rotation::Rotation>(not)
        .unwrap()
        .0 = std::f32::consts::FRAC_PI_2;

    circuit.draw(&[v(37.5, 0.0), v(100.0, 0.0), v(100.0, 75.0)]);

    assert_eq!(circuit.count::<With<WireNode>>(), 1);
    circuit.set_switch(switch, High);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(not, "Q"), Low);
}
