//! Custom chips: circuits used as chips.

mod common;

use bevy::prelude::*;
use common::{temp_save_path, TestCircuit};
use logics::{
    builder::CircuitBuilder,
    model::{
        devices::custom_chip::{
            circuit_of, register_chip, ChipDefinition, ChipInternals, CustomChip, DeviceName,
            InsideChip,
        },
        pin::{DevicePins, PinModel},
        signal::Signal::*,
    },
};
use moonshine_save::prelude::Save;

/// Despawns the whole circuit, as "new file" does.
fn clear(circuit: &mut TestCircuit) {
    let world = circuit.app.world_mut();
    let saved: Vec<Entity> = world
        .query_filtered::<Entity, (With<Save>, Without<InsideChip>)>()
        .iter(world)
        .collect();
    for entity in saved {
        let _ = world.try_despawn(entity);
    }
    circuit.app.update();
}

/// Turns the circuit in `circuit` into a chip called `name`, registers it and clears the circuit.
fn make_chip(circuit: &mut TestCircuit, name: &str) -> ChipDefinition {
    let world = circuit.app.world_mut();
    let registry = world.resource::<AppTypeRegistry>().clone();
    let definition = ChipDefinition::from_circuit(name, &circuit_of(world), &registry).unwrap();
    register_chip(world, definition.clone()).unwrap();
    clear(circuit);
    definition
}

/// A half adder: switches A (top) and B, displays S (top) and C.
fn half_adder_chip(circuit: &mut TestCircuit) -> ChipDefinition {
    half_adder_circuit(circuit);
    make_chip(circuit, "HALF")
}

/// The circuit of the half adder chip.
fn half_adder_circuit(circuit: &mut TestCircuit) {
    let mut builder = CircuitBuilder::new();
    let a = builder.place("SWITCH", -200.0, 100.0);
    let b = builder.place("SWITCH", -200.0, -100.0);
    let xor = builder.place("XOR-2", 0.0, 100.0);
    let and = builder.place("AND-2", 0.0, -100.0);
    let s = builder.place("DISPLAY", 200.0, 100.0);
    let c = builder.place("DISPLAY", 200.0, -100.0);
    builder.connect_all([a.pin("Q"), xor.pin("A"), and.pin("A")]);
    builder.connect_all([b.pin("Q"), xor.pin("B"), and.pin("B")]);
    builder.connect(xor.pin("Q"), s.pin("Q"));
    builder.connect(and.pin("Q"), c.pin("Q"));
    let built = builder.build(circuit.app.world_mut()).unwrap();
    for (device, name) in [(a, "A"), (b, "B"), (s, "S"), (c, "C")] {
        circuit
            .app
            .world_mut()
            .entity_mut(built.device(device))
            .insert(DeviceName(name.into()));
    }
    circuit.commit();
}

fn labels(circuit: &mut TestCircuit, chip: Entity) -> Vec<String> {
    let world = circuit.app.world();
    world
        .get::<DevicePins>(chip)
        .unwrap()
        .iter()
        .map(|pin| world.get::<PinModel>(pin).unwrap().label.clone())
        .collect()
}

/// Places a half adder chip with a switch on each input, returns (chip, switch A, switch B).
fn place_half_adder(circuit: &mut TestCircuit, x: f32, y: f32) -> (Entity, Entity, Entity) {
    let chip = circuit.place("HALF", x, y);
    let switch_a = circuit.place("SWITCH", x - 200.0, y + 100.0);
    let switch_b = circuit.place("SWITCH", x - 200.0, y - 100.0);
    circuit.app.update();
    let (a_out, b_out) = (circuit.pin(switch_a, "Q"), circuit.pin(switch_b, "Q"));
    let (chip_a, chip_b) = (circuit.pin(chip, "A"), circuit.pin(chip, "B"));
    circuit.wire(a_out, chip_a);
    circuit.wire(b_out, chip_b);
    circuit.commit();
    (chip, switch_a, switch_b)
}

fn check_half_adder(circuit: &mut TestCircuit, chip: Entity, switch_a: Entity, switch_b: Entity) {
    for (a, b) in [(Low, Low), (Low, High), (High, Low), (High, High)] {
        circuit.set_switch(switch_a, a);
        circuit.set_switch(switch_b, b);
        circuit.tick(4);
        let sum = if (a == High) != (b == High) {
            High
        } else {
            Low
        };
        let carry = if a == High && b == High { High } else { Low };
        assert_eq!(circuit.pin_signal(chip, "S"), sum, "{a:?} + {b:?}");
        assert_eq!(circuit.pin_signal(chip, "C"), carry, "{a:?} + {b:?}");
    }
}

