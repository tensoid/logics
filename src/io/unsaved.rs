//! Unsaved changes: actions that replace the circuit ask before they discard them.
//!
//! [`UnsavedChanges`] is kept up to date by the history (see [`crate::history`]): the circuit
//! has unsaved changes when it is not at the state that was saved or loaded last.
//! Undoing back to that state makes it saved again.

use bevy::{prelude::*, tasks::AsyncComputeTaskPool, window::WindowCloseRequested};
use crossbeam_channel::{bounded, Receiver, Sender};
use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};

use crate::io::{chips::EditChip, ActiveSaveFile, LoadRequest, NewFile};

/// Whether the circuit has changes that are not saved.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub struct UnsavedChanges(pub bool);

/// Written after the circuit was saved into its save file.
#[derive(Message, Clone)]
pub struct FileSaved;

/// Written after the circuit was cleared for a new file.
#[derive(Message, Clone)]
pub struct FileCleared;

/// An action that replaces the circuit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscardingAction {
    NewFile,
    Load,
    EditChip,
    Exit,
}

/// The dialog asking whether unsaved changes may be discarded.
#[derive(Resource)]
pub struct DiscardDialog {
    sender: Sender<(DiscardingAction, bool)>,
    receiver: Receiver<(DiscardingAction, bool)>,
    open: bool,
}

impl Default for DiscardDialog {
    fn default() -> Self {
        let (sender, receiver) = bounded(1);
        Self {
            sender,
            receiver,
            open: false,
        }
    }
}

/// Whether `action` may replace the circuit now. If there are unsaved changes, a dialog asks
/// first and the action is repeated if the user agrees to discard them.
pub fn may_discard(world: &mut World, action: DiscardingAction) -> bool {
    if !world
        .get_resource::<UnsavedChanges>()
        .is_some_and(|unsaved| unsaved.0)
    {
        return true;
    }

    let file = world
        .resource::<ActiveSaveFile>()
        .path
        .as_ref()
        .and_then(|path| path.file_name())
        .map_or("the new file".to_string(), |name| {
            name.to_string_lossy().into_owned()
        });
    let mut dialog = world.resource_mut::<DiscardDialog>();
    if dialog.open {
        return false;
    }
    dialog.open = true;

    let sender = dialog.sender.clone();
    AsyncComputeTaskPool::get()
        .spawn(async move {
            let answer = AsyncMessageDialog::new()
                .set_level(MessageLevel::Warning)
                .set_title("Unsaved changes")
                .set_description(format!("{file} has unsaved changes. Discard them?"))
                .set_buttons(MessageButtons::YesNo)
                .show()
                .await;
            let _ = sender.send((action, answer == MessageDialogResult::Yes));
        })
        .detach();
    false
}

/// Repeats the action the user agreed to discard the unsaved changes for.
pub fn handle_discard_answer(world: &mut World) {
    let answers: Vec<(DiscardingAction, bool)> = world
        .resource::<DiscardDialog>()
        .receiver
        .try_iter()
        .collect();
    for (action, discard) in answers {
        world.resource_mut::<DiscardDialog>().open = false;
        if !discard {
            continue;
        }
        world.resource_mut::<UnsavedChanges>().0 = false;
        match action {
            DiscardingAction::NewFile => {
                world.write_message(NewFile);
            }
            DiscardingAction::Load => {
                world.write_message(LoadRequest);
            }
            DiscardingAction::EditChip => {
                world.write_message(EditChip);
            }
            DiscardingAction::Exit => {
                world.write_message(AppExit::Success);
            }
        }
    }
}

/// Closing the window exits, after asking about unsaved changes.
/// (The window plugin must not close windows by itself.)
pub fn handle_close_requested(world: &mut World) {
    let requested = world
        .resource_mut::<Messages<WindowCloseRequested>>()
        .drain()
        .count()
        > 0;
    if requested && may_discard(world, DiscardingAction::Exit) {
        world.write_message(AppExit::Success);
    }
}
