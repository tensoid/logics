//! Clock ticking.

use bevy::prelude::*;

use crate::simulation::control::SIMULATED_TICK;

use crate::model::{
    devices::clock::Clock,
    pin::{DevicePins, PinModel},
    signal::{SignalState, TrackedSignal},
};

/// Toggles the output of every clock when its timer finishes.
pub fn tick_clocks(
    q_clocks: &mut Query<(&mut Clock, &DevicePins)>,
    q_pins: &Query<&PinModel>,
    q_signals: &mut Query<&mut SignalState>,
) {
    for (mut clock, pins) in q_clocks.iter_mut() {
        // simulated time, so clocks follow the simulation speed
        if !clock.tick(SIMULATED_TICK) {
            continue;
        }

        let Some(output) = pins.find(q_pins, "Q") else {
            continue;
        };

        if let Ok(mut state) = q_signals.get_mut(output) {
            let current = state.get_signal();
            state.set_signal_tracked(current.negate());
        }
    }
}

/// The longest clock period, in ticks.
pub const MAX_CLOCK_PERIOD: u32 = 6000;

/// The period of a clock in ticks: it toggles every half period.
pub fn clock_period(clock: &Clock) -> u32 {
    let half = clock
        .half_period()
        .as_nanos()
        .div_ceil(SIMULATED_TICK.as_nanos());
    2 * half as u32
}

/// Sets the period of a clock in ticks. It has to be even, the output is high for one half
/// and low for the other.
pub fn set_clock_period(world: &mut World, device: Entity, period: u32) -> Result<(), String> {
    let clock = world
        .get::<Clock>(device)
        .ok_or("this device is no clock")?;
    if !(2..=MAX_CLOCK_PERIOD).contains(&period) || !period.is_multiple_of(2) {
        return Err(format!(
            "the period has to be an even number of ticks from 2 to {MAX_CLOCK_PERIOD}"
        ));
    }
    if clock_period(clock) != period {
        world
            .entity_mut(device)
            .insert(Clock::with_half_period(SIMULATED_TICK * (period / 2)));
    }
    Ok(())
}
