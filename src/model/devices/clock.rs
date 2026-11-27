//! Clock model.

use std::time::Duration;

use bevy::prelude::*;

use crate::model::{
    devices::device::{Device, DeviceModel},
    pin::{DevicePins, PinModel},
    position::Position,
};

#[derive(Component, Reflect, Clone)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct Clock {
    timer: Timer,
}

impl Device for Clock {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            Clock::new(0.2),
            position,
            related!(DevicePins[PinModel::output("Q")]),
        )
    }

    fn device_id() -> &'static str {
        "CLOCK"
    }
}

impl Clock {
    pub fn new(seconds: f32) -> Self {
        Self {
            timer: Timer::from_seconds(seconds, TimerMode::Repeating),
        }
    }

    /// Advances the clock, returns `true` when its output should toggle.
    pub fn tick(&mut self, delta: Duration) -> bool {
        self.timer.tick(delta);
        self.timer.is_finished()
    }
}