#[test]
fn a_circuit_becomes_a_chip_with_its_switches_and_displays_as_pins() {
    let mut circuit = TestCircuit::new();
    let definition = half_adder_chip(&mut circuit);

    // inputs and outputs are stored from the bottom
    let names = |pins: &[logics::model::devices::custom_chip::InterfacePin]| -> Vec<String> {
        pins.iter().map(|pin| pin.label.clone()).collect()
    };
    assert_eq!(names(&definition.inputs), ["B", "A"]);
    assert_eq!(names(&definition.outputs), ["C", "S"]);

    let chip = circuit.place("HALF", 0.0, 0.0);
    circuit.app.update();
    assert_eq!(labels(&mut circuit, chip), ["B", "A", "C", "S"]);
    assert!(circuit.app.world().get::<ChipInternals>(chip).is_some());
}

#[test]
fn placed_chips_work_like_their_circuit() {
    let mut circuit = TestCircuit::new();
    half_adder_chip(&mut circuit);

    let first = place_half_adder(&mut circuit, 0.0, 0.0);
    let second = place_half_adder(&mut circuit, 0.0, 500.0);
    check_half_adder(&mut circuit, first.0, first.1, first.2);
    check_half_adder(&mut circuit, second.0, second.1, second.2);
}

#[test]
fn deleting_a_chip_deletes_its_circuit() {
    let mut circuit = TestCircuit::new();
    half_adder_chip(&mut circuit);
    let chip = circuit.place("HALF", 0.0, 0.0);
    circuit.app.update();
    assert!(circuit.count::<With<InsideChip>>() > 0);

    circuit.app.world_mut().despawn(chip);
    circuit.commit();

    assert_eq!(circuit.count::<With<InsideChip>>(), 0);
    assert_eq!(circuit.count::<With<Save>>(), 0);
}

#[test]
fn chips_are_saved_with_their_state_and_definition() {
    // a chip with a T flip-flop inside: inputs C and T, output Q
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let clock = builder.place("SWITCH", -200.0, 100.0);
    let toggle = builder.place("SWITCH", -200.0, -100.0);
    let flip_flop = builder.place("T-FF", 0.0, 0.0);
    let q = builder.place("DISPLAY", 200.0, 0.0);
    builder.connect(clock.pin("Q"), flip_flop.pin("C"));
    builder.connect(toggle.pin("Q"), flip_flop.pin("T"));
    builder.connect(flip_flop.pin("Q"), q.pin("Q"));
    let built = builder.build(circuit.app.world_mut()).unwrap();
    for (device, name) in [(clock, "C"), (toggle, "T"), (q, "Q")] {
        circuit
            .app
            .world_mut()
            .entity_mut(built.device(device))
            .insert(DeviceName(name.into()));
    }
    circuit.commit();
    make_chip(&mut circuit, "TOGGLE");

    let chip = circuit.place("TOGGLE", 0.0, 0.0);
    let clock = circuit.place("SWITCH", -200.0, 100.0);
    let toggle = circuit.place("SWITCH", -200.0, -100.0);
    circuit.app.update();
    let (clock_out, toggle_out) = (circuit.pin(clock, "Q"), circuit.pin(toggle, "Q"));
    let (chip_c, chip_t) = (circuit.pin(chip, "C"), circuit.pin(chip, "T"));
    circuit.wire(clock_out, chip_c);
    circuit.wire(toggle_out, chip_t);
    circuit.commit();

    // one rising clock edge with T high toggles the flip-flop inside the chip
    circuit.set_switch(toggle, High);
    circuit.tick(3);
    circuit.set_switch(clock, High);
    circuit.tick(3);
    circuit.set_switch(clock, Low);
    circuit.tick(3);
    assert_eq!(circuit.pin_signal(chip, "Q"), High);

    let path = temp_save_path("custom-chip");
    circuit.save(&path);

    // a new app that does not know the chip
    let mut loaded = TestCircuit::new();
    assert!(loaded.load(&path));
    let _ = std::fs::remove_file(&path);
    loaded.tick(3);

    let world = loaded.app.world_mut();
    let chip = world
        .query_filtered::<Entity, With<CustomChip>>()
        .single(world)
        .unwrap();
    assert_eq!(
        loaded.pin_signal(chip, "Q"),
        High,
        "the state inside the chip is saved"
    );

    // the definition came with the file, so the chip can be placed again
    let second = loaded.place("TOGGLE", 0.0, 400.0);
    loaded.app.update();
    loaded.tick(3);
    assert_eq!(
        loaded.pin_signal(second, "Q"),
        Low,
        "a new chip starts fresh"
    );
}

