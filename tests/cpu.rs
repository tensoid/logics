//! The CPU running programs.

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::{
    builder::{
        blocks::{alu_chip, cpu, fibonacci_program, instructions::*, Cpu},
        BuiltCircuit, CircuitBuilder,
    },
    model::signal::{Signal, SignalState},
};

/// One instruction takes two clock cycles of 24 ticks.
const TICKS_PER_INSTRUCTION: usize = 48;

fn build(program: &[u64]) -> (TestCircuit, BuiltCircuit, Cpu) {
    let mut circuit = TestCircuit::new();
    alu_chip(circuit.app.world_mut()).unwrap();
    let mut builder = CircuitBuilder::new();
    let cpu = cpu(&mut builder, program);
    let built = builder.build(circuit.app.world_mut()).unwrap();
    circuit.commit();
    (circuit, built, cpu)
}

fn value(circuit: &mut TestCircuit, device: Entity) -> u64 {
    let pin = circuit.pin(device, "Q");
    let value = circuit
        .app
        .world()
        .get::<SignalState>(pin)
        .unwrap()
        .get_value();
    assert_eq!(value.conflict, 0, "conflict");
    value.bits
}

fn halted(circuit: &mut TestCircuit, built: &BuiltCircuit, cpu: &Cpu) -> bool {
    circuit.pin_signal(built.device(cpu.halted), "Q") == Signal::High
}

/// Runs until the CPU halts, returns the output.
fn run(program: &[u64]) -> u64 {
    let (mut circuit, built, cpu) = build(program);
    for _ in 0..40 {
        circuit.tick(TICKS_PER_INSTRUCTION);
        if halted(&mut circuit, &built, &cpu) {
            return value(&mut circuit, built.device(cpu.out));
        }
    }
    panic!("the CPU did not halt");
}

/// A program with data at the end of the 16 bytes.
fn program(code: &[u64], data: &[(usize, u64)]) -> Vec<u64> {
    let mut memory = vec![0; 16];
    memory[..code.len()].copy_from_slice(code);
    for &(address, value) in data {
        memory[address] = value;
    }
    memory
}

#[test]
fn it_adds_and_subtracts() {
    let code = [ldi(5), add(14), sub(15), OUT, HLT];
    assert_eq!(run(&program(&code, &[(14, 3), (15, 1)])), 7);
}

#[test]
fn it_stores_and_loads() {
    let code = [ldi(9), sta(12), lda(12), add(12), OUT, HLT];
    assert_eq!(run(&program(&code, &[])), 18);
}

#[test]
fn it_jumps_if_zero() {
    // count down from 3 to 0, then output and halt
    let code = [
        ldi(3),
        // loop
        sub(15),
        jz(4),
        jmp(1),
        // end
        OUT,
        HLT,
    ];
    let (mut circuit, built, cpu) = build(&program(&code, &[(15, 1)]));
    for _ in 0..40 {
        circuit.tick(TICKS_PER_INSTRUCTION);
        if halted(&mut circuit, &built, &cpu) {
            break;
        }
    }
    assert!(halted(&mut circuit, &built, &cpu));
    assert_eq!(value(&mut circuit, built.device(cpu.out)), 0);
    assert_eq!(value(&mut circuit, built.device(cpu.accumulator)), 0);
}

#[test]
fn it_computes_fibonacci_numbers() {
    let (mut circuit, built, cpu) = build(&fibonacci_program());
    let mut outputs: Vec<u64> = Vec::new();
    for _ in 0..(10 * 9 + 8) * 2 {
        circuit.tick(TICKS_PER_INSTRUCTION / 2);
        let out = value(&mut circuit, built.device(cpu.out));
        if outputs.last() != Some(&out) {
            outputs.push(out);
        }
    }
    // the output only changes when a different number is put out, 1 comes twice
    assert_eq!(outputs[..10], [0, 1, 2, 3, 5, 8, 13, 21, 34, 55]);
    assert!(!halted(&mut circuit, &built, &cpu));
}

#[test]
fn reset_starts_the_program_again() {
    // output 7, halt
    let (mut circuit, built, cpu) = build(&program(&[ldi(7), OUT, HLT], &[]));
    circuit.tick(TICKS_PER_INSTRUCTION * 4);
    assert!(halted(&mut circuit, &built, &cpu));
    assert_eq!(value(&mut circuit, built.device(cpu.out)), 7);

    let reset = built.device(cpu.reset);
    circuit.set_switch(reset, Signal::High);
    circuit.tick(TICKS_PER_INSTRUCTION);
    assert!(!halted(&mut circuit, &built, &cpu));
    assert_eq!(value(&mut circuit, built.device(cpu.out)), 0, "cleared");
    assert_eq!(value(&mut circuit, built.device(cpu.pc)), 0);

    circuit.set_switch(reset, Signal::Low);
    circuit.tick(TICKS_PER_INSTRUCTION * 4);
    assert!(halted(&mut circuit, &built, &cpu));
    assert_eq!(value(&mut circuit, built.device(cpu.out)), 7, "ran again");
}

#[test]
fn the_microcode_adds_logic_instructions() {
    // ((0b1100 AND 0b1010) OR 0b0001) XOR 0b1111, then NOT
    let code = [ldi(0b1100), and(13), or(14), xor(15), NOT, OUT, HLT];
    let data = [(13, 0b1010), (14, 0b0001), (15, 0b1111)];
    assert_eq!(run(&program(&code, &data)), !0b0110u64 & 0xFF);
}

#[test]
fn halt_does_not_output() {
    // before the microcode HLT also did OUT
    assert_eq!(run(&program(&[ldi(5), HLT], &[])), 0);
}
