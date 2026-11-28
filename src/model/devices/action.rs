//! Actions of devices, performed by clicking the buttons on them
//! (toggling a switch, stepping a hex input).

use bevy::prelude::*;

use crate::model::{
    devices::{
        binary_io::BinarySwitch,
        hex::{hex_signals, hex_value, HexInput},
    },
    editor::EditCommitted,
    pin::DevicePins,
    signal::{SignalState, TrackedSignal},
};

/// What a button on a device does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceAction {
    /// Toggles a binary switch.
    Toggle,
    /// Counts a hex input up, from F back to 0.
    Increment,
    /// Counts a hex input down, from 0 to F.
    Decrement,
}

/// Performs an action on a device model, every action that changes something is an edit.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct PerformDeviceAction {
    pub entity: Entity,
    pub action: DeviceAction,
}

pub fn perform_device_action(
    event: On<PerformDeviceAction>,
    q_devices: Query<(&DevicePins, Has<BinarySwitch>, Has<HexInput>)>,
    mut q_signals: Query<&mut SignalState>,
    mut edits: MessageWriter<EditCommitted>,
) {
    let Ok((pins, is_switch, is_hex_input)) = q_devices.get(event.entity) else {
        return;
    };

    let signals: Vec<_> = match (event.action, is_switch, is_hex_input) {
        (DeviceAction::Toggle, true, _) => {
            let Some(current) = pins.first().and_then(|&pin| q_signals.get(pin).ok()) else {
                return;
            };
            vec![current.get_signal().negate()]
        }
        (DeviceAction::Increment | DeviceAction::Decrement, _, true) => {
            let value = hex_value(
                pins.iter()
                    .filter_map(|pin| q_signals.get(pin).ok().map(|state| state.get_signal())),
            )
            .unwrap_or(0);
            let value = match event.action {
                DeviceAction::Increment => value.wrapping_add(1),
                _ => value.wrapping_sub(1),
            } & 0xF;
            hex_signals(value).to_vec()
        }
        _ => return,
    };

    for (pin, signal) in pins.iter().zip(signals) {
        if let Ok(mut state) = q_signals.get_mut(pin) {
            state.set_signal_tracked(signal);
        }
    }
    edits.write(EditCommitted);
}
