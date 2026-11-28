//! Generates circuits with the [`CircuitBuilder`] and saves them as save files.
//!
//! ```text
//! cargo run --example generate -- <circuit> <file>
//! cargo run --example generate -- adder-8 saves/8-bit-adder.ron
//! ```

use std::path::PathBuf;

use bevy::prelude::*;
use logics::{
    builder::{blocks::adder, CircuitBuilder},
    io::{save_world, IoPlugin},
    model::ModelPlugin,
    simulation::SimulationPlugin,
};
use moonshine_save::prelude::*;

/// All circuits that can be generated, by name.
fn circuit(name: &str) -> Option<CircuitBuilder> {
    let mut builder = CircuitBuilder::new();
    match name {
        "adder-4" => {
            adder(&mut builder, 4);
        }
        "adder-8" => {
            adder(&mut builder, 8);
        }
        _ => return None,
    }
    Some(builder)
}

const NAMES: &str = "adder-4, adder-8";

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(name), Some(path)) = (args.next(), args.next()) else {
        eprintln!("usage: generate <circuit> <file>, circuits: {NAMES}");
        std::process::exit(2);
    };
    let Some(builder) = circuit(&name) else {
        eprintln!("unknown circuit {name}, circuits: {NAMES}");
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

    if let Err(error) = builder.build(app.world_mut()) {
        eprintln!("building {name} failed: {error}");
        std::process::exit(1);
    }
    app.update();

    app.world_mut()
        .trigger_save(save_world(PathBuf::from(&path)));
    app.update();
    println!("saved {name} to {path}");
}
