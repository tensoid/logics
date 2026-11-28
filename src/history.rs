//! Undo and redo.
//!
//! The history stores a snapshot of all saved models after every edit (see [`EditCommitted`]).
//! Undo and redo restore a neighboring snapshot, the same way a save file is loaded.
//!
//! Snapshots keep this independent of the individual tools: a tool only has to write
//! [`EditCommitted`] when it changed the circuit. Restoring a snapshot creates new entities,
//! so the selection and any entity ids held outside the model are lost.
//!
//! The history also knows which state was saved last, it keeps [`UnsavedChanges`] up to date.

use std::collections::VecDeque;

use bevy::{
    ecs::observer::ObservedBy,
    prelude::*,
    world_serialization::{DynamicWorld, DynamicWorldBuilder},
};
use moonshine_save::prelude::{Loaded, Save};

use crate::{
    assets::AppState,
    input::{BindKey, KeyChord},
    interaction::tool::ToolState,
    io::unsaved::{FileCleared, FileSaved, UnsavedChanges},
    model::editor::EditCommitted,
};

/// How many edits can be undone.
pub const MAX_UNDO_STEPS: usize = 100;

/// Undoes the last edit.
#[derive(Message, Clone)]
pub struct Undo;

/// Redoes the last undone edit.
#[derive(Message, Clone)]
pub struct Redo;

pub struct HistoryPlugin;

impl Plugin for HistoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UndoHistory>()
            .add_message::<Undo>()
            .add_message::<Redo>()
            // read by the history, registering them again is a no-op
            .add_message::<EditCommitted>()
            .add_message::<FileSaved>()
            .add_message::<FileCleared>()
            .bind(KeyChord::ctrl('z'), Undo)
            .bind(KeyChord::ctrl_shift('z'), Redo)
            .bind(KeyChord::ctrl('y'), Redo)
            .add_systems(OnEnter(AppState::Ready), reset_history)
            // restore at the start of the frame, so views are rebuilt in the same frame
            .add_systems(First, handle_undo_redo)
            // record after all changes of the frame are applied
            .add_systems(
                Last,
                (record_edits, reset_history_on_new_file, mark_saved).chain(),
            )
            .add_observer(reset_history_on_load);
    }
}

/// Snapshots of the circuit, the snapshot at `current` is the current state.
#[derive(Resource, Default)]
pub struct UndoHistory {
    snapshots: VecDeque<DynamicWorld>,
    current: usize,
    /// The snapshot that was saved or loaded last, `None` if it is not in the history anymore.
    saved: Option<usize>,
}

impl UndoHistory {
    pub fn can_undo(&self) -> bool {
        self.current > 0
    }

    pub fn can_redo(&self) -> bool {
        self.current + 1 < self.snapshots.len()
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.saved != Some(self.current)
    }
}

/// Sets [`UnsavedChanges`] from the history (only if it changed, the window title follows it).
fn update_unsaved_changes(world: &mut World) {
    let unsaved = world.resource::<UndoHistory>().has_unsaved_changes();
    if let Some(mut changes) = world.get_resource_mut::<UnsavedChanges>() {
        if changes.0 != unsaved {
            changes.0 = unsaved;
        }
    }
}

/// Takes a snapshot of all saved models.
pub fn snapshot(world: &World) -> DynamicWorld {
    let mut q_saved = world.try_query_filtered::<Entity, With<Save>>().unwrap();
    let saved: Vec<Entity> = q_saved.iter(world).collect();

    let type_registry = world.resource::<AppTypeRegistry>().read();
    DynamicWorldBuilder::from_world(world, &type_registry)
        .deny_all_resources()
        // observers are recreated when models are spawned
        .deny_component::<ObservedBy>()
        .extract_entities(saved.into_iter())
        .build()
}

