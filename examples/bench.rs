//! Measures how many simulation ticks per second a circuit runs at, without a window and
//! without the speed limit of the app.
//!
//! ```text
//! cargo run --release --example bench -- <save file> [seconds]
//! cargo run --release --example bench -- saves/cpu-sierpinski-demo.ron
//! ```
//!
//! Run it with `--release`, a debug build is many times slower.

use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use bevy::prelude::*;
use logics::{
    io::IoPlugin,
    model::ModelPlugin,
    simulation::{
        control::{run_simulation_tick, MAX_TICKS_PER_FRAME, SPEEDS},
        netlist::Netlist,
        timing::analyze_timing,
        SimulationPlugin,
    },
};
use moonshine_save::prelude::*;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next().map(PathBuf::from) else {
        eprintln!("usage: bench <save file> [seconds]");
        std::process::exit(2);
    };
    let seconds: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(3.0);

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        ModelPlugin,
        SimulationPlugin,
        IoPlugin,
    ));
    app.update();
    app.world_mut()
        .trigger_load(LoadWorld::default_from_file(path.clone()));
    // loading, then the custom chips are expanded and the netlist is built
    for _ in 0..5 {
        app.update();
    }

    let world = app.world_mut();
    run_simulation_tick(world);
    let netlist = world.resource::<Netlist>();
    let slots = netlist.current.len();
    if slots == 0 {
        eprintln!("{} has no circuit (or could not be loaded)", path.display());
        std::process::exit(1);
    }
    println!(
        "{}: {} chips, {} memories, {} net bits",
        path.display(),
        netlist.chips.len(),
        netlist.memories.len(),
        slots
    );
    let timing = analyze_timing(netlist);
    println!(
        "critical path: {} ticks{}",
        timing.min_period,
        if timing.clocked {
            " (shortest clock period)"
        } else {
            " (no clocked parts)"
        }
    );

    // a short warm up, then ticks in batches until the time is up
    for _ in 0..1000 {
        run_simulation_tick(world);
    }
    let budget = Duration::from_secs_f64(seconds);
    let start = Instant::now();
    let mut ticks: u64 = 0;
    while start.elapsed() < budget {
        for _ in 0..1000 {
            run_simulation_tick(world);
        }
        ticks += 1000;
    }
    let elapsed = start.elapsed().as_secs_f64();
    let per_second = ticks as f64 / elapsed;

    println!(
        "{ticks} ticks in {elapsed:.2} s: {per_second:.0} ticks/s, {:.2} µs per tick",
        1e6 / per_second
    );
    // the app runs at 60 ticks per second at 1x, at most MAX_TICKS_PER_FRAME per frame
    let max_speed = SPEEDS[SPEEDS.len() - 1];
    println!(
        "that is {:.0}x real time (the app offers up to {max_speed}x, \
         {MAX_TICKS_PER_FRAME} ticks per frame)",
        per_second / 60.0
    );
}
