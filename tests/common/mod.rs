//! A headless app with the model, simulation and io layers, and helpers to build circuits.
#![allow(dead_code)] // not every test file uses every helper

use std::path::PathBuf;

use bevy::{ecs::system::RunSystemOnce, prelude::*, time::TimeUpdateStrategy};
use logics::{
    history::{self, HistoryPlugin, Redo, Undo},
    io::IoPlugin,
    model::{
        devices::device::DeviceRegistry,
        editor::EditCommitted,
        pin::{DevicePins, PinModel},
        position::Position,
        signal::{Signal, SignalState},
        wire::{segment, spawn_wire, WireGraph},
        ModelPlugin,
    },
    simulation::{control::SIMULATED_TICK, SimulationPlugin},
};
use moonshine_save::prelude::*;

/// A circuit in a headless app. Every [`TestCircuit::tick`] runs exactly one simulation step.
pub struct TestCircuit {
    pub app: App,
}

impl TestCircuit {
    pub fn new() -> Self {
        Self::with(|_| {})
    }

    /// A circuit with more plugins or resources, added by `setup` before the first update.
    pub fn with(setup: impl FnOnce(&mut App)) -> Self {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            ModelPlugin,
            SimulationPlugin,
            IoPlugin,
            HistoryPlugin,
        ));
        setup(&mut app);

        // advance time by exactly one tick per update,
        // so every update runs exactly one simulation tick at a speed of 1×
        app.insert_resource(TimeUpdateStrategy::ManualDuration(SIMULATED_TICK));

        // the first update only initializes time
        app.update();

        // the empty circuit is the first state of the undo history
        history::reset(app.world_mut());

        Self { app }
    }

    /// Places a device by its id, as the chip selector does.
    pub fn place(&mut self, id: &str, x: f32, y: f32) -> Entity {
        let id = id.to_string();
        self.app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands, registry: Res<DeviceRegistry>| {
                    registry
                        .spawn(&id, &mut commands, Position(Vec2::new(x, y)))
                        .unwrap_or_else(|| panic!("unknown device {id}"))
                },
            )
            .unwrap()
    }

    /// The pin of a device with the given label.
    pub fn pin(&mut self, device: Entity, label: &str) -> Entity {
        let world = self.app.world_mut();
        let pins: Vec<Entity> = world.get::<DevicePins>(device).unwrap().to_vec();
        pins.into_iter()
            .find(|&pin| world.get::<PinModel>(pin).unwrap().label == label)
            .unwrap_or_else(|| panic!("device has no pin {label}"))
    }

    /// Connects two pins (or wire nodes) with a single straight segment.
    pub fn wire(&mut self, from: Entity, to: Entity) -> Entity {
        self.app.world_mut().spawn(segment(from, to)).id()
    }

    /// Draws a wire along `points` and commits it, as placing a wire with the mouse does.
    pub fn draw(&mut self, points: &[Vec2]) {
        let points = points.to_vec();
        self.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| spawn_wire(&mut commands, &points))
            .unwrap();
        self.commit();
    }

    /// The position of a pin or wire node on the board.
    pub fn position(&mut self, endpoint: Entity) -> Vec2 {
        self.app
            .world_mut()
            .run_system_once(move |graph: WireGraph| -> Option<Vec2> { graph.position(endpoint) })
            .unwrap()
            .expect("not a pin or node")
    }

    /// The segments at a pin or wire node.
    pub fn segments_at(&mut self, endpoint: Entity) -> Vec<Entity> {
        self.app
            .world_mut()
            .run_system_once(move |graph: WireGraph| -> Vec<Entity> {
                graph.segments_at(endpoint).collect()
            })
            .unwrap()
    }

    /// Sets the output of a binary switch.
    pub fn set_switch(&mut self, switch: Entity, signal: Signal) {
        let output = self.pin(switch, "Q");
        self.app
            .world_mut()
            .get_mut::<SignalState>(output)
            .unwrap()
            .set_signal(signal);
    }

    pub fn signal(&self, pin_or_wire: Entity) -> Signal {
        self.app
            .world()
            .get::<SignalState>(pin_or_wire)
            .unwrap()
            .get_signal()
    }

    /// The signal of a pin of a device.
    pub fn pin_signal(&mut self, device: Entity, label: &str) -> Signal {
        let pin = self.pin(device, label);
        self.signal(pin)
    }

    /// Finishes an edit, it becomes one undo step.
    pub fn commit(&mut self) {
        self.app.world_mut().write_message(EditCommitted);
        self.app.update();
    }

    pub fn undo(&mut self) {
        self.app.world_mut().write_message(Undo);
        self.app.update();
    }

    pub fn redo(&mut self) {
        self.app.world_mut().write_message(Redo);
        self.app.update();
    }

    /// Writes a message, e.g. to control the simulation, and runs one update.
    pub fn send<M: Message>(&mut self, message: M) {
        self.app.world_mut().write_message(message);
        self.app.update();
    }

    pub fn tick(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.app.update();
        }
    }

    pub fn count<F: bevy::ecs::query::QueryFilter>(&mut self) -> usize {
        self.app
            .world_mut()
            .query_filtered::<(), F>()
            .iter(self.app.world())
            .count()
    }

    pub fn exists(&self, entity: Entity) -> bool {
        self.app.world().get_entity(entity).is_ok()
    }

    /// Saves all models into a file, as the "save" action does.
    pub fn save(&mut self, path: impl Into<PathBuf>) {
        self.app
            .world_mut()
            .trigger_save(logics::io::save_world(path.into()));
        self.app.update();
    }

    /// Loads a file and returns whether loading succeeded.
    pub fn load(&mut self, path: impl Into<PathBuf>) -> bool {
        #[derive(Resource)]
        struct LoadSucceeded;

        let observer = self
            .app
            .world_mut()
            .add_observer(|_: On<Loaded>, mut commands: Commands| {
                commands.insert_resource(LoadSucceeded);
            })
            .id();

        self.app
            .world_mut()
            .trigger_load(LoadWorld::default_from_file(path.into()));
        self.app.update();

        self.app.world_mut().despawn(observer);
        self.app
            .world_mut()
            .remove_resource::<LoadSucceeded>()
            .is_some()
    }
}

/// A temporary file path that is unique per test.
pub fn temp_save_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("logics-test-{}-{name}.ron", std::process::id()))
}
