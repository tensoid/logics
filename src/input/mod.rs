//! Keyboard shortcuts.
//!
//! All shortcuts are listed in [`InputPlugin`]. A shortcut writes a message,
//! which is handled by the module that owns it.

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
        app.init_resource::<Keymap>()
            .add_systems(Update, handle_keybindings.in_set(DesignerSet::Input));

        app.bind(KeyChord::key(KeyCode::KeyD), ToggleDebugMode)
            .bind(KeyChord::key(KeyCode::Delete), DeleteSelected)
            .bind(KeyChord::key(KeyCode::KeyR), RotateSelected)
            .bind(KeyChord::ctrl(KeyCode::KeyC), CopySelection)
            .bind(KeyChord::ctrl(KeyCode::KeyV), PasteClipboard)
            .bind(KeyChord::ctrl(KeyCode::KeyS), SaveRequest)
            .bind(KeyChord::ctrl(KeyCode::KeyL), LoadRequest)
            .bind(KeyChord::ctrl(KeyCode::KeyN), NewFile)
            .bind(KeyChord::ctrl(KeyCode::KeyA), SelectAll);
    }
}

/// A key together with the modifiers that have to be held.
/// Modifiers that are not part of the chord must not be held, so e.g. `R` does not trigger on `Ctrl+R`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyChord {
    pub key: KeyCode,
    /// Control, or Command on macOS.
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl KeyChord {
    pub const fn key(key: KeyCode) -> Self {
        Self {
            key,
            ctrl: false,
            shift: false,
            alt: false,
        }
    }

    pub const fn ctrl(key: KeyCode) -> Self {
        Self {
            ctrl: true,
            ..Self::key(key)
        }
    }
}

type KeyAction = Box<dyn Fn(&mut Commands) + Send + Sync>;

/// All keybindings.
#[derive(Resource, Default)]
pub struct Keymap {
    bindings: Vec<(KeyChord, KeyAction)>,
}

pub trait BindKey {
    /// Writes `message` when `chord` is pressed.
    fn bind<M: Message + Clone>(&mut self, chord: KeyChord, message: M) -> &mut Self;
}

impl BindKey for App {
    fn bind<M: Message + Clone>(&mut self, chord: KeyChord, message: M) -> &mut Self {
        // The message is usually registered by the plugin that handles it.
        // Registering it here as well is a no-op in that case, but keeps the keybinding
        // working when that plugin is not added (e.g. the debug plugin in release builds).
        self.add_message::<M>();

        let mut keymap = self.world_mut().get_resource_or_init::<Keymap>();
        assert!(
            keymap.bindings.iter().all(|(bound, _)| *bound != chord),
            "{chord:?} is bound twice"
        );
        keymap.bindings.push((
            chord,
            Box::new(move |commands| {
                commands.write_message(message.clone());
            }),
        ));

        self
    }
}

fn handle_keybindings(
    keys: Res<ButtonInput<KeyCode>>,
    keymap: Res<Keymap>,
    mut commands: Commands,
) {
    let ctrl = keys.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);

    for (chord, action) in keymap.bindings.iter() {
        if keys.just_pressed(chord.key)
            && chord.ctrl == ctrl
            && chord.shift == shift
            && chord.alt == alt
        {
            action(&mut commands);
        }
    }
}
