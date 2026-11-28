//! Reusable building blocks for generated circuits.

use bevy::prelude::*;

use crate::model::devices::custom_chip::ChipDefinition;

use super::{BuildError, CircuitBuilder, DeviceRef, PinRef};

/// A full adder with its first gate at `(x, y)`, about 375 wide and 175 high.
/// Without a carry in it is a half adder (one XOR and one AND).
///
/// Returns the sum and the carry out.
pub fn full_adder(
    builder: &mut CircuitBuilder,
    x: f32,
    y: f32,
    a: PinRef,
    b: PinRef,
    carry_in: Option<PinRef>,
) -> (PinRef, PinRef) {
    let xor1 = builder.place("XOR-2", x, y + 50.0);
    let and1 = builder.place("AND-2", x, y - 50.0);
    builder.connect_all([a, xor1.pin("A"), and1.pin("A")]);
    builder.connect_all([b, xor1.pin("B"), and1.pin("B")]);

    let Some(carry_in) = carry_in else {
        return (xor1.pin("Q"), and1.pin("Q"));
    };

    let xor2 = builder.place("XOR-2", x + 150.0, y + 50.0);
    let and2 = builder.place("AND-2", x + 150.0, y - 50.0);
    let or = builder.place("OR-2", x + 300.0, y - 50.0);
    builder.connect_all([xor1.pin("Q"), xor2.pin("A"), and2.pin("A")]);
    builder.connect_all([carry_in, xor2.pin("B"), and2.pin("B")]);
    builder.connect(and1.pin("Q"), or.pin("A"));
    builder.connect(and2.pin("Q"), or.pin("B"));
    (xor2.pin("Q"), or.pin("Q"))
}

/// The devices of an adder built with [`adder`].
pub struct Adder {
    /// One hex input per 4 bits of `a` and `b`, from the lowest bits.
    pub a: Vec<DeviceRef>,
    pub b: Vec<DeviceRef>,
    /// One hex display per 4 bits of the sum, from the lowest bits.
    pub sum: Vec<DeviceRef>,
    pub carry_out: DeviceRef,
}

/// A ripple carry adder for `bits` bits (a multiple of 4), with hex inputs and displays.
/// Bit 0 is at the bottom, the carry ripples upwards. The digits of `a`, `b` and the sum
/// are in one column each, the highest digit on top.
pub fn adder(builder: &mut CircuitBuilder, bits: usize) -> Adder {
    assert!(
        bits > 0 && bits.is_multiple_of(4),
        "the bits have to fill hex digits"
    );
    const STAGE_HEIGHT: f32 = 225.0;
    let digits = bits / 4;
    let digit_height = 4.0 * STAGE_HEIGHT;

    let mut adder = Adder {
        a: Vec::new(),
        b: Vec::new(),
        sum: Vec::new(),
        carry_out: builder.place("DISPLAY", 700.0, bits as f32 * STAGE_HEIGHT),
    };
    for digit in 0..digits {
        let y = digit as f32 * digit_height;
        adder.a.push(builder.place("HEX IN", -750.0, y + 375.0));
        adder.b.push(builder.place("HEX IN", -500.0, y + 375.0));
        adder.sum.push(builder.place("HEX OUT", 700.0, y + 375.0));
    }

    let mut carry = None;
    for k in 0..bits {
        let (digit, bit) = (k / 4, k % 4);
        let (sum, carry_out) = full_adder(
            builder,
            0.0,
            k as f32 * STAGE_HEIGHT,
            adder.a[digit].bit(bit),
            adder.b[digit].bit(bit),
            carry,
        );
        builder.connect(sum, adder.sum[digit].bit(bit));
        carry = Some(carry_out);
    }
    builder.connect(carry.unwrap(), adder.carry_out.pin("Q"));
    adder
}

/// Name of the chip made by [`full_adder_chip`].
pub const FULL_ADDER_CHIP: &str = "FA";

