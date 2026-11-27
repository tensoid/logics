//! Clock model.

use std::time::Duration;

use bevy::prelude::*;

use crate::model::{
    devices::device::{Device, DeviceModelBundle},
    pin::{PinModel, PinModelCollection},
    position::Position,
};

#[derive(Component, Reflect, Clone)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct Clock {
    timer: Timer,
}

impl Device for Clock {
    fn create_bundle(position: Position) -> impl Bundle {
        ClockBundle::new(position, 0.2)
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

#[derive(Bundle, Clone)]
pub struct ClockBundle {
    clock: Clock,
    model_bundle: DeviceModelBundle,
    pin_model_collection: PinModelCollection,
}

impl ClockBundle {
    fn new(position: Position, timer_seconds: f32) -> Self {
        Self {
            clock: Clock::new(timer_seconds),
            model_bundle: DeviceModelBundle::new(position),
            pin_model_collection: PinModelCollection(vec![PinModel::new_output("Q".into())]),
        }
    }
}
