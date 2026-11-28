//! Copying and pasting models.

mod common;

use bevy::{ecs::system::RunSystemOnce, prelude::*};
use bevy::{picking::hover::HoverMap, state::app::StatesPlugin};
use common::TestCircuit;
use logics::{
    interaction::{
        copy_paste::{
            copy_selection, paste_at, Clipboard, CopyPastePlugin, Floating, PasteClipboard,
        },
        pointer::CursorWorldPosition,
        tool::ToolState,
    },
    model::{
        devices::device::DeviceModel,
        editor::Selected,
        pin::{DevicePins, PinOf},
        position::Position,
        signal::Signal::*,
        wire::{SegmentEnd, SegmentStart, StartOfSegments, WireNode, WireSegment},
    },
};

/// Copies the selection and pastes it right away with its middle at `position`.
fn copy_and_paste_at(circuit: &mut TestCircuit, position: Vec2) {
    let world = circuit.app.world_mut();
    world.init_resource::<Clipboard>();
    world.run_system_once(copy_selection).unwrap();
    paste_at(world, position);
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

    // the middle of the copied models is (150, 50), the copy is moved by (50, -50)
    copy_and_paste_at(&mut circuit, Vec2::new(200.0, 0.0));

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

    copy_and_paste_at(&mut circuit, Vec2::new(150.0, -100.0));

    assert_eq!(circuit.count::<With<DeviceModel>>(), 3);
    assert_eq!(
        circuit.count::<With<WireSegment>>(),
        1,
        "the segment must not be pasted"
    );
}

/// A circuit with the paste tool, driven by setting the cursor and pressing keys and buttons.
fn with_paste_tool() -> TestCircuit {
    TestCircuit::with(|app| {
        if !app.is_plugin_added::<StatesPlugin>() {
            app.add_plugins(StatesPlugin);
        }
        app.init_state::<ToolState>()
            .init_resource::<CursorWorldPosition>()
            .init_resource::<HoverMap>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins(CopyPastePlugin);
    })
}

fn move_cursor(circuit: &mut TestCircuit, x: f32, y: f32) {
    circuit
        .app
        .world_mut()
        .resource_mut::<CursorWorldPosition>()
        .0 = Vec2::new(x, y);
    circuit.app.update();
}

fn click(circuit: &mut TestCircuit, button: MouseButton) {
    circuit
        .app
        .world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(button);
    circuit.app.update();
    let mut buttons = circuit
        .app
        .world_mut()
        .resource_mut::<ButtonInput<MouseButton>>();
    buttons.release(button);
    buttons.clear();
    circuit.app.update();
}

fn tool(circuit: &TestCircuit) -> ToolState {
    *circuit.app.world().resource::<State<ToolState>>().get()
}

fn positions<F: bevy::ecs::query::QueryFilter>(circuit: &mut TestCircuit) -> Vec<Vec2> {
    let world = circuit.app.world_mut();
    let mut positions: Vec<Vec2> = world
        .query_filtered::<&Position, (With<DeviceModel>, F)>()
        .iter(world)
        .map(|position| position.0)
        .collect();
    positions.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    positions
}

/// Copies a NOT at (0, 0) and starts pasting it.
fn start_pasting_a_not() -> TestCircuit {
    let mut circuit = with_paste_tool();
    let not = circuit.place("NOT", 0.0, 0.0);
    circuit.app.world_mut().entity_mut(not).insert(Selected);
    circuit
        .app
        .world_mut()
        .run_system_once(copy_selection)
        .unwrap();
    circuit.send(PasteClipboard);
    circuit.app.update();
    assert_eq!(tool(&circuit), ToolState::Pasting);
    circuit
}

#[test]
fn a_pasted_copy_follows_the_cursor_until_a_click_places_it() {
    let mut circuit = start_pasting_a_not();

    move_cursor(&mut circuit, 103.0, -48.0);
    assert_eq!(
        positions::<With<Floating>>(&mut circuit),
        vec![Vec2::new(100.0, -50.0)],
        "the copy is at the grid point at the cursor"
    );
    move_cursor(&mut circuit, 200.0, 0.0);
    assert_eq!(
        positions::<With<Floating>>(&mut circuit),
        vec![Vec2::new(200.0, 0.0)]
    );

    click(&mut circuit, MouseButton::Left);

    assert_eq!(tool(&circuit), ToolState::Idle);
    assert_eq!(circuit.count::<With<Floating>>(), 0);
    assert_eq!(
        positions::<()>(&mut circuit),
        vec![Vec2::new(0.0, 0.0), Vec2::new(200.0, 0.0)]
    );
}