/// Makes a full adder chip ([`FULL_ADDER_CHIP`]) with the inputs `A`, `B` and `CIN`
/// and the outputs `S` and `COUT`.
pub fn full_adder_chip(world: &mut World) -> Result<ChipDefinition, BuildError> {
    let mut builder = CircuitBuilder::new();
    // the order of the pins on the chip is the order from top to bottom
    let a = builder.place("SWITCH", -300.0, 150.0);
    let b = builder.place("SWITCH", -300.0, 0.0);
    let carry_in = builder.place("SWITCH", -300.0, -150.0);
    let sum = builder.place("DISPLAY", 600.0, 150.0);
    let carry_out = builder.place("DISPLAY", 600.0, -150.0);
    for (device, name) in [
        (a, "A"),
        (b, "B"),
        (carry_in, "CIN"),
        (sum, "S"),
        (carry_out, "COUT"),
    ] {
        builder.name(device, name);
    }

    let (s, c) = full_adder(
        &mut builder,
        0.0,
        0.0,
        a.pin("Q"),
        b.pin("Q"),
        Some(carry_in.pin("Q")),
    );
    builder.connect(s, sum.pin("Q"));
    builder.connect(c, carry_out.pin("Q"));
    builder.build_chip(world, FULL_ADDER_CHIP)
}

/// A ripple carry adder like [`adder`], made of full adder chips
/// ([`full_adder_chip`] has to be made first).
pub fn adder_from_chips(builder: &mut CircuitBuilder, bits: usize) -> Adder {
    assert!(
        bits > 0 && bits.is_multiple_of(4),
        "the bits have to fill hex digits"
    );
    const STAGE_HEIGHT: f32 = 150.0;
    let digits = bits / 4;
    let digit_height = 4.0 * STAGE_HEIGHT;

    let mut adder = Adder {
        a: Vec::new(),
        b: Vec::new(),
        sum: Vec::new(),
        carry_out: builder.place("DISPLAY", 400.0, bits as f32 * STAGE_HEIGHT),
    };
    for digit in 0..digits {
        let y = digit as f32 * digit_height;
        adder.a.push(builder.place("HEX IN", -650.0, y + 275.0));
        adder.b.push(builder.place("HEX IN", -400.0, y + 275.0));
        adder.sum.push(builder.place("HEX OUT", 400.0, y + 275.0));
    }

    let mut carry: Option<PinRef> = None;
    for k in 0..bits {
        let (digit, bit) = (k / 4, k % 4);
        let full_adder = builder.place(FULL_ADDER_CHIP, 0.0, k as f32 * STAGE_HEIGHT);
        builder.connect(adder.a[digit].bit(bit), full_adder.pin("A"));
        builder.connect(adder.b[digit].bit(bit), full_adder.pin("B"));
        if let Some(carry) = carry {
            builder.connect(carry, full_adder.pin("CIN"));
        }
        builder.connect(full_adder.pin("S"), adder.sum[digit].bit(bit));
        carry = Some(full_adder.pin("COUT"));
    }
    builder.connect(carry.unwrap(), adder.carry_out.pin("Q"));
    adder
}

/// Name of the chip made by [`alu_chip`].
pub const ALU_CHIP: &str = "ALU-8";

/// The operations of the ALU, by the number on its `OP` input.
pub const ALU_OPERATIONS: [&str; 8] = [
    "A + B", "A - B", "A AND B", "A OR B", "A XOR B", "NOT A", "A", "B",
];

