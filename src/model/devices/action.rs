//! Actions of devices, performed by clicking the buttons on them
//! (toggling a switch, stepping a hex input).

use bevy::prelude::*;

use crate::model::{
    devices::{
        binary_io::{BinarySwitch, PushButton},
        bus::BusInput,
        hex::{hex_signals, hex_value, HexInput},
    },
    editor::{EditCommitted, HeldDown},
    pin::{DevicePins, PinModel},
    signal::{Signal, SignalState, TrackedSignal, Value},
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
    /// Holds a push button down.
    Press,
    /// Lets go of a push button.
    Release,
}

/// Performs an action on a device model. Every action that changes something is an edit,
/// except pressing and releasing a push button: it is only held while the mouse is down.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct PerformDeviceAction {
    pub entity: Entity,
    pub action: DeviceAction,
}

#[allow(clippy::type_complexity)]
pub fn perform_device_action(
    event: On<PerformDeviceAction>,
    q_devices: Query<(
        &DevicePins,
        Has<BinarySwitch>,
        Has<HexInput>,
        Has<PushButton>,
        Has<BusInput>,
    )>,
    q_widths: Query<&PinModel>,
    mut q_signals: Query<&mut SignalState>,
    mut edits: MessageWriter<EditCommitted>,
    mut commands: Commands,
) {
    let Ok((pins, is_switch, is_hex_input, is_button, is_bus_input)) = q_devices.get(event.entity)
    else {
        return;
    };

    // a bus input counts within its width
    if is_bus_input {
        let Some(&pin) = pins.first() else {
            return;
        };
        let width = q_widths.get(pin).map_or(1, |model| model.width as u32);
        let Ok(mut state) = q_signals.get_mut(pin) else {
            return;
        };
        let mask = if width >= 64 {
            u64::MAX
        } else {
            (1u64 << width) - 1
        };
        let value = state.get_value().bits;
        let next = match event.action {
            DeviceAction::Increment => value.wrapping_add(1),
            DeviceAction::Decrement => value.wrapping_sub(1),
            _ => return,
        } & mask;
        state.set_value_tracked(Value {
            bits: next,
            conflict: 0,
        });
        edits.write(EditCommitted);
        return;
    }

    if is_button {
        let (signal, held) = match event.action {
            DeviceAction::Press => (Signal::High, true),
            DeviceAction::Release => (Signal::Low, false),
            _ => return,
        };
        if let Some(mut state) = pins.first().and_then(|&pin| q_signals.get_mut(pin).ok()) {
            state.set_signal_tracked(signal);
        }
        match held {
            true => commands.entity(event.entity).insert(HeldDown),
            false => commands.entity(event.entity).remove::<HeldDown>(),
        };
        return;
    }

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
