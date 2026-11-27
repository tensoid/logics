use bevy::prelude::*;

#[derive(States, Debug, Hash, PartialEq, Eq, Clone, Default)]
pub enum DebugModeState {
    #[default]
    Off,
    On,
}

/// Toggles the [`DebugModeState`].
#[derive(Message, Clone)]
pub struct ToggleDebugMode;

pub fn toggle_debug_mode(
    debug_mode_state: Res<State<DebugModeState>>,
    mut debug_mode_next_state: ResMut<NextState<DebugModeState>>,
    mut toggle_debug_mode_ev: MessageReader<ToggleDebugMode>,
) {
    for _ in toggle_debug_mode_ev.read() {
        let next_state = match debug_mode_state.get() {
            DebugModeState::Off => DebugModeState::On,
            DebugModeState::On => DebugModeState::Off,
        };
        debug_mode_next_state.set(next_state);
    }
}
