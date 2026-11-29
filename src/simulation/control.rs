//! Running, pausing, stepping and the speed of the simulation.
//!
//! [`run_ticks`] runs simulation ticks, many in one go: they work on the [`Netlist`] directly,
//! not through a schedule, which would take much longer than the tick itself.
//! While the simulation runs, [`advance_simulation`] runs them at the selected speed,
//! a single step runs one directly.
//!
//! The simulation has its own clock ([`SimulationClock`]) instead of using bevy's
//! [`Time<Fixed>`], so the simulation speed does not change the rate of [`FixedUpdate`].

use std::time::Duration;

use bevy::{ecs::system::SystemState, platform::time::Instant, prelude::*};

use crate::{
    model::{
        devices::clock::Clock,
        pin::{DevicePins, PinModel},
        signal::SignalState,
    },
    simulation::{
        clock::tick_clocks,
        netlist::{read_external_drivers, rebuild_netlist, Netlist},
        step::{evaluate_chips, evaluate_memories, resolve_nets},
    },
};

/// Simulation ticks per second at a speed of 1×.
pub const BASE_TICKS_PER_SECOND: f64 = 60.0;

/// The simulated time that passes in one tick, used by time based devices like clocks.
/// It is independent of the simulation speed, so a clock always toggles after the same number
/// of ticks and runs faster or slower together with the rest of the circuit.
/// At a speed of 1× one tick also takes this long in real time.
/// (1/60 s rounded up to whole nanoseconds, so 12 ticks are at least 0.2 s.)
pub const SIMULATED_TICK: Duration = Duration::from_nanos(16_666_667);

/// At most this much real time is spent on ticks in one frame, so the app stays responsive.
/// When the ticks of a frame take longer, the simulation falls behind its speed instead of
/// slowing down the next frames even more.
pub const TICK_BUDGET: Duration = Duration::from_millis(10);

/// Ticks run in batches of this many between checks of the [`TICK_BUDGET`].
const TICK_BATCH: u64 = 50;

/// The selectable simulation speeds, as multiples of [`BASE_TICKS_PER_SECOND`].
/// The fastest, [`f64::INFINITY`], runs as many ticks as fit into the [`TICK_BUDGET`].
pub const SPEEDS: [f64; 14] = [
    0.1,
    0.25,
    0.5,
    1.0,
    2.0,
    4.0,
    10.0,
    25.0,
    50.0,
    100.0,
    250.0,
    500.0,
    1000.0,
    f64::INFINITY,
];
const DEFAULT_SPEED: usize = 3;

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

/// Runs as many ticks as fit into the time since the last frame at the current speed,
/// at most for the [`TICK_BUDGET`].
pub fn advance_simulation(world: &mut World) {
    let delta = world.resource::<Time>().delta();
    let control = world.resource::<SimulationControl>();
    let (paused, speed) = (control.paused, control.speed());

    let mut clock = world.resource_mut::<SimulationClock>();
    if paused || speed.is_infinite() {
        // resuming starts fresh instead of catching up
        clock.overstep = Duration::ZERO;
    }
    if paused {
        return;
    }
    let start = Instant::now();
    if speed.is_infinite() {
        // as fast as possible
        while start.elapsed() < TICK_BUDGET {
            run_ticks(world, TICK_BATCH);
        }
        return;
    }

    clock.overstep += delta.mul_f64(speed);
    let tick = SIMULATED_TICK.as_nanos();
    let mut due = (clock.overstep.as_nanos() / tick) as u64;
    clock.overstep -= Duration::from_nanos((due as u128 * tick) as u64);
    while due > 0 {
        let batch = due.min(TICK_BATCH);
        run_ticks(world, batch);
        due -= batch;
        if due > 0 && start.elapsed() >= TICK_BUDGET {
            // falls behind, the rest is dropped
            world.resource_mut::<SimulationClock>().overstep = Duration::ZERO;
            break;
        }
    }
}

/// Runs a single tick.
pub fn run_simulation_tick(world: &mut World) {
    run_ticks(world, 1);
}

/// The parts of the world a tick reads and writes besides the [`Netlist`].
type TickState = SystemState<(
    Query<'static, 'static, (&'static mut Clock, &'static DevicePins)>,
    Query<'static, 'static, &'static PinModel>,
    Query<'static, 'static, &'static mut SignalState>,
)>;

/// Runs `ticks` simulation ticks. Every tick
/// 1. clocks toggle their output (see [`tick_clocks`]),
/// 2. the outputs set from outside (switches, clocks, ...) are read into the netlist,
/// 3. chips and memories compute their outputs from their inputs,
/// 4. every net passes the signal of its drivers to its readers.
///
/// The netlist is rebuilt first if the circuit changed.
pub fn run_ticks(world: &mut World, ticks: u64) {
    if ticks == 0 {
        return;
    }
    if world.resource::<Netlist>().dirty {
        if let Err(error) = world.run_system_cached(rebuild_netlist) {
            error!("Could not build the netlist: {error}");
            return;
        }
    }
    let mut state: TickState = SystemState::new(world);
    world.resource_scope(|world, mut netlist: Mut<Netlist>| {
        let netlist = &mut *netlist;
        for _ in 0..ticks {
            let Ok((mut clocks, pins, mut signals)) = state.get_mut(world) else {
                return;
            };
            tick_clocks(&mut clocks, &pins, &mut signals);
            read_external_drivers(netlist, &signals);
            evaluate_chips(netlist);
            evaluate_memories(netlist);
            resolve_nets(netlist);
        }
    });
    state.apply(world);
    world.resource_mut::<SimulationControl>().ticks += ticks;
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
