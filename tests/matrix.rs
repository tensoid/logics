//! The matrix display.

mod common;

use bevy::prelude::*;
use common::{temp_save_path, TestCircuit};
use logics::{
    builder::CircuitBuilder,
    model::{
        devices::memory::{set_address_width, Matrix, MemoryContents},
        pin::{DevicePins, PinModel},
        signal::{Signal, SignalState, Value},
    },
};

/// Sets the value of an input device (bus input or switch).
fn set(circuit: &mut TestCircuit, device: Entity, bits: u64) {
    let pin = circuit.app.world().get::<DevicePins>(device).unwrap()[0];
    circuit
        .app
        .world_mut()
        .get_mut::<SignalState>(pin)
        .unwrap()
        .set_value(Value { bits, conflict: 0 });
    circuit.tick(3);
}

fn pixels(circuit: &TestCircuit, matrix: Entity) -> Vec<u64> {
    circuit
        .app
        .world()
        .get::<MemoryContents>(matrix)
        .unwrap()
        .0
        .clone()
}

#[test]
fn it_stores_pixels_and_clears_them() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let matrix = builder.place("MATRIX", 0.0, 0.0);
    let address = builder.place("BUS IN", -500.0, 250.0);
    let data = builder.place("SWITCH", -500.0, 100.0);
    let write_enable = builder.place("SWITCH", -500.0, 0.0);
    let clock = builder.place("SWITCH", -500.0, -100.0);
    let clear = builder.place("SWITCH", -500.0, -200.0);
    builder.connect(address.pin("Q"), matrix.pin("A"));
    builder.connect(data.pin("Q"), matrix.pin("D"));
    builder.connect(write_enable.pin("Q"), matrix.pin("WE"));
    builder.connect(clock.pin("Q"), matrix.pin("C"));
    builder.connect(clear.pin("Q"), matrix.pin("CLR"));
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    let d = |device| built.device(device);
    let matrix = d(matrix);
    assert_eq!(pixels(&circuit, matrix).len(), 256, "16x16 when placed");

    // pixel (3, 2) of 16x16 is address 2 * 16 + 3
    set(&mut circuit, d(address), 35);
    set(&mut circuit, d(data), 1);
    set(&mut circuit, d(write_enable), 1);
    set(&mut circuit, d(clock), 1);
    let lit: Vec<usize> = (0..256)
        .filter(|&i| pixels(&circuit, matrix)[i] == 1)
        .collect();
    assert_eq!(lit, [35]);

    circuit.set_switch(d(clear), Signal::High);
    circuit.tick(3);
    assert!(pixels(&circuit, matrix).iter().all(|&pixel| pixel == 0));
}

#[test]
fn its_resolution_is_set_by_the_address_width() {
    let mut circuit = TestCircuit::new();
    let matrix = circuit.place("MATRIX", 0.0, 0.0);
    let world = circuit.app.world_mut();

    // 8x8
    set_address_width(world, matrix, 6).unwrap();
    assert_eq!(world.get::<MemoryContents>(matrix).unwrap().0.len(), 64);
    let address_pin = world
        .get::<DevicePins>(matrix)
        .unwrap()
        .iter()
        .find(|&pin| world.get::<PinModel>(pin).unwrap().label == "A")
        .unwrap();
    assert_eq!(world.get::<PinModel>(address_pin).unwrap().width, 6);

    assert!(set_address_width(world, matrix, 7).is_err(), "not square");
    assert!(set_address_width(world, matrix, 12).is_err(), "too big");
}

#[test]
fn its_pixels_are_saved() {
    let mut circuit = TestCircuit::new();
    let matrix = circuit.place("MATRIX", 0.0, 0.0);
    let mut contents = vec![0; 256];
    contents[17] = 1;
    circuit
        .app
        .world_mut()
        .entity_mut(matrix)
        .insert(MemoryContents(contents.clone()));
    let path = temp_save_path("matrix");
    circuit.save(&path);

    let mut loaded = TestCircuit::new();
    assert!(loaded.load(&path));
    let world = loaded.app.world_mut();
    let saved = world
        .query_filtered::<&MemoryContents, With<Matrix>>()
        .single(world)
        .unwrap();
    assert_eq!(saved.0, contents);
}
