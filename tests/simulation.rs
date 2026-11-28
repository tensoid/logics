//! Circuits built from real devices and wires, simulated tick by tick.

mod common;

use common::TestCircuit;
use logics::model::signal::Signal::{self, *};

/// Enough ticks for small circuits to settle.
const SETTLE: usize = 10;

/// ```text
/// switch A ──┐
///            gate ── display
/// switch B ──┘
/// ```
struct GateCircuit {
    circuit: TestCircuit,
    a: bevy::prelude::Entity,
    b: bevy::prelude::Entity,
    display: bevy::prelude::Entity,
}

impl GateCircuit {
    fn new(gate_id: &str) -> Self {
        let mut circuit = TestCircuit::new();
        let a = circuit.place("SWITCH", -200.0, 50.0);
        let b = circuit.place("SWITCH", -200.0, -50.0);
        let gate = circuit.place(gate_id, 0.0, 0.0);
        let display = circuit.place("DISPLAY", 200.0, 0.0);

        let (a_out, b_out) = (circuit.pin(a, "Q"), circuit.pin(b, "Q"));
        let (gate_a, gate_b, gate_q) = (
            circuit.pin(gate, "A"),
            circuit.pin(gate, "B"),
            circuit.pin(gate, "Q"),
        );
        let display_in = circuit.pin(display, "Q");
        circuit.wire(a_out, gate_a);
        circuit.wire(b_out, gate_b);
        circuit.wire(gate_q, display_in);

        Self {
            circuit,
            a,
            b,
            display,
        }
    }

    fn output(&mut self, a: Signal, b: Signal) -> Signal {
        self.circuit.set_switch(self.a, a);
        self.circuit.set_switch(self.b, b);
        self.circuit.tick(SETTLE);
        self.circuit.pin_signal(self.display, "Q")
    }
}

#[test]
fn gates_follow_their_truth_tables() {
    let truth_tables = [
        ("AND-2", [Low, Low, Low, High]),
        ("NAND-2", [High, High, High, Low]),
        ("OR-2", [Low, High, High, High]),
        ("XOR-2", [Low, High, High, Low]),
    ];

    for (gate, expected) in truth_tables {
        let mut circuit = GateCircuit::new(gate);
        let outputs = [
            circuit.output(Low, Low),
            circuit.output(Low, High),
            circuit.output(High, Low),
            circuit.output(High, High),
        ];
        assert_eq!(outputs, expected, "truth table of {gate}");
    }
}

#[test]
fn a_signal_passes_one_chip_per_tick() {
    // switch ── NOT ── NOT ── NOT ── NOT ── display
    const CHAIN: usize = 4;

    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let display = circuit.place("DISPLAY", 0.0, 0.0);

    let mut previous_output = circuit.pin(switch, "Q");
    for _ in 0..CHAIN {
        let not = circuit.place("NOT", 0.0, 0.0);
        let input = circuit.pin(not, "A");
        circuit.wire(previous_output, input);
        previous_output = circuit.pin(not, "Q");
    }
    let display_in = circuit.pin(display, "Q");
    circuit.wire(previous_output, display_in);

    circuit.tick(SETTLE);
    // an even number of NOT gates passes the signal on unchanged
    assert_eq!(circuit.signal(display_in), Low);

    circuit.set_switch(switch, High);
    // every gate takes one tick to compute its output, the last net takes one more
    circuit.tick(CHAIN);
    assert_eq!(circuit.signal(display_in), Low, "arrived too early");
    circuit.tick(1);
    assert_eq!(circuit.signal(display_in), High, "arrived too late");
}

#[test]
fn disagreeing_drivers_cause_a_conflict() {
    let mut circuit = TestCircuit::new();
    let a = circuit.place("SWITCH", 0.0, 0.0);
    let b = circuit.place("SWITCH", 0.0, 0.0);
    let display = circuit.place("DISPLAY", 0.0, 0.0);

    let (a_out, b_out, display_in) = (
        circuit.pin(a, "Q"),
        circuit.pin(b, "Q"),
        circuit.pin(display, "Q"),
    );
    let wire_a = circuit.wire(a_out, display_in);
    let wire_b = circuit.wire(b_out, display_in);

    circuit.set_switch(a, High);
    circuit.set_switch(b, High);
    circuit.tick(SETTLE);
    assert_eq!(circuit.signal(display_in), High);

    circuit.set_switch(b, Low);
    circuit.tick(SETTLE);
    assert_eq!(circuit.signal(display_in), Conflict);
    // the whole net is in conflict, including both wires
    assert_eq!(circuit.signal(wire_a), Conflict);
    assert_eq!(circuit.signal(wire_b), Conflict);
}