#[test]
fn chips_can_contain_chips() {
    let mut circuit = TestCircuit::new();
    half_adder_chip(&mut circuit);

    // two half adders in a row: A + B, and its sum + C
    let first = place_half_adder(&mut circuit, 0.0, 0.0);
    let second = circuit.place("HALF", 300.0, 0.0);
    let display = circuit.place("DISPLAY", 600.0, 0.0);
    let switch_c = circuit.place("SWITCH", 100.0, -300.0);
    circuit.app.update();
    for (device, name) in [
        (first.1, "A"),
        (first.2, "B"),
        (switch_c, "C"),
        (display, "S"),
    ] {
        circuit
            .app
            .world_mut()
            .entity_mut(device)
            .insert(DeviceName(name.into()));
    }
    let pins = [
        (circuit.pin(first.0, "S"), circuit.pin(second, "A")),
        (circuit.pin(switch_c, "Q"), circuit.pin(second, "B")),
        (circuit.pin(second, "S"), circuit.pin(display, "Q")),
    ];
    for (from, to) in pins {
        circuit.wire(from, to);
    }
    circuit.commit();
    make_chip(&mut circuit, "XOR3");

    let chip = circuit.place("XOR3", 0.0, 0.0);
    let switches: Vec<Entity> = (0..3)
        .map(|i| circuit.place("SWITCH", -300.0, 100.0 * i as f32))
        .collect();
    circuit.app.update();
    for (switch, label) in switches.iter().zip(["A", "B", "C"]) {
        let (from, to) = (circuit.pin(*switch, "Q"), circuit.pin(chip, label));
        circuit.wire(from, to);
    }
    circuit.commit();

    for value in 0..8u8 {
        for (bit, &switch) in switches.iter().enumerate() {
            let signal = if value >> bit & 1 == 1 { High } else { Low };
            circuit.set_switch(switch, signal);
        }
        circuit.tick(8);
        let expected = if value.count_ones() % 2 == 1 {
            High
        } else {
            Low
        };
        assert_eq!(circuit.pin_signal(chip, "S"), expected, "{value:03b}");
    }
}

#[test]
fn a_pasted_chip_gets_its_own_circuit() {
    use bevy::ecs::system::RunSystemOnce;
    use logics::{
        interaction::copy_paste::{copy_selection, paste_at, Clipboard},
        model::editor::Selected,
    };

    let mut circuit = TestCircuit::new();
    half_adder_chip(&mut circuit);
    let original = circuit.place("HALF", 0.0, 0.0);
    circuit.app.update();
    let inside = circuit.count::<With<InsideChip>>();

    let world = circuit.app.world_mut();
    world.entity_mut(original).insert(Selected);
    world.init_resource::<Clipboard>();
    world.run_system_once(copy_selection).unwrap();
    paste_at(world, Vec2::new(0.0, 400.0));
    circuit.app.update();

    assert_eq!(circuit.count::<With<InsideChip>>(), 2 * inside);
    let world = circuit.app.world_mut();
    let pasted = world
        .query_filtered::<Entity, (With<CustomChip>, Without<InsideChip>)>()
        .iter(world)
        .find(|&chip| chip != original)
        .unwrap();

    let switch_a = circuit.place("SWITCH", -200.0, 500.0);
    let switch_b = circuit.place("SWITCH", -200.0, 300.0);
    circuit.app.update();
    let (a_out, b_out) = (circuit.pin(switch_a, "Q"), circuit.pin(switch_b, "Q"));
    let (chip_a, chip_b) = (circuit.pin(pasted, "A"), circuit.pin(pasted, "B"));
    circuit.wire(a_out, chip_a);
    circuit.wire(b_out, chip_b);
    circuit.commit();
    check_half_adder(&mut circuit, pasted, switch_a, switch_b);
}