/// The circuit of an 8 bit ALU, with bus inputs `A`, `B`, `OP` (3 bits) and the outputs
/// `Y` (8 bits) and the flags `Z` (Y is 0), `C` (carry out of the adder, for subtraction it is
/// high when there is no borrow) and `N` (bit 7 of Y). See [`ALU_OPERATIONS`].
///
/// One adder does addition and subtraction (`A + NOT B + 1`), a tree of bus multiplexers
/// picks the result by the bits of `OP`.
pub fn alu_circuit(b: &mut CircuitBuilder) {
    // the pins of the chip, from top to bottom
    let a = b.place("BUS IN", -1000.0, 450.0);
    let bus_b = b.place("BUS IN", -1000.0, 150.0);
    let op = b.place("BUS IN", -1000.0, -750.0);
    b.width(op, 3);
    let y = b.place("BUS OUT", 1200.0, 300.0);
    let zero = b.place("DISPLAY", 1200.0, 100.0);
    let carry = b.place("DISPLAY", 1200.0, -50.0);
    let negative = b.place("DISPLAY", 1200.0, -200.0);
    for (device, name) in [
        (a, "A"),
        (bus_b, "B"),
        (op, "OP"),
        (y, "Y"),
        (zero, "Z"),
        (carry, "C"),
        (negative, "N"),
    ] {
        b.name(device, name);
    }

    // the bits of OP
    let op_bits = b.place("SPLIT", -750.0, -750.0);
    b.width(op_bits, 3);
    b.connect(op.pin("Q"), op_bits.pin("B"));
    let op_bit = |bit: usize| op_bits.pin(bit.to_string());

    // addition and subtraction
    let not_b = b.place("NOT", -700.0, 0.0);
    let b_or_not_b = b.place("BUS MUX", -450.0, 250.0);
    let add = b.place("ADD", -150.0, 400.0);
    b.connect_all([bus_b.pin("Q"), not_b.pin("A"), b_or_not_b.pin("A")]);
    b.connect(not_b.pin("Q"), b_or_not_b.pin("B"));
    b.connect_all([op_bit(0), b_or_not_b.pin("S"), add.pin("CIN")]);
    b.connect(b_or_not_b.pin("Q"), add.pin("B"));
    b.connect(add.pin("COUT"), carry.pin("Q"));

    // logic
    let and = b.place("AND-2", -400.0, -100.0);
    let or = b.place("OR-2", -400.0, -300.0);
    let xor = b.place("XOR-2", -400.0, -500.0);
    let not_a = b.place("NOT", -400.0, -650.0);
    for gate in [and, or, xor, not_a] {
        b.width(gate, 8);
    }
    b.width(not_b, 8);
    b.connect_all([
        a.pin("Q"),
        add.pin("A"),
        and.pin("A"),
        or.pin("A"),
        xor.pin("A"),
        not_a.pin("A"),
    ]);
    b.connect_all([bus_b.pin("Q"), and.pin("B"), or.pin("B"), xor.pin("B")]);

    // picking the result: OP bit 0, then bit 1, then bit 2
    let mux =
        |b: &mut CircuitBuilder, x: f32, y: f32, select: PinRef, low: PinRef, high: PinRef| {
            let mux = b.place("BUS MUX", x, y);
            b.connect(select, mux.pin("S"));
            b.connect(low, mux.pin("A"));
            b.connect(high, mux.pin("B"));
            mux.pin("Q")
        };
    let and_or = mux(b, 0.0, -150.0, op_bit(0), and.pin("Q"), or.pin("Q"));
    let xor_not = mux(b, 0.0, -450.0, op_bit(0), xor.pin("Q"), not_a.pin("Q"));
    let a_or_b = mux(b, 0.0, -750.0, op_bit(0), a.pin("Q"), bus_b.pin("Q"));
    let arithmetic_or_and_or = mux(b, 350.0, 200.0, op_bit(1), add.pin("S"), and_or);
    let rest = mux(b, 350.0, -550.0, op_bit(1), xor_not, a_or_b);
    let result = mux(b, 650.0, -100.0, op_bit(2), arithmetic_or_and_or, rest);

    // the result and its flags
    let compare = b.place("CMP", 900.0, 100.0);
    let bits = b.place("SPLIT", 900.0, -350.0);
    b.connect_all([result, y.pin("Q"), compare.pin("A"), bits.pin("B")]);
    // B of the comparator is not connected, it is 0
    b.connect(compare.pin("EQ"), zero.pin("Q"));
    b.connect(bits.pin("7"), negative.pin("Q"));
}

/// Makes the ALU ([`alu_circuit`]) a chip called [`ALU_CHIP`].
pub fn alu_chip(world: &mut World) -> Result<ChipDefinition, BuildError> {
    let mut builder = CircuitBuilder::new();
    alu_circuit(&mut builder);
    builder.build_chip(world, ALU_CHIP)
}

/// The devices of a CPU built with [`cpu`], to look at its state.
pub struct Cpu {
    pub ram: DeviceRef,
    /// Shows the value of the output register.
    pub out: DeviceRef,
    /// Light that is on when the CPU halted.
    pub halted: DeviceRef,
    pub pc: DeviceRef,
    pub accumulator: DeviceRef,
}

