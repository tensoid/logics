//! Timing analysis: the critical path and the shortest clock period.

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::{
    builder::{
        blocks::{alu_chip, cpu, instructions::*},
        BuiltCircuit, CircuitBuilder,
    },
    model::{
        devices::clock::Clock,
        signal::{Signal, SignalState},
    },
    simulation::{
        control::SIMULATED_TICK,
        netlist::Netlist,
        timing::{analyze_timing, device_label, TimingReport},
    },
};

fn build(circuit: &mut TestCircuit, builder: CircuitBuilder) -> BuiltCircuit {
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    // the netlist is built by the first tick
    circuit.tick(1);
    built
}

fn analyze(circuit: &TestCircuit) -> TimingReport {
    analyze_timing(circuit.app.world().resource::<Netlist>())
}

fn labels(circuit: &TestCircuit, report: &TimingReport) -> Vec<String> {
    let world = circuit.app.world();
    report
        .top_level_path(world)
        .iter()
        .map(|&device| device_label(world, device))
        .collect()
}

#[test]
fn the_period_covers_the_gates_between_two_flip_flops() {
    // flip-flop -> 3 NOT -> flip-flop: 1 tick for the first flip-flop, 3 for the gates
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let clock = builder.place("CLOCK", -600.0, -200.0);
    let first = builder.place("D-FF", -400.0, 0.0);
    let second = builder.place("D-FF", 400.0, 0.0);
    builder.connect_all([clock.pin("Q"), first.pin("C"), second.pin("C")]);
    let mut signal = first.pin("Q");
    for k in 0..3 {
        let gate = builder.place("NOT", -200.0 + 200.0 * k as f32, 0.0);
        builder.name(gate, format!("N{k}"));
        builder.connect(signal, gate.pin("A"));
        signal = gate.pin("Q");
    }
    builder.connect(signal, second.pin("D"));
    builder.name(first, "FIRST");
    builder.name(second, "SECOND");
    build(&mut circuit, builder);

    let report = analyze(&circuit);
    assert!(report.clocked);
    assert_eq!(report.min_period, 4);
    assert_eq!(
        labels(&circuit, &report),
        ["FIRST", "N0", "N1", "N2", "SECOND"]
    );
}

#[test]
fn a_delayed_clock_gives_its_flip_flop_more_time() {
    // the clock of the second flip-flop passes two NOT gates: it samples 2 ticks later
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let clock = builder.place("CLOCK", -600.0, -300.0);
    let first = builder.place("D-FF", -400.0, 0.0);
    let gate = builder.place("NOT", 0.0, 0.0);
    let second = builder.place("D-FF", 400.0, 0.0);
    let (delay_a, delay_b) = (
        builder.place("NOT", 0.0, -300.0),
        builder.place("NOT", 200.0, -300.0),
    );
    builder.connect_all([clock.pin("Q"), first.pin("C"), delay_a.pin("A")]);
    builder.connect(delay_a.pin("Q"), delay_b.pin("A"));
    builder.connect(delay_b.pin("Q"), second.pin("C"));
    builder.connect(first.pin("Q"), gate.pin("A"));
    builder.connect(gate.pin("Q"), second.pin("D"));
    build(&mut circuit, builder);

    // 1 (flip-flop) + 1 (gate) - 2 (later clock), and the first flip-flop samples its own
    // unconnected input right away
    assert_eq!(analyze(&circuit).min_period, 0);
}

#[test]
fn without_flip_flops_it_finds_the_longest_delay() {
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let switch = builder.place("SWITCH", -400.0, 0.0);
    let and = builder.place("AND-2", -100.0, 0.0);
    let inverter = builder.place("NOT", 150.0, 0.0);
    let light = builder.place("LED", 400.0, 0.0);
    builder.connect_all([switch.pin("Q"), and.pin("A"), and.pin("B")]);
    builder.connect(and.pin("Q"), inverter.pin("A"));
    builder.connect(inverter.pin("Q"), light.pin("Q"));
    build(&mut circuit, builder);

    let report = analyze(&circuit);
    assert!(!report.clocked);
    assert_eq!(report.min_period, 2);
    assert_eq!(labels(&circuit, &report), ["INPUT", "AND-2", "NOT"]);
}

#[test]
fn loops_are_reported_and_left_out() {
    // a NOT gate feeding itself
    let mut circuit = TestCircuit::new();
    let mut builder = CircuitBuilder::new();
    let inverter = builder.place("NOT", 0.0, 0.0);
    let light = builder.place("LED", 300.0, 0.0);
    builder.connect_all([inverter.pin("Q"), inverter.pin("A"), light.pin("Q")]);
    build(&mut circuit, builder);

    assert!(analyze(&circuit).loops > 0);
}

/// Runs a program on the CPU with a clock of `period` ticks, returns the output.
fn run_cpu(program: &[u64], period: u32) -> Option<u64> {
    let mut circuit = TestCircuit::new();
    alu_chip(circuit.app.world_mut()).unwrap();
    let mut builder = CircuitBuilder::new();
    let cpu = cpu(&mut builder, program);
    let built = build(&mut circuit, builder);
    let world = circuit.app.world_mut();
    let clock = world
        .query_filtered::<Entity, With<Clock>>()
        .single(world)
        .unwrap();
    world
        .entity_mut(clock)
        .insert(Clock::with_half_period(SIMULATED_TICK * period / 2));
    for _ in 0..400 {
        circuit.tick(period as usize);
        if circuit.pin_signal(built.device(cpu.halted), "Q") == Signal::High {
            let pin = circuit.pin(built.device(cpu.out), "Q");
            let value = circuit
                .app
                .world()
                .get::<SignalState>(pin)
                .unwrap()
                .get_value();
            return (value.conflict == 0).then_some(value.bits);
        }
    }
    None
}

#[test]
fn the_cpu_works_with_the_period_the_analysis_finds() {
    let mut circuit = TestCircuit::new();
    alu_chip(circuit.app.world_mut()).unwrap();
    let mut builder = CircuitBuilder::new();
    cpu(&mut builder, &[]);
    build(&mut circuit, builder);
    let report = analyze(&circuit);
    assert_eq!(report.loops, 0);
    let path = labels(&circuit, &report);
    assert_eq!(path.first().map(String::as_str), Some("A REG"));
    assert_eq!(path.last().map(String::as_str), Some("A REG"));

    // (200 + 55 - 15) XOR 0F = FF
    let mut program = [
        ldi(200),
        add(0x40),
        sub(0x41),
        sta(0x42),
        lda(0x42),
        xor(0x41),
        out(),
        hlt(),
    ]
    .concat();
    program.resize(0x40, 0);
    program.extend([55, 0x0F]);
    // the clock toggles every half period: the period is even
    let period = report.min_period.next_multiple_of(2);
    assert_eq!(run_cpu(&program, period), Some(0xFF));
    // much faster, the signals do not settle in time
    assert_ne!(run_cpu(&program, 6), Some(0xFF));
}
