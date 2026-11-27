use bevy::prelude::*;

use crate::{
    debug::debug_mode_state::ToggleDebugMode,
    interaction::{
        copy_paste::{CopySelection, PasteClipboard},
        selection::{DeleteSelected, RotateSelected, SelectAll},
    },
    io::{LoadRequest, NewFile, SaveRequest},
    sets::DesignerSet,
};

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.register_keybinding(vec![KeyCode::KeyD], ToggleDebugMode)
            .register_keybinding(vec![KeyCode::Delete], DeleteSelected)
            .register_keybinding(vec![KeyCode::KeyR], RotateSelected)
            .register_keybinding(vec![KeyCode::ControlLeft, KeyCode::KeyC], CopySelection)
            .register_keybinding(vec![KeyCode::ControlLeft, KeyCode::KeyV], PasteClipboard)
            .register_keybinding(vec![KeyCode::ControlLeft, KeyCode::KeyS], SaveRequest)
            .register_keybinding(vec![KeyCode::ControlLeft, KeyCode::KeyL], LoadRequest)
            .register_keybinding(vec![KeyCode::ControlLeft, KeyCode::KeyN], NewFile)
            .register_keybinding(vec![KeyCode::ControlLeft, KeyCode::KeyA], SelectAll);
    }
}

pub trait RegisterKeybinding {
    fn register_keybinding<E: Message + Clone>(
        &mut self,
        keybinding: Vec<KeyCode>,
        event: E,
    ) -> &mut Self;
}

impl RegisterKeybinding for App {
    fn register_keybinding<E: Message + Clone>(
        &mut self,
        keybinding: Vec<KeyCode>,
        event: E,
    ) -> &mut Self {
        // The message is usually registered by the plugin that handles it.
        // Registering it here as well is a no-op in that case, but keeps the keybinding
        // working when that plugin is not added (e.g. the debug plugin in release builds).
        self.add_message::<E>().add_systems(
            Update,
            (move |input: Res<ButtonInput<KeyCode>>, event_writer: MessageWriter<E>| {
                handle_keybinding(keybinding.clone(), event_writer, input, event.clone());
            })
            .in_set(DesignerSet::Input),
        );

        self
    }
}

fn handle_keybinding<E: Message>(
    keybinding: Vec<KeyCode>,
    mut event_writer: MessageWriter<E>,
    input: Res<ButtonInput<KeyCode>>,
    event: E,
) {
    if !keybinding.iter().all(|key| input.pressed(*key)) {
        return;
    }

    if !keybinding.iter().any(|key| input.just_pressed(*key)) {
        return;
    }

    event_writer.write(event);
}
