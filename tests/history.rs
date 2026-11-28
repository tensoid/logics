//! Undo and redo.

mod common;

use bevy::prelude::*;
use common::{temp_save_path, TestCircuit};
use logics::{
    history::{UndoHistory, MAX_UNDO_STEPS},
    model::{
        devices::device::DeviceModel,
        position::Position,
        signal::Signal::*,
        wire::{SegmentEnd, SegmentStart, WireSegment},
    },
};

fn devices(circuit: &mut TestCircuit) -> usize {
    circuit.count::<With<DeviceModel>>()
}

fn wires(circuit: &mut TestCircuit) -> usize {
    circuit.count::<With<WireSegment>>()
}

#[test]
fn undo_and_redo_step_through_the_edits() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    circuit.commit();
    let not = circuit.place("NOT", 100.0, 0.0);
    circuit.commit();
    let (switch_out, not_in) = (circuit.pin(switch, "Q"), circuit.pin(not, "A"));
    circuit.wire(switch_out, not_in);
    circuit.commit();

    circuit.undo();
    assert_eq!((devices(&mut circuit), wires(&mut circuit)), (2, 0));
    circuit.undo();
    assert_eq!((devices(&mut circuit), wires(&mut circuit)), (1, 0));
    circuit.undo();
    assert_eq!((devices(&mut circuit), wires(&mut circuit)), (0, 0));
    // nothing left to undo
    circuit.undo();
    assert_eq!(devices(&mut circuit), 0);

    circuit.redo();
    circuit.redo();
    circuit.redo();
    assert_eq!((devices(&mut circuit), wires(&mut circuit)), (2, 1));
    // nothing left to redo
    circuit.redo();
    assert_eq!((devices(&mut circuit), wires(&mut circuit)), (2, 1));
}

#[test]
fn undoing_a_delete_restores_the_connected_circuit() {
    // switch ── NOT ── display
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", -100.0, 0.0);
    let not = circuit.place("NOT", 0.0, 0.0);
    let display = circuit.place("DISPLAY", 100.0, 0.0);
    let pins = [
        circuit.pin(switch, "Q"),
        circuit.pin(not, "A"),
        circuit.pin(not, "Q"),
        circuit.pin(display, "Q"),
    ];
    circuit.wire(pins[0], pins[1]);
    circuit.wire(pins[2], pins[3]);
    circuit.commit();

    circuit.app.world_mut().despawn(not);
    circuit.commit();
    assert_eq!((devices(&mut circuit), wires(&mut circuit)), (2, 0));

    circuit.undo();
    assert_eq!((devices(&mut circuit), wires(&mut circuit)), (3, 2));

    // the restored wires connect the restored pins, and the circuit simulates again
    let world = circuit.app.world_mut();
    for (start, end) in world.query::<(&SegmentStart, &SegmentEnd)>().iter(world) {
        assert!(world.get_entity(start.0).is_ok() && world.get_entity(end.0).is_ok());
    }
    let display = world
        .query_filtered::<Entity, With<logics::model::devices::binary_io::BinaryDisplay>>()
        .single(world)
        .unwrap();
    circuit.tick(5);
    assert_eq!(circuit.pin_signal(display, "Q"), High, "NOT of low");
}

#[test]
fn a_new_edit_discards_the_undone_edits() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    circuit.commit();
    circuit
        .app
        .world_mut()
        .get_mut::<Position>(switch)
        .unwrap()
        .0 = Vec2::new(50.0, 0.0);
    circuit.commit();

    circuit.undo();
    circuit.place("NOT", 0.0, 0.0);
    circuit.commit();

    circuit.redo();
    // the move can not be redone anymore
    let world = circuit.app.world_mut();
    let positions: Vec<Vec2> = world
        .query_filtered::<&Position, With<DeviceModel>>()
        .iter(world)
        .map(|position| position.0)
        .collect();
    assert_eq!(positions.len(), 2);
    assert!(!positions.contains(&Vec2::new(50.0, 0.0)));
    assert!(!world.resource::<UndoHistory>().can_redo());
}

#[test]
fn the_history_is_limited() {
    let mut circuit = TestCircuit::new();
    for i in 0..MAX_UNDO_STEPS + 10 {
        circuit.place("NOT", i as f32, 0.0);
        circuit.commit();
    }

    for _ in 0..MAX_UNDO_STEPS + 10 {
        circuit.undo();
    }
    // the oldest edits are forgotten
    assert_eq!(devices(&mut circuit), 10);
}

#[test]
fn loading_a_file_starts_a_new_history() {
    let mut circuit = TestCircuit::new();
    circuit.place("NOT", 0.0, 0.0);
    circuit.commit();
    let path = temp_save_path("history");
    circuit.save(&path);

    circuit.place("NOT", 50.0, 0.0);
    circuit.commit();
    assert!(circuit.load(&path));
    let _ = std::fs::remove_file(&path);

    assert!(!circuit.app.world().resource::<UndoHistory>().can_undo());
    circuit.undo();
    assert_eq!(devices(&mut circuit), 1);
}

fn unsaved(circuit: &TestCircuit) -> bool {
    circuit
        .app
        .world()
        .resource::<logics::io::unsaved::UnsavedChanges>()
        .0
}

/// Saves into the active save file, as Ctrl+S does once a file is open.
fn save_active_file(circuit: &mut TestCircuit, path: &std::path::Path) {
    circuit
        .app
        .world_mut()
        .resource_mut::<logics::io::ActiveSaveFile>()
        .path = Some(path.to_path_buf());
    circuit.send(logics::io::SaveRequest);
    circuit.app.update();
}

#[test]
fn unsaved_changes_follow_the_saved_state_through_undo_and_redo() {
    let mut circuit = TestCircuit::new();
    assert!(!unsaved(&circuit), "a new circuit has nothing to save");

    circuit.place("SWITCH", 0.0, 0.0);
    circuit.commit();
    assert!(unsaved(&circuit));

    let path = temp_save_path("unsaved");
    save_active_file(&mut circuit, &path);
    let _ = std::fs::remove_file(&path);
    assert!(!unsaved(&circuit), "saved");

    circuit.place("NOT", 100.0, 0.0);
    circuit.commit();
    assert!(unsaved(&circuit));

    circuit.undo();
    assert!(!unsaved(&circuit), "back at the saved state");
    circuit.undo();
    assert!(unsaved(&circuit), "before the saved state");
    circuit.redo();
    assert!(!unsaved(&circuit));

    // a new edit after undoing replaces the saved state in the history
    circuit.undo();
    circuit.place("NOT", 100.0, 0.0);
    circuit.commit();
    circuit.undo();
    assert!(
        unsaved(&circuit),
        "the saved state is gone from the history"
    );
}

#[test]
fn a_loaded_circuit_has_no_unsaved_changes() {
    let mut circuit = TestCircuit::new();
    circuit.place("SWITCH", 0.0, 0.0);
    circuit.commit();
    let path = temp_save_path("loaded-unsaved");
    circuit.save(&path);
    assert!(
        unsaved(&circuit),
        "saved into another file, not the active one"
    );

    assert!(circuit.load(&path));
    let _ = std::fs::remove_file(&path);
    circuit.app.update();
    assert!(!unsaved(&circuit));
}
