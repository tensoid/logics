//! Saving and loading circuits.

mod common;

use bevy::prelude::*;
use common::{temp_save_path, TestCircuit};
use logics::{
    model::{
        devices::{device::DeviceModel, generic_chip::GenericChip},
        pin::{PinModel, PinOf},
        position::Position,
        signal::Signal::*,
        wire::{
            EndOfWires, JointOf, StartOfWires, WireEnd, WireJointModel, WireJoints, WireModel,
            WireStart,
        },
    },
    simulation::netlist::Netlist,
};
use moonshine_save::prelude::Save;

/// Despawns all saved models, as "new file" does.
fn clear(circuit: &mut TestCircuit) {
    let saved: Vec<Entity> = circuit
        .app
        .world_mut()
        .query_filtered::<Entity, With<Save>>()
        .iter(circuit.app.world())
        .collect();
    for entity in saved {
        let _ = circuit.app.world_mut().try_despawn(entity);
    }
}

#[test]
fn a_saved_circuit_loads_with_all_connections() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", -100.0, 0.0);
    let not = circuit.place("NOT", 0.0, 0.0);
    let display = circuit.place("DISPLAY", 100.0, 0.0);
    let (switch_out, not_in, not_out, display_in) = (
        circuit.pin(switch, "Q"),
        circuit.pin(not, "A"),
        circuit.pin(not, "Q"),
        circuit.pin(display, "Q"),
    );
    let wire = circuit.wire(switch_out, not_in);
    circuit.wire(not_out, display_in);
    circuit.app.world_mut().spawn((
        WireJointModel,
        Position(Vec2::new(-50.0, 40.0)),
        JointOf(wire),
    ));
    circuit.tick(5);

    let path = temp_save_path("round-trip");
    circuit.save(&path);
    clear(&mut circuit);
    assert_eq!(circuit.count::<With<Save>>(), 0);

    assert!(circuit.load(&path), "loading failed");
    let _ = std::fs::remove_file(&path);

    assert_eq!(circuit.count::<With<DeviceModel>>(), 3);
    assert_eq!(circuit.count::<With<PinModel>>(), 4);
    assert_eq!(circuit.count::<With<WireModel>>(), 2);
    assert_eq!(circuit.count::<With<WireJointModel>>(), 1);

    // every relationship points to loaded entities, in both directions
    let world = circuit.app.world_mut();
    for (pin, pin_of) in world.query::<(Entity, &PinOf)>().iter(world) {
        assert!(world
            .get::<logics::model::pin::DevicePins>(pin_of.0)
            .unwrap()
            .contains(&pin));
    }
    for (wire, start, end) in world.query::<(Entity, &WireStart, &WireEnd)>().iter(world) {
        assert!(world
            .get::<StartOfWires>(start.0)
            .unwrap()
            .iter()
            .any(|w| w == wire));
        assert!(world
            .get::<EndOfWires>(end.0)
            .unwrap()
            .iter()
            .any(|w| w == wire));
    }
    for (joint, joint_of) in world.query::<(Entity, &JointOf)>().iter(world) {
        assert!(world
            .get::<WireJoints>(joint_of.0)
            .unwrap()
            .contains(&joint));
    }

    // and the loaded circuit still simulates
    let switch = world
        .query_filtered::<Entity, With<logics::model::devices::binary_io::BinarySwitch>>()
        .single(world)
        .unwrap();
    let display = world
        .query_filtered::<Entity, With<logics::model::devices::binary_io::BinaryDisplay>>()
        .single(world)
        .unwrap();
    circuit.tick(5);
    assert_eq!(circuit.pin_signal(display, "Q"), High, "NOT of low");
    circuit.set_switch(switch, High);
    circuit.tick(5);
    assert_eq!(circuit.pin_signal(display, "Q"), Low, "NOT of high");
}

#[test]
fn all_files_in_the_saves_folder_load() {
    let saves = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("saves");
    let files: Vec<_> = std::fs::read_dir(&saves)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "ron"))
        .collect();
    assert!(!files.is_empty(), "no save files in {}", saves.display());

    for file in files {
        let mut circuit = TestCircuit::new();
        assert!(circuit.load(&file), "{} failed to load", file.display());
        assert!(
            circuit.count::<With<DeviceModel>>() > 0,
            "{} is empty",
            file.display()
        );

        // every chip is part of the simulation
        circuit.tick(1);
        let chips = circuit.count::<With<GenericChip>>();
        let simulated = circuit.app.world().resource::<Netlist>().chips.len();
        assert_eq!(
            simulated,
            chips,
            "{}: not every chip is simulated",
            file.display()
        );
    }
}
