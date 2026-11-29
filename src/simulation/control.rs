//! Running, pausing, stepping and the speed of the simulation.
//!
//! One simulation tick is the [`SimulationTick`] schedule. While the simulation runs,
//! [`advance_simulation`] runs it at the selected speed, a single step runs it directly.
//!
//! The simulation has its own clock ([`SimulationClock`]) instead of using bevy's
//! [`Time<Fixed>`], so the simulation speed does not change the rate of [`FixedUpdate`].

use std::time::Duration;

use bevy::{ecs::schedule::ScheduleLabel, prelude::*};

/// Simulation ticks per second at a speed of 1×.
pub const BASE_TICKS_PER_SECOND: f64 = 60.0;

/// The simulated time that passes in one tick, used by time based devices like clocks.
/// It is independent of the simulation speed, so a clock always toggles after the same number
/// of ticks and runs faster or slower together with the rest of the circuit.
/// At a speed of 1× one tick also takes this long in real time.
/// (1/60 s rounded up to whole nanoseconds, so 12 ticks are at least 0.2 s.)
pub const SIMULATED_TICK: Duration = Duration::from_nanos(16_666_667);

/// At most this many ticks run in one frame. After a long frame the simulation falls behind
/// instead of running a burst of ticks that slows down the next frames even more.
pub const MAX_TICKS_PER_FRAME: u32 = 200;

/// The selectable simulation speeds, as multiples of [`BASE_TICKS_PER_SECOND`].
pub const SPEEDS: [f64; 10] = [0.1, 0.25, 0.5, 1.0, 2.0, 4.0, 10.0, 25.0, 50.0, 100.0];
const DEFAULT_SPEED: usize = 3;

/// One step of the simulation.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SimulationTick;

/// Pauses a running simulation or resumes a paused one.
#[derive(Message, Clone)]
pub struct ToggleSimulation;

/// Runs a single tick, pauses the simulation if it is running.
#[derive(Message, Clone)]
pub struct StepSimulation;

/// Selects the next faster or slower speed.
#[derive(Message, Clone)]
pub struct ChangeSimulationSpeed {
    pub faster: bool,
}

#[derive(Resource, Debug)]
pub struct SimulationControl {
    pub paused: bool,
    speed: usize,
    /// Ticks since the app started.
    pub ticks: u64,
}

impl Default for SimulationControl {
    fn default() -> Self {
        Self {
            paused: false,
            speed: DEFAULT_SPEED,
            ticks: 0,
        }
    }
}

impl SimulationControl {
    /// The speed as multiple of [`BASE_TICKS_PER_SECOND`].
    pub fn speed(&self) -> f64 {
        SPEEDS[self.speed]
    }

    pub fn ticks_per_second(&self) -> f64 {
        BASE_TICKS_PER_SECOND * self.speed()
    }

    pub fn is_slowest(&self) -> bool {
        self.speed == 0
    }

    pub fn is_fastest(&self) -> bool {
        self.speed == SPEEDS.len() - 1
    }
}

/// Real time that has not been simulated yet, scaled by the simulation speed.
#[derive(Resource, Default, Debug)]
pub struct SimulationClock {
    overstep: Duration,
}

/// Runs as many ticks as fit into the time since the last frame at the current speed.
pub fn advance_simulation(world: &mut World) {
    let delta = world.resource::<Time>().delta();
    let control = world.resource::<SimulationControl>();
    let (paused, speed) = (control.paused, control.speed());

    let mut clock = world.resource_mut::<SimulationClock>();
    if paused {
        // resuming starts fresh instead of catching up
        clock.overstep = Duration::ZERO;
        return;
    }
    clock.overstep += delta.mul_f64(speed);

    let mut ticks = 0;
    while world.resource::<SimulationClock>().overstep >= SIMULATED_TICK {
        if ticks == MAX_TICKS_PER_FRAME {
            world.resource_mut::<SimulationClock>().overstep = Duration::ZERO;
            break;
        }
        world.resource_mut::<SimulationClock>().overstep -= SIMULATED_TICK;
        run_simulation_tick(world);
        ticks += 1;
    }
}

pub fn run_simulation_tick(world: &mut World) {
    world.run_schedule(SimulationTick);
}

pub fn count_tick(mut control: ResMut<SimulationControl>) {
    control.ticks += 1;
}

pub fn handle_simulation_controls(
    mut toggles: MessageReader<ToggleSimulation>,
    mut steps: MessageReader<StepSimulation>,
    mut speed_changes: MessageReader<ChangeSimulationSpeed>,
    mut control: ResMut<SimulationControl>,
    mut commands: Commands,
) {
    for _ in toggles.read() {
        control.paused = !control.paused;
    }

    for _ in steps.read() {
        control.paused = true;
        commands.queue(run_simulation_tick);
    }

    for change in speed_changes.read() {
        control.speed = match change.faster {
            true => (control.speed + 1).min(SPEEDS.len() - 1),
            false => control.speed.saturating_sub(1),
        };
    }
}