/// The instructions of the [`cpu`]: the high 4 bits of a byte are the operation,
/// the low 4 bits an address `a` or a number `n`.
pub mod instructions {
    /// A ← RAM[a] (operation 0)
    pub fn lda(a: u64) -> u64 {
        a
    }
    /// A ← A + RAM[a]
    pub fn add(a: u64) -> u64 {
        0x10 | a
    }
    /// A ← A - RAM[a]
    pub fn sub(a: u64) -> u64 {
        0x20 | a
    }
    /// RAM[a] ← A
    pub fn sta(a: u64) -> u64 {
        0x30 | a
    }
    /// A ← n
    pub fn ldi(n: u64) -> u64 {
        0x40 | n
    }
    /// PC ← a
    pub fn jmp(a: u64) -> u64 {
        0x50 | a
    }
    /// PC ← a, if A is 0
    pub fn jz(a: u64) -> u64 {
        0x60 | a
    }
    /// OUT ← A
    pub const OUT: u64 = 0x70;
    /// Stops the CPU.
    pub const HLT: u64 = 0xF0;
}

/// A program that computes the Fibonacci numbers and outputs them, forever
/// (they wrap around at 256). It uses the addresses 13 to 15 as variables.
pub fn fibonacci_program() -> Vec<u64> {
    use instructions::*;
    let (x, y, t) = (13, 14, 15);
    vec![
        ldi(0),
        sta(x),
        ldi(1),
        sta(y),
        // loop: output x, then (x, y) = (y, x + y)
        lda(x),
        OUT,
        add(y),
        sta(t),
        lda(y),
        sta(x),
        lda(t),
        sta(y),
        jmp(4),
    ]
}

