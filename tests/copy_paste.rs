//! Copying and pasting models.

mod common;

use bevy::{ecs::system::RunSystemOnce, prelude::*};
use common::TestCircuit;
use logics::{
    interaction::copy_paste::{copy_selection, paste_clipboard, Clipboard},
    model::{
        devices::device::DeviceModel,
        editor::Selected,
        pin::{DevicePins, PinOf},
        position::Position,
        wire::{EndOfWires, JointOf, StartOfWires, WireEnd, WireJointModel, WireJoints, WireStart},
    },
};

fn copy_and_paste(circuit: &mut TestCircuit) {
    let world = circuit.app.world_mut();
    world.init_resource::<Clipboard>();
    world.run_system_once(copy_selection).unwrap();
    world.run_system_once(paste_clipboard).unwrap();
}

#[test]
fn pasted_models_are_connected_to_each_other() {
    // switch ── (joint) ── NOT, both selected with the wire
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", 100.0, 0.0);
    let (switch_out, not_in) = (circuit.pin(switch, "Q"), circuit.pin(not, "A"));
    let wire = circuit.wire(switch_out, not_in);
    let joint = circuit
        .app
        .world_mut()
        .spawn((
            WireJointModel,
            Position(Vec2::new(50.0, 50.0)),
            JointOf(wire),
        ))
        .id();
    for entity in [switch, not, wire, joint] {
        circuit.app.world_mut().entity_mut(entity).insert(Selected);
    }

    copy_and_paste(&mut circuit);

    let world = circuit.app.world_mut();
    let devices: Vec<Entity> = world
        .query_filtered::<Entity, With<DeviceModel>>()
        .iter(world)
        .collect();
    assert_eq!(devices.len(), 4);
    let pasted_devices: Vec<Entity> = devices
        .into_iter()
        .filter(|&device| device != switch && device != not)
        .collect();

    // only the pasted models are selected
    for device in &pasted_devices {
        assert!(world.get::<Selected>(*device).is_some());
    }
    assert!(world.get::<Selected>(switch).is_none() && world.get::<Selected>(not).is_none());

    // pasted devices are moved, their pins belong to them
    let mut pasted_pins = Vec::new();
    for &device in &pasted_devices {
        let position = world.get::<Position>(device).unwrap().0;
        assert!(position == Vec2::new(50.0, -50.0) || position == Vec2::new(150.0, -50.0));
        for pin in world.get::<DevicePins>(device).unwrap().iter() {
            assert_eq!(world.get::<PinOf>(pin).unwrap().0, device);
            pasted_pins.push(pin);
        }
    }

    // the pasted wire connects the pasted pins, and the pins list it
    let pasted_wires: Vec<(Entity, Entity, Entity)> = world
        .query::<(Entity, &WireStart, &WireEnd)>()
        .iter(world)
        .filter(|(pasted, ..)| *pasted != wire)
        .map(|(wire, start, end)| (wire, start.0, end.0))
        .collect();
    assert_eq!(pasted_wires.len(), 1);
    let (pasted_wire, start, end) = pasted_wires[0];
    assert!(pasted_pins.contains(&start) && pasted_pins.contains(&end));
    assert!(world
        .get::<StartOfWires>(start)
        .unwrap()
        .iter()
        .any(|w| w == pasted_wire));
    assert!(world
        .get::<EndOfWires>(end)
        .unwrap()
        .iter()
        .any(|w| w == pasted_wire));

    // the original pins only list the original wire
    let original_wires: Vec<Entity> = world
        .get::<StartOfWires>(switch_out)
        .unwrap()
        .iter()
        .collect();
    assert_eq!(original_wires, vec![wire]);

    // the joint is copied with the wire
    let pasted_joints = world.get::<WireJoints>(pasted_wire).unwrap().to_vec();
    assert_eq!(pasted_joints.len(), 1);
    assert_ne!(pasted_joints[0], joint);
    assert_eq!(
        world.get::<JointOf>(pasted_joints[0]).unwrap().0,
        pasted_wire
    );
    assert_eq!(
        world.get::<Position>(pasted_joints[0]).unwrap().0,
        Vec2::new(100.0, 0.0)
    );
}

#[test]
fn wires_to_devices_that_are_not_copied_are_left_out() {
    // switch ── NOT, only the NOT and the wire are selected
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", 100.0, 0.0);
    let (switch_out, not_in) = (circuit.pin(switch, "Q"), circuit.pin(not, "A"));
    let wire = circuit.wire(switch_out, not_in);
    for entity in [not, wire] {
        circuit.app.world_mut().entity_mut(entity).insert(Selected);
    }

    copy_and_paste(&mut circuit);

    assert_eq!(circuit.count::<With<DeviceModel>>(), 3);
    assert_eq!(
        circuit.count::<With<WireStart>>(),
        1,
        "the wire must not be pasted"
    );
}
