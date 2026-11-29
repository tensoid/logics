//! Generates circuits with the [`CircuitBuilder`] and saves them as save files.
//!
//! ```text
//! cargo run --example generate -- <circuit> <file>
//! cargo run --example generate -- adder-8 saves/8-bit-adder.ron
//! ```

use std::path::PathBuf;

use bevy::prelude::*;
use logics::{
    builder::{
        blocks::{
            adder, adder_from_chips, alu_chip, alu_circuit, bouncing_pixel_program, cpu,
            fibonacci_program, full_adder_chip, line_program, munching_squares_program,
            sierpinski_program, ALU_CHIP,
        },
        BuildError, CircuitBuilder,
    },
    io::{project_folder, save_world, IoPlugin},
    model::{
        devices::custom_chip::{register_chip, ChipDefinition},
        pin::DevicePins,
        signal::{SignalState, Value},
        ModelPlugin,
    },
    simulation::SimulationPlugin,
};
use moonshine_save::prelude::*;

const NAMES: &str =
    "adder-4, adder-8, adder-8-chips, bus-demo, alu-chip, alu-demo, cpu-demo, cpu-line-demo, cpu-sierpinski-demo, cpu-bounce-demo, cpu-munching-demo";

/// Builds the circuit called `name` into `world`, `None` if there is no such circuit.
fn generate(name: &str, world: &mut World) -> Option<Result<(), BuildError>> {
    let mut builder = CircuitBuilder::new();
    match name {
        "adder-8-chips" => {
            if let Err(error) = full_adder_chip(world) {
                return Some(Err(error));
            }
            adder_from_chips(&mut builder, 8);
        }
        "adder-4" => {
            adder(&mut builder, 4);
        }
        "adder-8" => {
            adder(&mut builder, 8);
        }
        "bus-demo" => return Some(bus_demo(world)),
        // the circuit of the ALU chip, saved into the chip library it becomes the chip
        "alu-chip" => alu_circuit(&mut builder),
        "alu-demo" => return Some(alu_demo(world)),
        "cpu-demo" => {
            if let Err(error) = library_alu(world) {
                return Some(Err(error));
            }
            cpu(&mut builder, &fibonacci_program());
        }
        "cpu-line-demo" => {
            if let Err(error) = library_alu(world) {
                return Some(Err(error));
            }
            cpu(&mut builder, &line_program());
        }
        "cpu-bounce-demo" | "cpu-munching-demo" => {
            if let Err(error) = library_alu(world) {
                return Some(Err(error));
            }
            let program = match name {
                "cpu-bounce-demo" => bouncing_pixel_program(),
                _ => munching_squares_program(),
            };
            let cpu = cpu(&mut builder, &program);
            // the timing analysis finds 11 ticks enough, twice as fast as the default 24
            builder.period(cpu.clock, 12);
        }
        "cpu-sierpinski-demo" => {
            if let Err(error) = library_alu(world) {
                return Some(Err(error));
            }
            cpu(&mut builder, &sierpinski_program());
        }
        _ => return None,
    }
    Some(builder.build(world).map(|_| ()))
}

/// A tour of the bus parts, in four parts:
///
/// - two bus inputs added and compared, the carry and the comparison on LEDs,
/// - the bits of the sum on LEDs, through a splitter,
/// - a counter driven by a clock, and a bus multiplexer that picks the counter or the sum,
/// - a register that stores the picked value when the button is pressed.
fn bus_demo(world: &mut World) -> Result<(), BuildError> {
    let mut b = CircuitBuilder::new();

    // adding and comparing
    let a = b.place("BUS IN", -650.0, 350.0);
    let bb = b.place("BUS IN", -650.0, 175.0);
    let add = b.place("ADD", -350.0, 300.0);
    let sum = b.place("BUS OUT", -50.0, 425.0);
    let carry = b.place("LED", -50.0, 325.0);
    let compare = b.place("CMP", -350.0, 75.0);
    let less = b.place("LED", -50.0, 125.0);
    let equal = b.place("LED", -50.0, 75.0);
    let greater = b.place("LED", -50.0, 25.0);
    for (device, name) in [
        (a, "A"),
        (bb, "B"),
        (sum, "A + B"),
        (carry, "CARRY"),
        (less, "A < B"),
        (equal, "A = B"),
        (greater, "A > B"),
    ] {
        b.name(device, name);
    }
    b.connect_all([a.pin("Q"), add.pin("A"), compare.pin("A")]);
    b.connect_all([bb.pin("Q"), add.pin("B"), compare.pin("B")]);
    b.connect(add.pin("COUT"), carry.pin("Q"));
    b.connect(compare.pin("LT"), less.pin("Q"));
    b.connect(compare.pin("EQ"), equal.pin("Q"));
    b.connect(compare.pin("GT"), greater.pin("Q"));

    // the bits of the sum
    let split = b.place("SPLIT", 200.0, 250.0);
    b.connect_all([add.pin("S"), sum.pin("Q"), split.pin("B")]);
    for bit in 0..8 {
        let light = b.place("LED", 350.0, 250.0 + (bit as f32 - 3.5) * 50.0);
        b.name(light, format!("BIT {bit}"));
        b.connect(split.pin(bit.to_string()), light.pin("Q"));
    }

    // counting, picking and storing
    let clock = b.place("CLOCK", -650.0, -250.0);
    let counter = b.place("BUS CNT", -400.0, -250.0);
    let count = b.place("BUS OUT", -150.0, -100.0);
    let pick = b.place("SWITCH", -400.0, -450.0);
    let mux = b.place("BUS MUX", 0.0, -300.0);
    let picked = b.place("BUS OUT", 250.0, -150.0);
    let store = b.place("BUTTON", 0.0, -550.0);
    let register = b.place("BUS REG", 300.0, -400.0);
    let stored = b.place("BUS OUT", 550.0, -400.0);
    for (device, name) in [
        (clock, "CLOCK"),
        (count, "COUNT"),
        (pick, "SUM / COUNT"),
        (picked, "PICKED"),
        (store, "STORE"),
        (stored, "STORED"),
    ] {
        b.name(device, name);
    }
    b.connect(clock.pin("Q"), counter.pin("C"));
    b.connect_all([counter.pin("Q"), count.pin("Q"), mux.pin("A")]);
    b.connect(add.pin("S"), mux.pin("B"));
    b.connect(pick.pin("Q"), mux.pin("S"));
    b.connect_all([mux.pin("Q"), picked.pin("Q"), register.pin("D")]);
    b.connect(store.pin("Q"), register.pin("C"));
    b.connect(register.pin("Q"), stored.pin("Q"));

    let built = b.build(world)?;

    // start with 0x64 + 0x39
    for (input, value) in [(a, 0x64), (bb, 0x39)] {
        let pin = world.get::<DevicePins>(built.device(input)).unwrap()[0];
        world.get_mut::<SignalState>(pin).unwrap().set_value(Value {
            bits: value,
            conflict: 0,
        });
    }
    Ok(())
}