#[test]
fn a_chip_file_is_a_save_file_of_its_circuit() {
    use logics::{io::chips::save_as_chip, model::devices::device::DeviceModel};

    let mut circuit = TestCircuit::new();
    half_adder_circuit(&mut circuit);
    // the chip is named after the file
    let folder = std::env::temp_dir().join(format!("logics-test-{}-chips", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("HALF.ron");
    save_as_chip(circuit.app.world_mut(), &path).unwrap();
    circuit.app.update();

    // the chip is known right away
    let chip = circuit.place("HALF", 0.0, 600.0);
    circuit.app.update();
    assert_eq!(labels(&mut circuit, chip), ["B", "A", "C", "S"]);

    // the file reads back as the same chip
    let text = std::fs::read_to_string(&path).unwrap();
    let registry = circuit.app.world().resource::<AppTypeRegistry>().clone();
    let read = ChipDefinition::from_save_file("HALF", &text, &registry).unwrap();
    let names = |pins: &[logics::model::devices::custom_chip::InterfacePin]| -> Vec<String> {
        pins.iter().map(|pin| pin.label.clone()).collect()
    };
    assert_eq!(names(&read.inputs), ["B", "A"]);
    assert_eq!(names(&read.outputs), ["C", "S"]);

    // and it opens as a normal circuit, to edit it
    let mut loaded = TestCircuit::new();
    assert!(loaded.load(&path));
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(loaded.count::<With<DeviceModel>>(), 6);
}

/// A second version of the half adder chip: S is now an OR, C is gone, and there is a new
/// output N (not A).
fn half_adder_chip_v2(circuit: &mut TestCircuit) -> ChipDefinition {
    let mut builder = CircuitBuilder::new();
    let a = builder.place("SWITCH", -200.0, 100.0);
    let b = builder.place("SWITCH", -200.0, -100.0);
    let or = builder.place("OR-2", 0.0, 100.0);
    let not = builder.place("NOT", 0.0, -100.0);
    let s = builder.place("DISPLAY", 200.0, 100.0);
    let n = builder.place("DISPLAY", 200.0, -100.0);
    for (device, name) in [(a, "A"), (b, "B"), (s, "S"), (n, "N")] {
        builder.name(device, name);
    }
    builder.connect_all([a.pin("Q"), or.pin("A"), not.pin("A")]);
    builder.connect(b.pin("Q"), or.pin("B"));
    builder.connect(or.pin("Q"), s.pin("Q"));
    builder.connect(not.pin("Q"), n.pin("Q"));
    builder.build_chip(circuit.app.world_mut(), "HALF").unwrap()
}

#[test]
fn placed_chips_are_updated_to_a_new_version() {
    use logics::model::{devices::custom_chip::update_placed_chips, wire::WireSegment};

    let mut circuit = TestCircuit::new();
    half_adder_chip(&mut circuit);
    let (chip, switch_a, switch_b) = place_half_adder(&mut circuit, 0.0, 0.0);
    // a display on the carry, its wire goes away with the pin
    let display = circuit.place("DISPLAY", 300.0, -100.0);
    circuit.app.update();
    let (carry, display_in) = (circuit.pin(chip, "C"), circuit.pin(display, "Q"));
    circuit.wire(carry, display_in);
    circuit.commit();
    assert_eq!(
        circuit.count::<(With<WireSegment>, Without<InsideChip>)>(),
        3
    );

    half_adder_chip_v2(&mut circuit);
    let updated = update_placed_chips(circuit.app.world_mut(), "HALF");
    circuit.commit();

    assert_eq!(updated, 1);
    let mut pins = labels(&mut circuit, chip);
    pins.sort();
    assert_eq!(pins, ["A", "B", "N", "S"]);
    assert_eq!(
        circuit.count::<(With<WireSegment>, Without<InsideChip>)>(),
        2,
        "the wires to A and B are kept, the one to C is gone"
    );

    // the new circuit is inside: S = A or B, N = not A
    for (a, b) in [(Low, Low), (Low, High), (High, Low), (High, High)] {
        circuit.set_switch(switch_a, a);
        circuit.set_switch(switch_b, b);
        circuit.tick(4);
        let or = if a == High || b == High { High } else { Low };
        let not = if a == High { Low } else { High };
        assert_eq!(circuit.pin_signal(chip, "S"), or, "{a:?} or {b:?}");
        assert_eq!(circuit.pin_signal(chip, "N"), not, "not {a:?}");
    }
}

#[test]
fn loading_a_circuit_updates_chips_that_changed_in_the_library() {
    let mut circuit = TestCircuit::new();
    half_adder_chip(&mut circuit);
    place_half_adder(&mut circuit, 0.0, 0.0);
    let path = temp_save_path("outdated-chip");
    circuit.save(&path);

    // another app, where the library has the new version
    let mut newer = TestCircuit::new();
    half_adder_chip_v2(&mut newer);
    assert!(newer.load(&path));
    let _ = std::fs::remove_file(&path);
    newer.app.update();

    let world = newer.app.world_mut();
    let chip = world
        .query_filtered::<Entity, (With<CustomChip>, Without<InsideChip>)>()
        .single(world)
        .unwrap();
    let mut pins = labels(&mut newer, chip);
    pins.sort();
    assert_eq!(pins, ["A", "B", "N", "S"]);
}