/// Replaces all saved models with the ones in the snapshot.
fn restore(world: &mut World, snapshot: &DynamicWorld) {
    let saved: Vec<Entity> = world
        .query_filtered::<Entity, With<Save>>()
        .iter(world)
        .collect();
    for entity in saved {
        // try, because pins and segments are despawned together with their device or endpoint
        let _ = world.try_despawn(entity);
    }

    if let Err(error) = snapshot.write_to_world(world, &mut default()) {
        error!("Failed to restore the circuit: {error}");
    }
}

/// Forgets all edits, the current circuit becomes the only state.
pub fn reset(world: &mut World) {
    let snapshot = snapshot(world);
    let mut history = world.resource_mut::<UndoHistory>();
    history.snapshots = VecDeque::from([snapshot]);
    history.current = 0;
    history.saved = Some(0);
    update_unsaved_changes(world);
}

/// Records the current circuit as a new state after the current one,
/// edits that were undone before can not be redone anymore.
pub fn record(world: &mut World) {
    let snapshot = snapshot(world);
    let mut history = world.resource_mut::<UndoHistory>();
    let current = history.current;
    history.snapshots.truncate(current + 1);
    history.snapshots.push_back(snapshot);
    // the saved state was undone and is overwritten now
    if history.saved.is_some_and(|saved| saved > current) {
        history.saved = None;
    }

    if history.snapshots.len() > MAX_UNDO_STEPS + 1 {
        history.snapshots.pop_front();
        history.saved = history.saved.and_then(|saved| saved.checked_sub(1));
    }
    history.current = history.snapshots.len() - 1;
    update_unsaved_changes(world);
}

/// Restores the state before the current one. Returns `false` if there is nothing to undo.
pub fn undo(world: &mut World) -> bool {
    step(world, -1)
}

/// Restores the state after the current one. Returns `false` if there is nothing to redo.
pub fn redo(world: &mut World) -> bool {
    step(world, 1)
}

fn step(world: &mut World, direction: isize) -> bool {
    let stepped = world.resource_scope(|world, mut history: Mut<UndoHistory>| {
        let Some(target) = history
            .current
            .checked_add_signed(direction)
            .filter(|&target| target < history.snapshots.len())
        else {
            return false;
        };

        restore(world, &history.snapshots[target]);
        history.current = target;
        true
    });
    update_unsaved_changes(world);
    stepped
}

fn reset_history(mut commands: Commands) {
    commands.queue(reset);
}

fn reset_history_on_load(_: On<Loaded>, mut commands: Commands) {
    commands.queue(reset);
}

fn reset_history_on_new_file(mut cleared: MessageReader<FileCleared>, mut commands: Commands) {
    if cleared.read().count() > 0 {
        commands.queue(reset);
    }
}

/// The current state was saved.
fn mark_saved(mut saves: MessageReader<FileSaved>, mut commands: Commands) {
    if saves.read().count() > 0 {
        commands.queue(|world: &mut World| {
            let mut history = world.resource_mut::<UndoHistory>();
            history.saved = Some(history.current);
            update_unsaved_changes(world);
        });
    }
}

fn record_edits(mut edits: MessageReader<EditCommitted>, mut commands: Commands) {
    // several edits in one frame are one undo step
    if edits.read().count() > 0 {
        commands.queue(record);
    }
}

/// Undo and redo only while no tool is active, a tool may hold entities of the current state.
fn handle_undo_redo(
    mut undos: MessageReader<Undo>,
    mut redos: MessageReader<Redo>,
    tool: Option<Res<State<ToolState>>>,
    mut commands: Commands,
) {
    let (undo_count, redo_count) = (undos.read().count(), redos.read().count());
    let idle = tool.is_none_or(|tool| *tool.get() == ToolState::Idle);
    if !idle {
        return;
    }

    for _ in 0..undo_count {
        commands.queue(|world: &mut World| {
            undo(world);
        });
    }
    for _ in 0..redo_count {
        commands.queue(|world: &mut World| {
            redo(world);
        });
    }
}