/// Makes the ALU chip known, the one in the chip library (`alu-chip`) if there is one,
/// so circuits that use it have exactly that version.
fn library_alu(world: &mut World) -> Result<(), BuildError> {
    let library_file = project_folder("chips").join(format!("{ALU_CHIP}.ron"));
    match std::fs::read_to_string(&library_file) {
        Ok(text) => {
            let registry = world.resource::<AppTypeRegistry>().clone();
            let definition = ChipDefinition::from_save_file(ALU_CHIP, &text, &registry)
                .map_err(|error| BuildError::Chip(error.to_string()))?;
            register_chip(world, definition)
                .map_err(|error| BuildError::Chip(error.to_string()))?;
        }
        Err(_) => {
            alu_chip(world)?;
        }
    }
    Ok(())
}

/// The ALU chip with inputs and outputs: 100 + 57.
fn alu_demo(world: &mut World) -> Result<(), BuildError> {
    library_alu(world)?;
    let mut b = CircuitBuilder::new();
    let alu = b.place(ALU_CHIP, 0.0, 0.0);
    let a = b.place("BUS IN", -450.0, 200.0);
    let bb = b.place("BUS IN", -450.0, 25.0);
    let op = b.place("BUS IN", -450.0, -200.0);
    b.width(op, 3);
    let y = b.place("BUS OUT", 450.0, 150.0);
    let flags = [
        ("Z", b.place("LED", 450.0, 0.0)),
        ("C", b.place("LED", 450.0, -75.0)),
        ("N", b.place("LED", 450.0, -150.0)),
    ];
    b.name(a, "A");
    b.name(bb, "B");
    b.name(op, "OP: 0 + 1 - 2 AND 3 OR 4 XOR 5 NOT A 6 A 7 B");
    b.name(y, "Y");
    b.connect(a.pin("Q"), alu.pin("A"));
    b.connect(bb.pin("Q"), alu.pin("B"));
    b.connect(op.pin("Q"), alu.pin("OP"));
    b.connect(alu.pin("Y"), y.pin("Q"));
    for (flag, light) in flags {
        b.name(light, flag);
        b.connect(alu.pin(flag), light.pin("Q"));
    }
    let built = b.build(world)?;

    for (input, value) in [(a, 100), (bb, 57)] {
        let pin = world.get::<DevicePins>(built.device(input)).unwrap()[0];
        world.get_mut::<SignalState>(pin).unwrap().set_value(Value {
            bits: value,
            conflict: 0,
        });
    }
    Ok(())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(name), Some(path)) = (args.next(), args.next()) else {
        eprintln!("usage: generate <circuit> <file>, circuits: {NAMES}");
        std::process::exit(2);
    };
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        ModelPlugin,
        SimulationPlugin,
        IoPlugin,
    ));
    app.update();

    match generate(&name, app.world_mut()) {
        None => {
            eprintln!("unknown circuit {name}, circuits: {NAMES}");
            std::process::exit(2);
        }
        Some(Err(error)) => {
            eprintln!("building {name} failed: {error}");
            std::process::exit(1);
        }
        Some(Ok(())) => {}
    }
    // a few ticks, so the saved circuit shows the values of its inputs
    for _ in 0..10 {
        app.update();
    }

    app.world_mut()
        .trigger_save(save_world(PathBuf::from(&path)));
    app.update();
    println!("saved {name} to {path}");
}
