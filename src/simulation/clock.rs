//! Clock ticking.

use bevy::prelude::*;

use crate::model::{
    devices::clock::Clock,
    pin::{DevicePins, PinModel},
    signal::{SignalState, TrackedSignal},
};

/// Toggles the output of every clock when its timer finishes.
pub fn tick_clocks(
    mut q_clocks: Query<(&mut Clock, &DevicePins)>,
    q_pins: Query<&PinModel>,
    mut q_signals: Query<&mut SignalState>,
    time: Res<Time>,
) {
    for (mut clock, pins) in q_clocks.iter_mut() {
        if !clock.tick(time.delta()) {
            continue;
        }

        let Some(output) = pins.find(&q_pins, "Q") else {
            continue;
        };

        if let Ok(mut state) = q_signals.get_mut(output) {
            let current = state.get_signal();
            state.set_signal_tracked(current.negate());
        }
    }
}
