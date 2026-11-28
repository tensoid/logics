//! Dragging keeps wires at right angles.

mod common;

use bevy::{ecs::system::RunSystemOnce, prelude::*};
use common::TestCircuit;
use logics::{
    interaction::drag::begin_drag,
    model::{
        editor::Dragged,
        position::Position,
        signal::Signal::*,
        wire::{cleanup::cleanup_wires, WireGraph, WireNode, WireSegment},
    },
};

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Drags `models` (pressed on `segment`, if any) from `from` to `to` and lets go.
fn drag(
    circuit: &mut TestCircuit,
    models: Vec<Entity>,
    segment: Option<Entity>,
    from: Vec2,
    to: Vec2,
) {
    let world = circuit.app.world_mut();
    begin_drag(world, models, segment, from);
    let dragged: Vec<Entity> = world
        .query_filtered::<Entity, With<Dragged>>()
        .iter(world)
        .collect();
    for entity in dragged {
        let target = world.get::<Dragged>(entity).unwrap().position(to);
        world.get_mut::<Position>(entity).unwrap().0 = target;
        world.entity_mut(entity).remove::<Dragged>();
    }
    cleanup_wires(world);
    circuit.commit();
}

/// The points of every segment on the board.
fn segments(circuit: &mut TestCircuit) -> Vec<[Vec2; 2]> {
    let world = circuit.app.world_mut();
    let segments: Vec<Entity> = world
        .query_filtered::<Entity, With<WireSegment>>()
        .iter(world)
        .collect();
    world
        .run_system_once(move |graph: WireGraph| -> Vec<[Vec2; 2]> {
            segments.iter().filter_map(|&s| graph.points(s)).collect()
        })
        .unwrap()
}

fn assert_right_angles(circuit: &mut TestCircuit) {
    for [a, b] in segments(circuit) {
        assert!(a.x == b.x || a.y == b.y, "diagonal segment from {a} to {b}");
    }
}

fn segment_between(circuit: &mut TestCircuit, a: Vec2, b: Vec2) -> Entity {
    let world = circuit.app.world_mut();
    let segments: Vec<Entity> = world
        .query_filtered::<Entity, With<WireSegment>>()
        .iter(world)
        .collect();
    world
        .run_system_once(move |graph: WireGraph| -> Option<Entity> {
            segments.iter().copied().find(|&s| {
                graph
                    .points(s)
                    .is_some_and(|points| points == [a, b] || points == [b, a])
            })
        })
        .unwrap()
        .expect("no such segment")
}

fn node_positions(circuit: &mut TestCircuit) -> Vec<Vec2> {
    let world = circuit.app.world_mut();
    let mut positions: Vec<Vec2> = world
        .query_filtered::<&Position, With<WireNode>>()
        .iter(world)
        .map(|position| position.0)
        .collect();
    positions.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    positions
}

/// A switch at (0, 0) with its output at (37.5, 0) and a NOT at `not`.
fn switch_and_not(not: Vec2) -> (TestCircuit, Entity, Entity) {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", not.x, not.y);
    (circuit, switch, not)
}

fn assert_connected(circuit: &mut TestCircuit, switch: Entity, not: Entity) {
    circuit.set_switch(switch, High);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(not, "Q"), Low, "the wire is cut");
    circuit.set_switch(switch, Low);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(not, "Q"), High);
}

#[test]
fn a_segment_between_bends_moves_sideways() {
    let (mut circuit, switch, not) = switch_and_not(v(300.0, 100.0));
    circuit.draw(&[
        v(37.5, 0.0),
        v(150.0, 0.0),
        v(150.0, 100.0),
        v(275.0, 100.0),
    ]);
    let vertical = segment_between(&mut circuit, v(150.0, 0.0), v(150.0, 100.0));

    // dragged right and a bit up, it only moves right
    drag(
        &mut circuit,
        vec![vertical],
        Some(vertical),
        v(150.0, 50.0),
        v(201.0, 70.0),
    );

    assert_eq!(
        node_positions(&mut circuit),
        [v(200.0, 0.0), v(200.0, 100.0)]
    );
    assert_eq!(segments(&mut circuit).len(), 3);
    assert_right_angles(&mut circuit);
    assert_connected(&mut circuit, switch, not);
}

#[test]
fn a_segment_between_pins_gets_connected_when_moved() {
    let (mut circuit, switch, not) = switch_and_not(v(300.0, 0.0));
    circuit.draw(&[v(37.5, 0.0), v(275.0, 0.0)]);
    let wire = segment_between(&mut circuit, v(37.5, 0.0), v(275.0, 0.0));

    drag(
        &mut circuit,
        vec![wire],
        Some(wire),
        v(150.0, 0.0),
        v(150.0, -50.0),
    );

    assert_eq!(
        node_positions(&mut circuit),
        [v(37.5, -50.0), v(275.0, -50.0)]
    );
    assert_eq!(segments(&mut circuit).len(), 3);
    assert_right_angles(&mut circuit);
    assert_connected(&mut circuit, switch, not);
}

#[test]
fn wires_bend_when_a_device_is_moved() {
    let (mut circuit, switch, not) = switch_and_not(v(300.0, 0.0));
    circuit.draw(&[v(37.5, 0.0), v(275.0, 0.0)]);

    // the NOT moves up and right, its wire gets a bend
    drag(
        &mut circuit,
        vec![not],
        None,
        v(300.0, 0.0),
        v(350.0, 100.0),
    );

    assert_eq!(
        circuit.app.world().get::<Position>(not).unwrap().0,
        v(350.0, 100.0)
    );
    assert_eq!(node_positions(&mut circuit), [v(325.0, 0.0)]);
    assert_eq!(segments(&mut circuit).len(), 2);
    assert_right_angles(&mut circuit);
    assert_connected(&mut circuit, switch, not);
}

#[test]
fn moving_a_device_along_its_wire_needs_no_bend() {
    let (mut circuit, switch, not) = switch_and_not(v(300.0, 0.0));
    circuit.draw(&[v(37.5, 0.0), v(275.0, 0.0)]);

    drag(&mut circuit, vec![not], None, v(300.0, 0.0), v(400.0, 0.0));

    assert!(node_positions(&mut circuit).is_empty());
    assert_eq!(segments(&mut circuit).len(), 1);
    assert_connected(&mut circuit, switch, not);
}

#[test]
fn a_drag_without_moving_leaves_the_wires_as_they_were() {
    let (mut circuit, _, not) = switch_and_not(v(300.0, 0.0));
    circuit.draw(&[v(37.5, 0.0), v(275.0, 0.0)]);
    let wire = segment_between(&mut circuit, v(37.5, 0.0), v(275.0, 0.0));

    drag(
        &mut circuit,
        vec![wire],
        Some(wire),
        v(150.0, 0.0),
        v(150.0, 0.0),
    );
    drag(&mut circuit, vec![not], None, v(300.0, 0.0), v(300.0, 0.0));

    assert!(node_positions(&mut circuit).is_empty());
    assert_eq!(segments(&mut circuit).len(), 1);
}
