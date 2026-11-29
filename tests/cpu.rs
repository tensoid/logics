//! The CPU running programs.

mod common;

use bevy::prelude::*;
use common::TestCircuit;
use logics::{
    builder::{
        blocks::{
            alu_chip, cpu, fibonacci_program, instructions, instructions::*, line_program,
            sierpinski_program, Cpu,
        },
        BuiltCircuit, CircuitBuilder,
    },
    model::{
        devices::memory::MemoryContents,
        signal::{Signal, SignalState},
    },
};

/// One step of an instruction is one clock cycle of 24 ticks.
const TICKS_PER_STEP: usize = 24;

/// Where the tests keep their data, after the code.
const DATA: u64 = 0x40;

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

/// Runs until the CPU halts.
fn run_until_halted(circuit: &mut TestCircuit, built: &BuiltCircuit, cpu: &Cpu) {
    for _ in 0..300 {
        circuit.tick(TICKS_PER_STEP);
        if halted(circuit, built, cpu) {
            return;
        }
    }
    panic!("the CPU did not halt");
}

/// Runs until the CPU halts, returns the output.
fn run(program: &[u64]) -> u64 {
    let (mut circuit, built, cpu) = build(program);
    run_until_halted(&mut circuit, &built, &cpu);
    value(&mut circuit, built.device(cpu.out))
}

/// A program with data from [`DATA`] on.
fn program(code: &[Vec<u64>], data: &[u64]) -> Vec<u64> {
    let mut memory = code.concat();
    assert!(memory.len() <= DATA as usize);
    memory.resize(DATA as usize, 0);
    memory.extend(data);
    memory
}

#[test]
fn it_adds_and_subtracts() {
    let code = [ldi(5), add(DATA), sub(DATA + 1), out(), hlt()];
    assert_eq!(run(&program(&code, &[3, 1])), 7);
}

#[test]
fn it_loads_8_bit_numbers() {
    let code = [ldi(200), add(DATA), out(), hlt()];
    assert_eq!(run(&program(&code, &[50])), 250);
}

#[test]
fn it_uses_all_256_bytes() {
    let code = [lda(0xFF), sta(0x80), lda(0x80), add(0x80), out(), hlt()];
    let mut memory = program(&code, &[]);
    memory.resize(256, 0);
    memory[0xFF] = 21;
    assert_eq!(run(&memory), 42);
}

#[test]
fn it_jumps_if_zero() {
    // count down from 3 to 0, then output and halt
    let start = ldi(3);
    let repeat = start.len() as u64;
    // sub, jz, jmp are 2 bytes each
    let end = repeat + 6;
    let code = [start, sub(DATA), jz(end), jmp(repeat), out(), hlt()];
    let (mut circuit, built, cpu) = build(&program(&code, &[1]));
    run_until_halted(&mut circuit, &built, &cpu);
    assert_eq!(value(&mut circuit, built.device(cpu.out)), 0);
    assert_eq!(value(&mut circuit, built.device(cpu.accumulator)), 0);
}

#[test]
fn it_computes_fibonacci_numbers() {
    let (mut circuit, built, cpu) = build(&fibonacci_program());
    let mut outputs: Vec<u64> = Vec::new();
    // the loop has 8 instructions with an operand and OUT: 26 steps
    for _ in 0..12 * 26 {
        circuit.tick(TICKS_PER_STEP);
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
    let (mut circuit, built, cpu) = build(&program(&[ldi(7), out(), hlt()], &[]));
    run_until_halted(&mut circuit, &built, &cpu);
    assert_eq!(value(&mut circuit, built.device(cpu.out)), 7);

    let reset = built.device(cpu.reset);
    circuit.set_switch(reset, Signal::High);
    circuit.tick(TICKS_PER_STEP * 2);
    assert!(!halted(&mut circuit, &built, &cpu));
    assert_eq!(value(&mut circuit, built.device(cpu.out)), 0, "cleared");
    assert_eq!(value(&mut circuit, built.device(cpu.pc)), 0);

    circuit.set_switch(reset, Signal::Low);
    run_until_halted(&mut circuit, &built, &cpu);
    assert_eq!(value(&mut circuit, built.device(cpu.out)), 7, "ran again");
}

#[test]
fn the_microcode_adds_logic_instructions() {
    // ((0b1100 AND 0b1010) OR 0b0001) XOR 0b1111, then NOT
    let code = [
        ldi(0b1100),
        and(DATA),
        or(DATA + 1),
        xor(DATA + 2),
        instructions::not(),
        out(),
        hlt(),
    ];
    let data = [0b1010, 0b0001, 0b1111];
    assert_eq!(run(&program(&code, &data)), !0b0110u64 & 0xFF);
}

#[test]
fn halt_does_not_output() {
    assert_eq!(run(&program(&[ldi(5), hlt()], &[])), 0);
}

#[test]
fn it_draws_a_line_on_the_matrix() {
    let (mut circuit, built, cpu) = build(&line_program());
    run_until_halted(&mut circuit, &built, &cpu);
    let pixels = &circuit
        .app
        .world()
        .get::<MemoryContents>(built.device(cpu.matrix))
        .unwrap()
        .0;
    for (address, &pixel) in pixels.iter().enumerate() {
        let (x, y) = (address % 16, address / 16);
        let expected = if x == y { 0xFF } else { 0 };
        assert_eq!(pixel, expected, "pixel ({x}, {y})");
    }

    // RESET clears the screen
    circuit.set_switch(built.device(cpu.reset), Signal::High);
    circuit.tick(TICKS_PER_STEP);
    let pixels = &circuit
        .app
        .world()
        .get::<MemoryContents>(built.device(cpu.matrix))
        .unwrap()
        .0;
    assert!(pixels.iter().all(|&pixel| pixel == 0));
}

#[test]
fn cls_clears_the_matrix() {
    let code = [
        ldi(5),
        pix(0xFF),
        ldi(9),
        pix(0x80),
        cls(),
        ldi(3),
        pix(0xFF),
        hlt(),
    ];
    let (mut circuit, built, cpu) = build(&program(&code, &[]));
    run_until_halted(&mut circuit, &built, &cpu);
    let pixels = &circuit
        .app
        .world()
        .get::<MemoryContents>(built.device(cpu.matrix))
        .unwrap()
        .0;
    let lit: Vec<usize> = (0..256).filter(|&i| pixels[i] != 0).collect();
    assert_eq!(lit, [3], "only the pixel drawn after CLS");
}

#[test]
#[ignore = "slow: about 9000 steps, run with --ignored"]
fn it_draws_a_sierpinski_triangle() {
    let (mut circuit, built, cpu) = build(&sierpinski_program());
    for _ in 0..12_000 {
        circuit.tick(TICKS_PER_STEP);
        if halted(&mut circuit, &built, &cpu) {
            break;
        }
    }
    assert!(halted(&mut circuit, &built, &cpu));
    let pixels = &circuit
        .app
        .world()
        .get::<MemoryContents>(built.device(cpu.matrix))
        .unwrap()
        .0;
    for (address, &pixel) in pixels.iter().enumerate() {
        let (x, y) = (address % 16, address / 16);
        let expected = if x & y == 0 { 0xFF } else { 0 };
        assert_eq!(pixel, expected, "pixel ({x}, {y})");
    }
}
