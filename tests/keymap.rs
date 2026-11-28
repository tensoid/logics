//! Keyboard shortcuts with different keyboard layouts.

use bevy::{
    input::{
        keyboard::{Key, KeyboardInput},
        ButtonState, InputPlugin as BevyInputPlugin,
    },
    prelude::*,
};
use logics::{
    history::{HistoryPlugin, Redo, Undo},
    input::InputPlugin,
    interaction::selection::RotateSelected,
};

/// How often each message was written.
#[derive(Resource, Default, Debug, PartialEq)]
struct Written {
    undo: usize,
    redo: usize,
    rotate: usize,
}

fn count_messages(
    mut undo: MessageReader<Undo>,
    mut redo: MessageReader<Redo>,
    mut rotate: MessageReader<RotateSelected>,
    mut written: ResMut<Written>,
) {
    written.undo += undo.read().count();
    written.redo += redo.read().count();
    written.rotate += rotate.read().count();
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, BevyInputPlugin, InputPlugin, HistoryPlugin))
        .init_resource::<Written>()
        .add_systems(Last, count_messages);
    app.update();
    app
}

fn input(key_code: KeyCode, logical_key: Key, state: ButtonState) -> KeyboardInput {
    KeyboardInput {
        key_code,
        logical_key,
        state,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    }
}

/// Presses the given keys (physical position, typed text) at once, then releases them.
fn press(app: &mut App, keys: &[(KeyCode, Key)]) -> Written {
    app.insert_resource(Written::default());
    for (code, key) in keys {
        app.world_mut()
            .write_message(input(*code, key.clone(), ButtonState::Pressed));
    }
    app.update();
    for (code, key) in keys {
        app.world_mut()
            .write_message(input(*code, key.clone(), ButtonState::Released));
    }
    app.update();
    app.world_mut().remove_resource::<Written>().unwrap()
}

fn character(c: &str) -> Key {
    Key::Character(c.into())
}

const CTRL: (KeyCode, Key) = (KeyCode::ControlLeft, Key::Control);
const SHIFT: (KeyCode, Key) = (KeyCode::ShiftLeft, Key::Shift);

#[test]
fn shortcuts_follow_the_keyboard_layout() {
    let mut app = app();

    // QWERTY: the key labeled Z is at the Z position
    let undo = press(&mut app, &[CTRL, (KeyCode::KeyZ, character("z"))]);
    assert_eq!((undo.undo, undo.redo), (1, 0), "QWERTY ctrl+z");

    // QWERTZ: the key labeled Z is at the Y position and the other way around
    let undo = press(&mut app, &[CTRL, (KeyCode::KeyY, character("z"))]);
    assert_eq!((undo.undo, undo.redo), (1, 0), "QWERTZ ctrl+z");
    let redo = press(&mut app, &[CTRL, (KeyCode::KeyZ, character("y"))]);
    assert_eq!((redo.undo, redo.redo), (0, 1), "QWERTZ ctrl+y");

    // shift types an uppercase character
    let redo = press(&mut app, &[CTRL, SHIFT, (KeyCode::KeyY, character("Z"))]);
    assert_eq!((redo.undo, redo.redo), (0, 1), "QWERTZ ctrl+shift+z");
}

#[test]
fn modifiers_have_to_match_exactly() {
    let mut app = app();

    let rotate = press(&mut app, &[(KeyCode::KeyR, character("r"))]);
    assert_eq!(rotate.rotate, 1, "r rotates");

    let nothing = press(&mut app, &[CTRL, (KeyCode::KeyR, character("r"))]);
    assert_eq!(nothing, Written::default(), "ctrl+r is not bound");
}

#[test]
fn held_keys_do_not_repeat_shortcuts() {
    let mut app = app();
    app.world_mut()
        .write_message(input(KeyCode::KeyR, character("r"), ButtonState::Pressed));
    app.world_mut().write_message(KeyboardInput {
        repeat: true,
        ..input(KeyCode::KeyR, character("r"), ButtonState::Pressed)
    });
    app.update();
    app.update();

    assert_eq!(app.world().resource::<Written>().rotate, 1);
}
