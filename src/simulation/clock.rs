//! Clock ticking.

use bevy::prelude::*;

use crate::model::{devices::clock::Clock, pin::PinModelCollection};

pub fn tick_clocks(mut q_clocks: Query<(&mut Clock, &mut PinModelCollection)>, time: Res<Time>) {
    for (mut clock, mut pin_model_collection) in q_clocks.iter_mut() {
        if clock.tick(time.delta()) {
            let current_signal = pin_model_collection["Q"].signal_state.get_signal().clone();
            pin_model_collection["Q"]
                .signal_state
                .set_signal(current_signal.negate());
        }
    }
}
