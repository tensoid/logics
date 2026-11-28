//! Saving and loading circuits to files.

pub mod chips;
pub mod unsaved;

use std::{env::current_exe, path::PathBuf};

use bevy::{
    ecs::observer::ObservedBy, prelude::*, tasks::AsyncComputeTaskPool, window::PrimaryWindow,
};
use moonshine_save::prelude::*;
use rfd::AsyncFileDialog;

use crossbeam_channel::{bounded, Receiver, Sender};

use crate::{
    model::devices::custom_chip::EmbeddedChips,
    notification::{notify, Notification},
    sets::DesignerSet,
};

/// Opens a file dialog (unless a file is already open) and saves the circuit.
#[derive(Message, Clone)]
pub struct SaveRequest;

/// Opens a file dialog and loads the picked circuit.
#[derive(Message, Clone)]
pub struct LoadRequest;

/// Clears the circuit and closes the active save file.
#[derive(Message, Clone)]
pub struct NewFile;

/// The version of the save file format, stored in every save file.
///
/// Increase [`SaveFormat::CURRENT`] whenever the saved data changes in an incompatible way.
/// Older formats are not supported, existing save files have to be converted
/// to the current format when it changes.
#[derive(Resource, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
#[type_path = "logics"]
#[reflect(Resource)]
pub struct SaveFormat {
    pub version: u32,
}

impl SaveFormat {
    pub const CURRENT: Self = Self { version: 4 };
}

impl Default for SaveFormat {
    fn default() -> Self {
        Self::CURRENT
    }
}

pub struct IoPlugin;

impl Plugin for IoPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SaveRequest>()
            .add_message::<LoadRequest>()
            .add_message::<NewFile>()
            .add_message::<unsaved::FileSaved>()
            .add_message::<unsaved::FileCleared>()
            .init_resource::<unsaved::UnsavedChanges>()
            .init_resource::<unsaved::DiscardDialog>()
            .add_systems(First, unsaved::handle_discard_answer)
            .add_systems(
                Update,
                unsaved::handle_close_requested
                    .run_if(resource_exists::<Messages<bevy::window::WindowCloseRequested>>),
            );

        // pick save file
        let (stx, srx) = bounded::<SaveFilePick>(1);
        app.insert_resource(AsyncSender(stx));
        app.insert_resource(AsyncReceiver(srx));
        app.add_systems(First, handle_save_file_picked_result);
        app.add_systems(
            Update,
            handle_save_request.run_if(on_message::<SaveRequest>),
        );

        // pick load file
        let (ltx, lrx) = bounded::<LoadFilePick>(1);
        app.insert_resource(AsyncSender(ltx));
        app.insert_resource(AsyncReceiver(lrx));
        app.add_systems(First, handle_load_file_picked_result);
        app.add_systems(
            Update,
            handle_load_request.run_if(on_message::<LoadRequest>),
        );

        app.add_systems(
            Update,
            update_window_title.run_if(
                resource_changed::<ActiveSaveFile>
                    .or_else(resource_changed::<unsaved::UnsavedChanges>),
            ),
        );

        app.init_resource::<ActiveSaveFile>();

        app.register_type::<SaveFormat>()
            .init_resource::<SaveFormat>()
            .add_observer(save_on_default_event)
            .add_observer(load_on_default_event)
            .add_observer(check_loaded_save_format);
        app.add_systems(
            Update,
            new_file
                .run_if(on_message::<NewFile>)
                .in_set(DesignerSet::Edit),
        );
    }
}

#[derive(Resource, Default)]
pub struct ActiveSaveFile {
    pub path: Option<PathBuf>,
}

#[derive(Deref)]
struct SaveFilePick(pub PathBuf);
#[derive(Deref)]
struct LoadFilePick(pub PathBuf);

#[derive(Resource, Deref)]
struct AsyncReceiver<T>(Receiver<T>);

#[derive(Resource, Deref)]
struct AsyncSender<T>(Sender<T>);

/// Clears the circuit for a new file, after asking about unsaved changes.
pub fn new_file(world: &mut World) {
    if !unsaved::may_discard(world, unsaved::DiscardingAction::NewFile) {
        return;
    }

    let saved: Vec<Entity> = world
        .query_filtered::<Entity, With<Save>>()
        .iter(world)
        .collect();
    for entity in saved {
        // entities inside chips are despawned with their chip
        if let Ok(entity) = world.get_entity_mut(entity) {
            entity.despawn();
        }
    }
    world.resource_mut::<EmbeddedChips>().0.clear();
    world.resource_mut::<ActiveSaveFile>().path = None;
    world.write_message(unsaved::FileCleared);
}

