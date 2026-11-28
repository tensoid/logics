//! RAM and ROM.

mod common;

use bevy::prelude::*;
use common::{temp_save_path, TestCircuit};
use logics::{
    builder::{BuiltCircuit, CircuitBuilder, DeviceRef},
    model::{
        devices::memory::{set_address_width, set_contents, MemoryContents, Ram, Rom},
        pin::DevicePins,
        signal::{SignalState, Value},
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

fn output(circuit: &mut TestCircuit, device: Entity) -> u64 {
    let pin = circuit.pin(device, "Q");
    let value = circuit
        .app
        .world()
        .get::<SignalState>(pin)
        .unwrap()
        .get_value();
    assert_eq!(value.conflict, 0);
    value.bits
}

/// A RAM with inputs for address, data, write enable and clock, and an output.
struct RamCircuit {
    circuit: TestCircuit,
    address: Entity,
    data: Entity,
    write_enable: Entity,
    clock: Entity,
    out: Entity,
    ram: Entity,
}

fn ram_circuit() -> RamCircuit {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let ram = builder.place("RAM", 0.0, 0.0);
    let address = builder.place("BUS IN", -400.0, 250.0);
    builder.width(address, 4);
    let data = builder.place("BUS IN", -400.0, 100.0);
    let write_enable = builder.place("SWITCH", -400.0, -50.0);
    let clock = builder.place("SWITCH", -400.0, -150.0);
    let out = builder.place("BUS OUT", 350.0, 0.0);
    builder.connect(address.pin("Q"), ram.pin("A"));
    builder.connect(data.pin("Q"), ram.pin("D"));
    builder.connect(write_enable.pin("Q"), ram.pin("WE"));
    builder.connect(clock.pin("Q"), ram.pin("C"));
    builder.connect(ram.pin("Q"), out.pin("Q"));
    let built: BuiltCircuit = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    let d = |device: DeviceRef| built.device(device);
    RamCircuit {
        address: d(address),
        data: d(data),
        write_enable: d(write_enable),
        clock: d(clock),
        out: d(out),
        ram: d(ram),
        circuit,
    }
}

impl RamCircuit {
    fn write(&mut self, address: u64, data: u64) {
        set(&mut self.circuit, self.address, address);
        set(&mut self.circuit, self.data, data);
        set(&mut self.circuit, self.write_enable, 1);
        set(&mut self.circuit, self.clock, 1);
        set(&mut self.circuit, self.clock, 0);
        set(&mut self.circuit, self.write_enable, 0);
    }

    fn read(&mut self, address: u64) -> u64 {
        set(&mut self.circuit, self.address, address);
        output(&mut self.circuit, self.out)
    }
}

#[test]
fn a_ram_stores_words_on_the_clock_edge_while_write_is_enabled() {
    let mut ram = ram_circuit();
    ram.write(3, 0x42);
    ram.write(7, 0x99);
    assert_eq!(ram.read(3), 0x42);
    assert_eq!(ram.read(7), 0x99);
    assert_eq!(ram.read(4), 0);

    // without write enable nothing is stored
    set(&mut ram.circuit, ram.address, 3);
    set(&mut ram.circuit, ram.data, 0x11);
    set(&mut ram.circuit, ram.clock, 1);
    set(&mut ram.circuit, ram.clock, 0);
    assert_eq!(ram.read(3), 0x42);

    // the contents are written to the model
    let contents = ram
        .circuit
        .app
        .world()
        .get::<MemoryContents>(ram.ram)
        .unwrap();
    assert_eq!((contents.0[3], contents.0[7]), (0x42, 0x99));
}

#[test]
fn ram_contents_are_saved() {
    let mut ram = ram_circuit();
    ram.write(5, 0xAB);
    let path = temp_save_path("ram");
    ram.circuit.save(&path);

    let mut loaded = TestCircuit::new();
    assert!(loaded.load(&path));
    let _ = std::fs::remove_file(&path);
    let world = loaded.app.world_mut();
    let device = world
        .query_filtered::<Entity, With<Ram>>()
        .single(world)
        .unwrap();
    assert_eq!(world.get::<MemoryContents>(device).unwrap().0[5], 0xAB);
}

#[test]
fn a_rom_shows_its_contents_and_follows_edits() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let rom = builder.place("ROM", 0.0, 0.0);
    builder.address_width(rom, 3);
    builder.contents(rom, [0x10, 0x20, 0x30]);
    let address = builder.place("BUS IN", -300.0, 0.0);
    builder.width(address, 3);
    let out = builder.place("BUS OUT", 300.0, 0.0);
    builder.connect(address.pin("Q"), rom.pin("A"));
    builder.connect(rom.pin("Q"), out.pin("Q"));
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    let (rom, address, out) = (built.device(rom), built.device(address), built.device(out));
    assert_eq!(
        circuit
            .app
            .world()
            .get::<MemoryContents>(rom)
            .unwrap()
            .0
            .len(),
        8
    );

    set(&mut circuit, address, 1);
    assert_eq!(output(&mut circuit, out), 0x20);
    set(&mut circuit, address, 5);
    assert_eq!(output(&mut circuit, out), 0);

    // edited contents are used right away
    set_contents(circuit.app.world_mut(), rom, "1 2 3 4 5 66").unwrap();
    circuit.tick(3);
    assert_eq!(output(&mut circuit, out), 0x66);
    assert!(circuit.app.world().get::<Rom>(rom).is_some());
}

#[test]
fn the_address_width_sets_the_number_of_words() {
    let mut ram = ram_circuit();
    ram.write(15, 0x77);
    set_address_width(ram.circuit.app.world_mut(), ram.ram, 6).unwrap();
    let contents = ram
        .circuit
        .app
        .world()
        .get::<MemoryContents>(ram.ram)
        .unwrap();
    assert_eq!(contents.0.len(), 64);
    assert_eq!(contents.0[15], 0x77, "the words are kept");
    let address_pin = ram.circuit.pin(ram.ram, "A");
    let width = ram
        .circuit
        .app
        .world()
        .get::<logics::model::pin::PinModel>(address_pin)
        .unwrap()
        .width;
    assert_eq!(width, 6);
    assert!(set_address_width(ram.circuit.app.world_mut(), ram.ram, 13).is_err());
}
