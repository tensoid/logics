//! Keyboard shortcuts.
//!
//! All shortcuts are listed in [`InputPlugin`]. A shortcut writes a message,
//! which is handled by the module that owns it.

use bevy::{
    input::{
        keyboard::{Key, KeyboardInput},
        ButtonState,
    },
    input_focus::InputFocus,
    prelude::*,
    text::EditableText,
};

use crate::{
    debug::debug_mode_state::ToggleDebugMode,
    interaction::{
        copy_paste::{CopySelection, PasteClipboard},
        selection::{DeleteSelected, RotateSelected, SelectAll},
    },
    io::{
        chips::{EditChip, SaveAsChip},
        LoadRequest, NewFile, SaveRequest,
    },
    sets::DesignerSet,
    simulation::{
        control::{StepSimulation, ToggleSimulation},
        timing::AnalyzeTiming,
    },
    ui::properties::EditProperties,
};

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Keymap>()
            .add_systems(Update, handle_keybindings.in_set(DesignerSet::Input));

        app.bind(KeyChord::key('d'), ToggleDebugMode)
            .bind(KeyChord::key(KeyCode::Delete), DeleteSelected)
            .bind(KeyChord::key('r'), RotateSelected)
            .bind(KeyChord::ctrl('c'), CopySelection)
            .bind(KeyChord::ctrl('v'), PasteClipboard)
            .bind(KeyChord::ctrl('s'), SaveRequest)
            .bind(KeyChord::ctrl_shift('s'), SaveAsChip)
            .bind(KeyChord::ctrl('e'), EditChip)
            .bind(KeyChord::key(KeyCode::F2), EditProperties)
            .bind(KeyChord::ctrl('l'), LoadRequest)
            .bind(KeyChord::ctrl('n'), NewFile)
            .bind(KeyChord::ctrl('a'), SelectAll)
            .bind(KeyChord::key(KeyCode::Space), ToggleSimulation)
            .bind(KeyChord::key('.'), StepSimulation)
            .bind(KeyChord::key('t'), AnalyzeTiming);
    }
}

/// The key of a [`KeyChord`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordKey {
    /// A key that types a character, matched by that character in the active keyboard layout,
    /// so e.g. `Ctrl+Z` is the key labeled Z on QWERTY, QWERTZ and AZERTY keyboards.
    Character(char),
    /// A key that does not type a character (e.g. Delete), matched by its position.
    Code(KeyCode),
}

impl From<char> for ChordKey {
    fn from(character: char) -> Self {
        Self::Character(character.to_ascii_lowercase())
    }
}

impl From<KeyCode> for ChordKey {
    fn from(code: KeyCode) -> Self {
        Self::Code(code)
    }
}

impl ChordKey {
    fn matches(self, input: &KeyboardInput) -> bool {
        match self {
            ChordKey::Character(character) => match &input.logical_key {
                // shift makes the character uppercase
                Key::Character(typed) => typed.to_lowercase() == character.to_string(),
                _ => false,
            },
            ChordKey::Code(code) => input.key_code == code,
        }
    }
}

/// A key together with the modifiers that have to be held.
/// Modifiers that are not part of the chord must not be held, so e.g. `R` does not trigger on `Ctrl+R`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyChord {
    pub key: ChordKey,
    /// Control, or Command on macOS.
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl KeyChord {
    pub fn key(key: impl Into<ChordKey>) -> Self {
        Self {
            key: key.into(),
            ctrl: false,
            shift: false,
            alt: false,
        }
    }

    pub fn ctrl(key: impl Into<ChordKey>) -> Self {
        Self {
            ctrl: true,
            ..Self::key(key)
        }
    }

    pub fn ctrl_shift(key: impl Into<ChordKey>) -> Self {
        Self {
            shift: true,
            ..Self::ctrl(key)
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
    mut key_presses: MessageReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    keymap: Res<Keymap>,
    focus: Option<Res<InputFocus>>,
    q_text_fields: Query<(), With<EditableText>>,
    mut commands: Commands,
) {
    // typing into a text field is not a shortcut, the presses are read (and dropped)
    // so they do not trigger shortcuts once the field is closed
    let typing = focus
        .and_then(|focus| focus.get())
        .is_some_and(|focused| q_text_fields.contains(focused));
    if typing {
        key_presses.clear();
        return;
    }

    // modifiers are matched by position, they are at the same place on every layout
    let ctrl = keys.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);

    let presses = key_presses
        .read()
        .filter(|input| input.state == ButtonState::Pressed && !input.repeat);

    for press in presses {
        for (chord, action) in keymap.bindings.iter() {
            if chord.key.matches(press)
                && chord.ctrl == ctrl
                && chord.shift == shift
                && chord.alt == alt
            {
                action(&mut commands);
            }
        }
    }
}