fn handle_save_file_picked_result(
    receiver: Res<AsyncReceiver<SaveFilePick>>,
    mut active_save_file: ResMut<ActiveSaveFile>,
    mut commands: Commands,
) {
    for result in receiver.try_iter() {
        active_save_file.path = Some(result.clone());
        save_file(&mut commands, result.0);
    }
}

fn handle_load_file_picked_result(
    receiver: Res<AsyncReceiver<LoadFilePick>>,
    mut active_save_file: ResMut<ActiveSaveFile>,
    mut commands: Commands,
) {
    for result in receiver.try_iter() {
        active_save_file.path = Some(result.clone());
        commands.trigger_load(LoadWorld::default_from_file(result.0));
    }
}

fn handle_save_request(
    sender: Res<AsyncSender<SaveFilePick>>,
    active_save_file: Res<ActiveSaveFile>,
    mut commands: Commands,
) {
    if let Some(active_save_file_path) = active_save_file.path.clone() {
        save_file(&mut commands, active_save_file_path);
        return;
    }

    let sender = sender.clone();

    AsyncComputeTaskPool::get()
        .spawn(async move {
            let result = AsyncFileDialog::new()
                .add_filter("saves", &["ron"])
                .set_directory(get_saves_folder())
                .set_file_name("save.ron")
                .save_file()
                .await;

            if let Some(file_handle) = result {
                if let Err(error) = sender.send(SaveFilePick(file_handle.path().to_path_buf())) {
                    error!("Failed to pass the picked save file to the app: {error}");
                }
            }
        })
        .detach();
}

fn handle_load_request(world: &mut World) {
    if !unsaved::may_discard(world, unsaved::DiscardingAction::Load) {
        return;
    }
    let sender = world.resource::<AsyncSender<LoadFilePick>>().0.clone();

    AsyncComputeTaskPool::get()
        .spawn(async move {
            let result = AsyncFileDialog::new()
                .add_filter("saves", &["ron"])
                .set_directory(get_saves_folder())
                .pick_file()
                .await;

            if let Some(file_handle) = result {
                if let Err(error) = sender.send(LoadFilePick(file_handle.path().to_path_buf())) {
                    error!("Failed to pass the picked load file to the app: {error}");
                }
            }
        })
        .detach();
}

/// Saves the circuit into its save file. A file in the chip library also updates its chip.
fn save_file(commands: &mut Commands, path: PathBuf) {
    commands.trigger_save(save_world(path.clone()));
    commands.write_message(unsaved::FileSaved);
    let name = path
        .file_name()
        .map_or(String::new(), |name| name.to_string_lossy().into_owned());
    commands.queue(move |world: &mut World| {
        notify(world, Notification::info(format!("Saved {name}")));
        chips::update_chip_after_save(world, &path);
    });
}

/// Creates the save event for saving all models into the given file.
pub fn save_world(path: PathBuf) -> SaveWorld {
    SaveWorld::default_into_file(path)
        .include_resource::<SaveFormat>()
        .include_resource::<EmbeddedChips>()
        // ObservedBy references observer entities (e.g. of entity observers),
        // those are recreated at runtime and must not be saved.
        .exclude_component::<ObservedBy>()
}

/// Warns when a loaded file has a different format version and resets the version,
/// so saving writes the current format version again.
fn check_loaded_save_format(_: On<Loaded>, mut save_format: ResMut<SaveFormat>) {
    if *save_format != SaveFormat::CURRENT {
        warn!(
            "Loaded save file has format version {}, only version {} is supported",
            save_format.version,
            SaveFormat::CURRENT.version
        );
        *save_format = SaveFormat::CURRENT;
    }
}

fn get_saves_folder() -> PathBuf {
    project_folder("saves")
}

/// A folder of the project (e.g. "saves"), found the same way bevy finds the "assets" folder:
/// in the project root when started with `cargo run` (`CARGO_MANIFEST_DIR` is set),
/// otherwise next to the executable.
pub fn project_folder(name: &str) -> PathBuf {
    let base = std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .or_else(|| current_exe().ok()?.parent().map(PathBuf::from))
        .unwrap_or_default();

    base.join(name)
}

/// Shows the name of the save file, with `*` while it has unsaved changes.
fn update_window_title(
    active_save_file: Res<ActiveSaveFile>,
    unsaved: Res<unsaved::UnsavedChanges>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let name = match &active_save_file.path {
        Some(path) => path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string()),
        None => "New File".into(),
    };
    window.title = match unsaved.0 {
        true => format!("*{name}"),
        false => name,
    };
}