/// A simple 8 bit CPU with a von Neumann architecture: program and data are in one RAM of
/// 16 bytes, loaded with `program`. An instruction is one byte (see [`instructions`]) and takes
/// two clock cycles: FETCH loads it into the instruction register and counts up the program
/// counter, EXECUTE does it. The arithmetic is done by the ALU chip ([`alu_chip`] has to be made
/// first).
///
/// Registers only take a new value when a bus multiplexer in front of them selects it,
/// otherwise they load their own value again. All of them are clocked together,
/// except the halt flip-flop, which stops the clock.
pub fn cpu(b: &mut CircuitBuilder, program: &[u64]) -> Cpu {
    // a two input gate
    // every device that does something gets a name, shown above it on the board
    let gate =
        |b: &mut CircuitBuilder, id: &str, name: &str, x: f32, y: f32, a: PinRef, other: PinRef| {
            let gate = b.place(id, x, y);
            b.name(gate, name);
            b.connect(a, gate.pin("A"));
            b.connect(other, gate.pin("B"));
            gate.pin("Q")
        };
    let not = |b: &mut CircuitBuilder, name: &str, x: f32, y: f32, a: PinRef| {
        let gate = b.place("NOT", x, y);
        b.name(gate, name);
        b.connect(a, gate.pin("A"));
        gate.pin("Q")
    };
    // `low` while `select` is low, `high` while it is high
    let mux = |b: &mut CircuitBuilder,
               name: &str,
               x: f32,
               y: f32,
               width: u8,
               select: PinRef,
               low: PinRef,
               high: PinRef| {
        let mux = b.place("BUS MUX", x, y);
        b.name(mux, name);
        b.width(mux, width);
        b.connect(select, mux.pin("S"));
        b.connect(low, mux.pin("A"));
        b.connect(high, mux.pin("B"));
        mux.pin("Q")
    };
    let register = |b: &mut CircuitBuilder, name: &str, x: f32, y: f32, width: u8| {
        let register = b.place("BUS REG", x, y);
        b.name(register, name);
        b.width(register, width);
        register
    };

    // clock and halt
    let clock = b.place("CLOCK", -1500.0, 0.0);
    let halt_ff = b.place("D-FF", -1200.0, -300.0);
    b.name(halt_ff, "HALT FF");
    let running = not(b, "RUNNING", -1200.0, -100.0, halt_ff.pin("Q"));
    let clock_gated = gate(
        b,
        "AND-2",
        "CLK GATE",
        -1000.0,
        0.0,
        clock.pin("Q"),
        running,
    );
    b.connect(clock.pin("Q"), halt_ff.pin("C"));

    // phase: low is FETCH, high is EXECUTE
    let phase_ff = b.place("T-FF", -1200.0, 300.0);
    b.name(phase_ff, "PHASE");
    let high = b.place("HIGH", -1500.0, 350.0);
    b.connect(high.pin("Q"), phase_ff.pin("T"));
    b.connect(clock_gated.clone(), phase_ff.pin("C"));
    let phase = phase_ff.pin("Q");

    // program counter
    let pc = register(b, "PC REG", -500.0, 700.0, 4);
    let increment = b.place("ADD", -800.0, 900.0);
    b.width(increment, 4);
    b.name(increment, "PC+1");
    b.connect(high.pin("Q"), increment.pin("CIN"));
    b.connect(pc.pin("Q"), increment.pin("A"));
    b.connect(clock_gated.clone(), pc.pin("C"));

    // memory, the address is the program counter while fetching, the operand while executing
    let ram = b.place("RAM", 0.0, 300.0);
    b.contents(ram, program.iter().copied());
    b.connect(clock_gated.clone(), ram.pin("C"));

    // instruction register, loaded while fetching
    let ir = register(b, "IR REG", 400.0, 700.0, 8);
    b.connect(clock_gated.clone(), ir.pin("C"));
    let ir_next = mux(
        b,
        "IR LOAD",
        200.0,
        700.0,
        8,
        phase.clone(),
        ram.pin("Q"),
        ir.pin("Q"),
    );
    b.connect(ir_next, ir.pin("D"));
    let ir_bits = b.place("SPLIT", 650.0, 700.0);
    b.name(ir_bits, "IR BITS");
    b.connect(ir.pin("Q"), ir_bits.pin("B"));
    let bit = |bit: usize| ir_bits.pin(bit.to_string());

    // the operand: the low 4 bits, as address and as 8 bit number
    let operand = b.place_rotated("SPLIT", 900.0, 1050.0, 2);
    b.width(operand, 4);
    b.name(operand, "OPERAND");
    let operand_8 = b.place_rotated("SPLIT", 900.0, 1450.0, 2);
    b.name(operand_8, "OPERAND 8");
    for k in 0..4 {
        b.connect_all([
            bit(k),
            operand.pin(k.to_string()),
            operand_8.pin(k.to_string()),
        ]);
    }
    let address = mux(
        b,
        "ADDR SEL",
        -250.0,
        400.0,
        4,
        phase.clone(),
        pc.pin("Q"),
        operand.pin("B"),
    );
    b.connect(address, ram.pin("A"));

    // decoding: bits 4 and 5 pick one of four, bit 6 the group, bit 7 is halt
    let decoder = b.place("DEC-2", 1000.0, 500.0);
    b.name(decoder, "DECODE");
    b.connect(bit(4), decoder.pin("A0"));
    b.connect(bit(5), decoder.pin("A1"));
    let low_group = not(b, "GROUP 0", 1000.0, 200.0, bit(6));
    // every instruction only acts while executing
    let executing = |b: &mut CircuitBuilder, name: &str, x: f32, y: f32, signal: PinRef| {
        gate(b, "AND-2", name, x, y, signal, phase.clone())
    };
    const NAMES: [&str; 8] = ["LDA", "ADD", "SUB", "STA", "LDI", "JMP", "JZ", "OUT"];
    let mut decoded = Vec::new();
    for (index, group) in [(0, low_group.clone()), (1, bit(6))] {
        for k in 0..4 {
            let name = NAMES[index * 4 + k];
            let y = 900.0 - 200.0 * (index * 4 + k) as f32;
            let selected = gate(
                b,
                "AND-2",
                &format!("IS {name}"),
                1300.0,
                y,
                decoder.pin(format!("Q{k}")),
                group.clone(),
            );
            decoded.push(executing(b, name, 1550.0, y, selected));
        }
    }
    let [lda, add, sub, sta, ldi, jmp, jz, out] = decoded.try_into().unwrap();
    let halting = executing(b, "HLT", 1550.0, -800.0, bit(7));
    let halted_next = gate(
        b,
        "OR-2",
        "HALT SET",
        -1450.0,
        -350.0,
        halt_ff.pin("Q"),
        halting,
    );
    b.connect(halted_next, halt_ff.pin("D"));

    // ALU: LDA passes B (operation 7), ADD is 0, SUB is 1
    let alu = b.place(ALU_CHIP, 2100.0, 400.0);
    b.name(alu, "ALU");
    let operation = b.place_rotated("SPLIT", 1850.0, 0.0, 2);
    b.width(operation, 3);
    b.name(operation, "ALU OP");
    let load_or_sub = gate(
        b,
        "OR-2",
        "LDA/SUB",
        1800.0,
        300.0,
        lda.clone(),
        sub.clone(),
    );
    b.connect(load_or_sub, operation.pin("0"));
    b.connect_all([lda.clone(), operation.pin("1"), operation.pin("2")]);
    b.connect(operation.pin("B"), alu.pin("OP"));
    b.connect(ram.pin("Q"), alu.pin("B"));

    // accumulator: from the ALU (LDA, ADD, SUB), the operand (LDI), or kept
    let accumulator = register(b, "A REG", 2800.0, 500.0, 8);
    b.connect(clock_gated.clone(), accumulator.pin("C"));
    b.connect(accumulator.pin("Q"), alu.pin("A"));
    let from_alu = gate(b, "OR-2", "LDA/ADD", 2200.0, 900.0, lda, add);
    let from_alu = gate(b, "OR-2", "FROM ALU", 2400.0, 950.0, from_alu, sub);
    let kept_or_operand = mux(
        b,
        "LDI SEL",
        2400.0,
        1250.0,
        8,
        ldi,
        accumulator.pin("Q"),
        operand_8.pin("B"),
    );
    let accumulator_next = mux(
        b,
        "A SEL",
        2600.0,
        700.0,
        8,
        from_alu,
        kept_or_operand,
        alu.pin("Y"),
    );
    b.connect(accumulator_next, accumulator.pin("D"));

    // store
    b.connect(accumulator.pin("Q"), ram.pin("D"));
    b.connect(sta, ram.pin("WE"));

    // jumps: the program counter counts up while fetching, jumps while executing
    let zero = b.place("CMP", 2800.0, 100.0);
    b.name(zero, "A = 0");
    b.connect(accumulator.pin("Q"), zero.pin("A"));
    let jump_if_zero = gate(b, "AND-2", "JZ TAKEN", 2600.0, -200.0, jz, zero.pin("EQ"));
    let jumping = gate(b, "OR-2", "JUMP", 2600.0, -400.0, jmp, jump_if_zero);
    let kept_or_jumped = mux(
        b,
        "JUMP SEL",
        -700.0,
        1250.0,
        4,
        jumping,
        pc.pin("Q"),
        operand.pin("B"),
    );
    let pc_next = mux(
        b,
        "PC SEL",
        -500.0,
        1000.0,
        4,
        phase.clone(),
        increment.pin("S"),
        kept_or_jumped,
    );
    b.connect(pc_next, pc.pin("D"));

    // output register
    let out_register = register(b, "OUT REG", 3200.0, 900.0, 8);
    b.connect(clock_gated.clone(), out_register.pin("C"));
    let out_next = mux(
        b,
        "OUT LOAD",
        3000.0,
        1100.0,
        8,
        out,
        out_register.pin("Q"),
        accumulator.pin("Q"),
    );
    b.connect(out_next, out_register.pin("D"));

    // what to look at
    let out_display = b.place("BUS OUT", 3500.0, 900.0);
    b.connect(out_register.pin("Q"), out_display.pin("Q"));
    let pc_display = b.place("BUS OUT", -200.0, 900.0);
    b.width(pc_display, 4);
    b.connect(pc.pin("Q"), pc_display.pin("Q"));
    let accumulator_display = b.place("BUS OUT", 3200.0, 500.0);
    b.connect(accumulator.pin("Q"), accumulator_display.pin("Q"));
    let ir_display = b.place("BUS OUT", 600.0, 1000.0);
    b.connect(ir.pin("Q"), ir_display.pin("Q"));
    let phase_light = b.place("LED", -900.0, 300.0);
    b.connect(phase, phase_light.pin("Q"));
    let halted_light = b.place("LED", -900.0, -300.0);
    b.connect(halt_ff.pin("Q"), halted_light.pin("Q"));
    for (device, name) in [
        (clock, "CLOCK"),
        (out_display, "OUT"),
        (pc_display, "PC"),
        (accumulator_display, "A"),
        (ir_display, "IR"),
        (phase_light, "EXECUTE"),
        (halted_light, "HALTED"),
        (ram, "RAM"),
    ] {
        b.name(device, name);
    }

    Cpu {
        ram,
        out: out_display,
        halted: halted_light,
        pc: pc_display,
        accumulator: accumulator_display,
    }
}