#[test]
fn shift_click_keeps_stamping_and_escape_cancels() {
    let mut circuit = start_pasting_a_not();
    circuit
        .app
        .world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ShiftLeft);

    move_cursor(&mut circuit, 100.0, 0.0);
    click(&mut circuit, MouseButton::Left);
    move_cursor(&mut circuit, 200.0, 0.0);
    click(&mut circuit, MouseButton::Left);

    assert_eq!(tool(&circuit), ToolState::Pasting);
    assert_eq!(
        positions::<Without<Floating>>(&mut circuit),
        vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 0.0),
            Vec2::new(200.0, 0.0)
        ]
    );
    assert_eq!(circuit.count::<With<Floating>>(), 1, "the next copy");

    let mut keys = circuit
        .app
        .world_mut()
        .resource_mut::<ButtonInput<KeyCode>>();
    keys.release(KeyCode::ShiftLeft);
    keys.press(KeyCode::Escape);
    circuit.app.update();
    circuit.app.update();

    assert_eq!(tool(&circuit), ToolState::Idle);
    assert_eq!(circuit.count::<With<Floating>>(), 0);
    assert_eq!(circuit.count::<With<DeviceModel>>(), 3);
}

#[test]
fn a_floating_copy_is_not_connected_and_cancelling_leaves_nothing_behind() {
    // a NOT at (0, 0) with a wire from its output to a loose end at (100, 0)
    let mut circuit = with_paste_tool();
    let not = circuit.place("NOT", 0.0, 0.0);
    circuit.draw(&[Vec2::new(25.0, 0.0), Vec2::new(100.0, 0.0)]);
    assert_eq!(circuit.count::<With<WireNode>>(), 1);
    circuit.app.world_mut().entity_mut(not).insert(Selected);
    circuit
        .app
        .world_mut()
        .run_system_once(copy_selection)
        .unwrap();
    circuit.send(PasteClipboard);

    // the input of the floating copy is on the loose end
    move_cursor(&mut circuit, 125.0, 0.0);
    circuit.tick(3);
    assert_eq!(
        positions::<With<Floating>>(&mut circuit),
        vec![Vec2::new(125.0, 0.0)]
    );
    assert_eq!(
        circuit.count::<With<WireNode>>(),
        1,
        "the loose end is still loose"
    );

    click(&mut circuit, MouseButton::Right);
    assert_eq!(tool(&circuit), ToolState::Idle);
    assert_eq!(circuit.count::<With<DeviceModel>>(), 1);
    assert_eq!(circuit.count::<With<WireSegment>>(), 1);
    assert_eq!(circuit.count::<With<WireNode>>(), 1);
}

#[test]
fn a_placed_copy_connects_to_what_it_touches() {
    let mut circuit = with_paste_tool();
    let not = circuit.place("NOT", 0.0, 0.0);
    circuit.draw(&[Vec2::new(25.0, 0.0), Vec2::new(100.0, 0.0)]);
    circuit.app.world_mut().entity_mut(not).insert(Selected);
    circuit
        .app
        .world_mut()
        .run_system_once(copy_selection)
        .unwrap();
    circuit.send(PasteClipboard);

    move_cursor(&mut circuit, 125.0, 0.0);
    click(&mut circuit, MouseButton::Left);

    // the loose end became the input of the copy: NOT of NOT of low
    assert_eq!(circuit.count::<With<WireNode>>(), 0);
    circuit.tick(3);
    let world = circuit.app.world_mut();
    let copy = world
        .query_filtered::<(Entity, &Position), With<DeviceModel>>()
        .iter(world)
        .find(|(_, position)| position.0 == Vec2::new(125.0, 0.0))
        .map(|(copy, _)| copy)
        .unwrap();
    assert_eq!(circuit.pin_signal(copy, "Q"), Low);
}