#[test]
fn an_input_without_a_driver_is_low() {
    let mut circuit = TestCircuit::new();
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let display = circuit.place("DISPLAY", 0.0, 0.0);
    let (switch_out, display_in) = (circuit.pin(switch, "Q"), circuit.pin(display, "Q"));
    let wire = circuit.wire(switch_out, display_in);

    circuit.set_switch(switch, High);
    circuit.tick(SETTLE);
    assert_eq!(circuit.signal(display_in), High);

    circuit.app.world_mut().despawn(wire);
    circuit.tick(SETTLE);
    assert_eq!(circuit.signal(display_in), Low);
}

/// The ticks at which `signal` changed, sampled for `ticks` ticks.
fn changes(
    circuit: &mut TestCircuit,
    pin: bevy::prelude::Entity,
    ticks: usize,
) -> Vec<(usize, Signal)> {
    let mut previous = circuit.signal(pin);
    let mut changes = Vec::new();
    for tick in 0..ticks {
        circuit.tick(1);
        let signal = circuit.signal(pin);
        if signal != previous {
            changes.push((tick, signal));
            previous = signal;
        }
    }
    changes
}

#[test]
fn the_clock_toggles_every_200_ms() {
    let mut circuit = TestCircuit::new();
    let clock = circuit.place("CLOCK", 0.0, 0.0);
    let output = circuit.pin(clock, "Q");

    let toggles = changes(&mut circuit, output, 120);

    // 0.2 s at 60 ticks per second, one tick of tolerance for rounding of the timestep
    for pair in toggles.windows(2) {
        let interval = pair[1].0 - pair[0].0;
        assert!(
            (11..=13).contains(&interval),
            "clock toggled after {interval} ticks"
        );
    }
    assert!(
        (9..=11).contains(&toggles.len()),
        "{} toggles in 2 s",
        toggles.len()
    );
}

#[test]
fn a_t_flip_flop_toggles_on_every_rising_clock_edge() {
    // clock ── T-FF.C, switch (high) ── T-FF.T
    let mut circuit = TestCircuit::new();
    let clock = circuit.place("CLOCK", 0.0, 0.0);
    let switch = circuit.place("SWITCH", 0.0, 0.0);
    let flip_flop = circuit.place("T-FF", 0.0, 0.0);

    let (clock_out, switch_out) = (circuit.pin(clock, "Q"), circuit.pin(switch, "Q"));
    let (c, t, q) = (
        circuit.pin(flip_flop, "C"),
        circuit.pin(flip_flop, "T"),
        circuit.pin(flip_flop, "Q"),
    );
    circuit.wire(clock_out, c);
    circuit.wire(switch_out, t);
    circuit.set_switch(switch, High);

    let mut rising_edges = Vec::new();
    let mut q_changes = Vec::new();
    let (mut previous_clock, mut previous_q) = (circuit.signal(c), circuit.signal(q));
    for tick in 0..150 {
        circuit.tick(1);
        let (clock_signal, q_signal) = (circuit.signal(c), circuit.signal(q));
        if previous_clock == Low && clock_signal == High {
            rising_edges.push(tick);
        }
        if q_signal != previous_q {
            q_changes.push(tick);
        }
        (previous_clock, previous_q) = (clock_signal, q_signal);
    }

    assert!(
        rising_edges.len() >= 5,
        "only {} clock edges",
        rising_edges.len()
    );
    // the flip-flop sees the edge on its input one tick later
    let expected: Vec<usize> = rising_edges
        .iter()
        .map(|tick| tick + 1)
        .filter(|&tick| tick < 150)
        .collect();
    assert_eq!(q_changes, expected);
}
