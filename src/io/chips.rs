//! The chip library: custom chips, one save file each, in the `chips` folder.
//!
//! The library is loaded when the app starts. "Save as chip" saves the circuit into the folder
//! and makes it available as chip right away, a chip file is a normal save file that can be
//! opened and edited like any other circuit.

use std::path::{Path, PathBuf};

use bevy::{prelude::*, tasks::AsyncComputeTaskPool};
use crossbeam_channel::{bounded, Receiver, Sender};
use rfd::AsyncFileDialog;

use crate::{
    io::{project_folder, save_world},
    model::devices::custom_chip::{circuit_of, register_chip, ChipDefinition},
};

/// Opens a file dialog in the chip library and saves the circuit as chip,
/// the file name is the name of the chip.
#[derive(Message, Clone)]
pub struct SaveAsChip;

struct ChipFilePick(PathBuf);

#[derive(Resource)]
struct ChipFileSender(Sender<ChipFilePick>);

#[derive(Resource)]
struct ChipFileReceiver(Receiver<ChipFilePick>);

pub struct ChipLibraryPlugin;

impl Plugin for ChipLibraryPlugin {
    fn build(&self, app: &mut App) {
        let (sender, receiver) = bounded(1);
        app.add_message::<SaveAsChip>()
            .insert_resource(ChipFileSender(sender))
            .insert_resource(ChipFileReceiver(receiver))
            .add_systems(Startup, load_chip_library)
            .add_systems(First, handle_chip_file_picked)
            .add_systems(Update, pick_chip_file.run_if(on_message::<SaveAsChip>));
    }
}

pub fn chips_folder() -> PathBuf {
    project_folder("chips")
}

/// The name of the chip stored in a file: the file name without extension.
fn chip_name(path: &Path) -> Option<String> {
    let name = path.file_stem()?.to_string_lossy().trim().to_string();
    (!name.is_empty()).then_some(name)
}

/// Loads every chip in the chip library folder.
pub fn load_chip_library(world: &mut World) {
    let Ok(files) = std::fs::read_dir(chips_folder()) else {
        return;
    };
    let registry = world.resource::<AppTypeRegistry>().clone();

    let mut paths: Vec<PathBuf> = files
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "ron"))
        .collect();
    paths.sort();

    for path in paths {
        let Some(name) = chip_name(&path) else {
            continue;
        };
        let result = std::fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                ChipDefinition::from_save_file(&name, &text, &registry)
                    .map_err(|error| error.to_string())
            })
            .and_then(|definition| {
                register_chip(world, definition).map_err(|error| error.to_string())
            });
        if let Err(error) = result {
            error!("Failed to load the chip {}: {error}", path.display());
        }
    }
}

fn pick_chip_file(sender: Res<ChipFileSender>) {
    let sender = sender.0.clone();
    AsyncComputeTaskPool::get()
        .spawn(async move {
            let picked = AsyncFileDialog::new()
                .add_filter("chips", &["ron"])
                .set_directory(chips_folder())
                .set_file_name("chip.ron")
                .save_file()
                .await;
            if let Some(file) = picked {
                let _ = sender.send(ChipFilePick(file.path().to_path_buf()));
            }
        })
        .detach();
}

/// Turns the circuit into a chip named after the picked file and saves it there.
fn handle_chip_file_picked(world: &mut World) {
    let picks: Vec<ChipFilePick> = world.resource::<ChipFileReceiver>().0.try_iter().collect();
    for ChipFilePick(path) in picks {
        if let Err(error) = save_as_chip(world, &path) {
            error!("Failed to save the circuit as chip: {error}");
        }
    }
}

/// Saves the circuit in `world` as chip file at `path` and makes the chip known.
pub fn save_as_chip(world: &mut World, path: &Path) -> Result<(), String> {
    let name = chip_name(path).ok_or("the chip needs a name")?;
    let registry = world.resource::<AppTypeRegistry>().clone();
    let circuit = circuit_of(world);
    let definition =
        ChipDefinition::from_circuit(&name, &circuit, &registry).map_err(|e| e.to_string())?;
    register_chip(world, definition).map_err(|error| error.to_string())?;

    use moonshine_save::prelude::TriggerSave;
    world.trigger_save(save_world(path.to_path_buf()));
    info!("Saved the circuit as chip {name}");
    Ok(())
}
