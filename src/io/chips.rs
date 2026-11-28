//! The chip library: custom chips, one save file each, in the `chips` folder.
//!
//! The library is loaded when the app starts. "Save as chip" saves the circuit into the folder
//! and makes it available as chip right away. A chip file is a normal save file: "edit chip"
//! opens it as the circuit, and saving it updates the chip, also the placed copies of it in
//! the open circuit. Circuits that are loaded later update their copies (see
//! [`update_outdated_chips`](crate::model::devices::custom_chip::update_outdated_chips)).

use std::path::{Path, PathBuf};

use bevy::{prelude::*, tasks::AsyncComputeTaskPool};
use crossbeam_channel::{bounded, Receiver, Sender};
use rfd::AsyncFileDialog;

use moonshine_save::prelude::*;

use crate::{
    io::{
        project_folder, save_world,
        unsaved::{may_discard, DiscardingAction},
        ActiveSaveFile,
    },
    model::{
        devices::custom_chip::{
            circuit_of, register_chip, update_placed_chips, ChipDefinition, ChipDefinitions,
            CustomChip, InsideChip,
        },
        editor::Selected,
    },
    notification::{notify, Notification},
};

/// Opens a file dialog in the chip library and saves the circuit as chip,
/// the file name is the name of the chip.
#[derive(Message, Clone)]
pub struct SaveAsChip;

/// Opens the circuit of the selected placed chip to edit it.
/// A chip that is not in the chip library (it came with a save file) is added to it.
#[derive(Message, Clone)]
pub struct EditChip;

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
            .add_message::<EditChip>()
            .add_systems(Update, edit_selected_chip.run_if(on_message::<EditChip>))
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
            let file = path.file_name().unwrap_or_default().to_string_lossy();
            notify(
                world,
                Notification::error(format!("Failed to load the chip {file}: {error}")),
            );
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
            notify(
                world,
                Notification::error(format!("The circuit is no chip: {error}")),
            );
        }
    }
}

/// Saves the circuit in `world` as chip file at `path` and makes the chip known.
pub fn save_as_chip(world: &mut World, path: &Path) -> Result<(), String> {
    update_chip_from_circuit(world, path)?;
    world.trigger_save(save_world(path.to_path_buf()));
    Ok(())
}

/// Makes the circuit in `world` the chip named after `path`, and updates its placed copies.
fn update_chip_from_circuit(world: &mut World, path: &Path) -> Result<(), String> {
    let name = chip_name(path).ok_or("the chip needs a name")?;
    let registry = world.resource::<AppTypeRegistry>().clone();
    let circuit = circuit_of(world);
    let definition =
        ChipDefinition::from_circuit(&name, &circuit, &registry).map_err(|e| e.to_string())?;
    register_chip(world, definition).map_err(|error| error.to_string())?;
    let updated = update_placed_chips(world, &name);
    let text = match updated {
        0 => format!("Saved the chip {name}"),
        count => format!("Saved the chip {name}, updated {count} placed"),
    };
    notify(world, Notification::info(text));
    Ok(())
}

fn is_in_chips_folder(path: &Path) -> bool {
    let canonical = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    path.parent()
        .is_some_and(|folder| canonical(folder) == canonical(&chips_folder()))
}

/// Updates the chip after its file in the chip library was saved.
pub fn update_chip_after_save(world: &mut World, path: &Path) {
    if !is_in_chips_folder(path) {
        return;
    }
    if let Err(error) = update_chip_from_circuit(world, path) {
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        let text = format!("{file} is in the chip library, but is no chip: {error}");
        notify(world, Notification::error(text));
    }
}

/// Opens the file of the selected chip as the circuit, see [`EditChip`].
fn edit_selected_chip(world: &mut World) {
    let selected: Vec<String> = world
        .query_filtered::<&CustomChip, (With<Selected>, Without<InsideChip>)>()
        .iter(world)
        .map(|chip| chip.name.clone())
        .collect();
    let [name] = selected.as_slice() else {
        notify(
            world,
            Notification::error("Select one placed chip to edit it"),
        );
        return;
    };
    let name = name.clone();
    if !may_discard(world, DiscardingAction::EditChip) {
        return;
    }

    let path = chips_folder().join(format!("{name}.ron"));
    if !path.exists() {
        let Some(definition) = world.resource::<ChipDefinitions>().get(&name) else {
            return;
        };
        let written = std::fs::create_dir_all(chips_folder())
            .and_then(|()| std::fs::write(&path, &definition.circuit));
        if let Err(error) = written {
            let text = format!("Failed to add the chip {name} to the chip library: {error}");
            notify(world, Notification::error(text));
            return;
        }
    }

    world.resource_mut::<ActiveSaveFile>().path = Some(path.clone());
    world.trigger_load(LoadWorld::default_from_file(path));
}
