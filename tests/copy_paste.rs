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
        signal::Signal::*,
        wire::{SegmentEnd, SegmentStart, StartOfSegments, WireNode, WireSegment},
    },
};

fn copy_and_paste(circuit: &mut TestCircuit) {
    let world = circuit.app.world_mut();
    world.init_resource::<Clipboard>();
    world.run_system_once(copy_selection).unwrap();
    world.run_system_once(paste_clipboard).unwrap();
    // pasting is an edit, the wire cleanup runs after it
    circuit.app.update();
}

fn select_all(circuit: &mut TestCircuit) {
    let world = circuit.app.world_mut();
    let models: Vec<Entity> = world
        .query_filtered::<Entity, Or<(With<DeviceModel>, With<WireSegment>)>>()
        .iter(world)
        .collect();
    for model in models {
        world.entity_mut(model).insert(Selected);
    }
}

#[test]
fn pasted_models_are_connected_to_each_other() {
    // switch ── (3 bends) ── NOT, everything selected.
    // The pasted copy does not touch the original, otherwise they would be connected.
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", 300.0, 0.0);
    let (switch_out, not_in) = (circuit.pin(switch, "Q"), circuit.pin(not, "A"));
    let (from, to) = (circuit.position(switch_out), circuit.position(not_in));
    circuit.draw(&[
        from,
        Vec2::new(75.0, 0.0),
        Vec2::new(75.0, 100.0),
        Vec2::new(to.x, 100.0),
        to,
    ]);
    let original_segments = circuit.segments_at(switch_out);
    select_all(&mut circuit);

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
        assert!(position == Vec2::new(50.0, -50.0) || position == Vec2::new(350.0, -50.0));
        for pin in world.get::<DevicePins>(device).unwrap().iter() {
            assert_eq!(world.get::<PinOf>(pin).unwrap().0, device);
            pasted_pins.push(pin);
        }
    }

    // the wire is copied with its bends, moved like the devices
    assert_eq!(world.query::<&WireSegment>().iter(world).count(), 8);
    let node_positions: Vec<Vec2> = world
        .query_filtered::<&Position, With<WireNode>>()
        .iter(world)
        .map(|position| position.0)
        .collect();
    assert_eq!(node_positions.len(), 6);
    for pasted in [(125.0, -50.0), (125.0, 50.0), (325.0, 50.0)] {
        assert!(node_positions.contains(&Vec2::from(pasted)));
    }

    // every segment end is listed by its endpoint, the original pin only lists its own segment
    for (segment, start, end) in world
        .query::<(Entity, &SegmentStart, &SegmentEnd)>()
        .iter(world)
    {
        for endpoint in [start.0, end.0] {
            assert!(world.get_entity(endpoint).is_ok());
            assert!(logics_segments_at(world, endpoint).contains(&segment));
        }
    }
    let segments_at_original: Vec<Entity> = world
        .get::<StartOfSegments>(switch_out)
        .unwrap()
        .iter()
        .collect();
    assert_eq!(segments_at_original, original_segments);

    // the pasted circuit works on its own
    let pasted_switch = pasted_devices
        .iter()
        .copied()
        .find(|&device| {
            world
                .get::<logics::model::devices::binary_io::BinarySwitch>(device)
                .is_some()
        })
        .unwrap();
    let pasted_not = pasted_devices
        .iter()
        .copied()
        .find(|&device| device != pasted_switch)
        .unwrap();
    circuit.set_switch(pasted_switch, High);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(pasted_not, "Q"), Low);
    assert_eq!(circuit.pin_signal(not, "Q"), High);
}

fn logics_segments_at(world: &World, endpoint: Entity) -> Vec<Entity> {
    let starts = world.get::<StartOfSegments>(endpoint);
    let ends = world.get::<logics::model::wire::EndOfSegments>(endpoint);
    starts
        .into_iter()
        .flat_map(|s| s.iter())
        .chain(ends.into_iter().flat_map(|e| e.iter()))
        .collect()
}

#[test]
fn segments_to_devices_that_are_not_copied_are_left_out() {
    // switch ── NOT, only the NOT and the wire are selected
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let not = circuit.place("NOT", 150.0, 0.0);
    let (switch_out, not_in) = (circuit.pin(switch, "Q"), circuit.pin(not, "A"));
    let wire = circuit.wire(switch_out, not_in);
    for entity in [not, wire] {
        circuit.app.world_mut().entity_mut(entity).insert(Selected);
    }

    copy_and_paste(&mut circuit);

    assert_eq!(circuit.count::<With<DeviceModel>>(), 3);
    assert_eq!(
        circuit.count::<With<WireSegment>>(),
        1,
        "the segment must not be pasted"
    );
}
