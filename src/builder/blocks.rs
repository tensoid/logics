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
    /// Button that starts the program again.
    pub reset: DeviceRef,
    /// Shows the value of the output register.
    pub out: DeviceRef,
    /// Light that is on when the CPU halted.
    pub halted: DeviceRef,
    pub pc: DeviceRef,
    pub accumulator: DeviceRef,
    /// The clock, its period is 24 ticks (see [`CircuitBuilder::period`]).
    pub clock: DeviceRef,
    /// The 16x16 matrix display, written by `PIX`.
    pub matrix: DeviceRef,
}

/// The instructions of the [`cpu`], as bytes. The high 4 bits of the first byte are the
/// operation. Most instructions have a second byte, an address `a` or a number `n`.
/// Write a program by joining them: `[ldi(5), add(0x20), out(), hlt()].concat()`.
pub mod instructions {
    /// A ← RAM[a] (operation 0)
    pub fn lda(a: u64) -> Vec<u64> {
        vec![0x00, a]
    }
    /// A ← A + RAM[a]
    pub fn add(a: u64) -> Vec<u64> {
        vec![0x10, a]
    }
    /// A ← A - RAM[a]
    pub fn sub(a: u64) -> Vec<u64> {
        vec![0x20, a]
    }
    /// RAM[a] ← A
    pub fn sta(a: u64) -> Vec<u64> {
        vec![0x30, a]
    }
    /// A ← n
    pub fn ldi(n: u64) -> Vec<u64> {
        vec![0x40, n]
    }
    /// PC ← a
    pub fn jmp(a: u64) -> Vec<u64> {
        vec![0x50, a]
    }
    /// PC ← a, if A is 0
    pub fn jz(a: u64) -> Vec<u64> {
        vec![0x60, a]
    }
    /// OUT ← A
    pub fn out() -> Vec<u64> {
        vec![0x70]
    }
    /// A ← A AND RAM[a]
    pub fn and(a: u64) -> Vec<u64> {
        vec![0x80, a]
    }
    /// A ← A OR RAM[a]
    pub fn or(a: u64) -> Vec<u64> {
        vec![0x90, a]
    }
    /// A ← A XOR RAM[a]
    pub fn xor(a: u64) -> Vec<u64> {
        vec![0xA0, a]
    }
    /// A ← NOT A
    pub fn not() -> Vec<u64> {
        vec![0xB0]
    }
    /// The pixel A of the matrix (`y * 16 + x`) ← c, 0 is off and FF fully on.
    pub fn pix(c: u64) -> Vec<u64> {
        vec![0xC0, c]
    }
    /// Clears the matrix.
    pub fn cls() -> Vec<u64> {
        vec![0xD0]
    }
    /// Stops the CPU.
    pub fn hlt() -> Vec<u64> {
        vec![0xF0]
    }
}

/// The control lines of the [`cpu`], the bits of a microcode word.
pub mod control {
    /// The program counter counts up.
    pub const PC_COUNT: u64 = 1 << 0;
    /// The program counter loads the operand register (a jump).
    pub const PC_LOAD: u64 = 1 << 1;
    /// The instruction register loads the RAM output.
    pub const IR_LOAD: u64 = 1 << 2;
    /// The operand register loads the RAM output.
    pub const OPERAND_LOAD: u64 = 1 << 3;
    /// The RAM address is the operand register, otherwise the program counter.
    pub const ADDRESS_OPERAND: u64 = 1 << 4;
    /// The accumulator loads.
    pub const A_LOAD: u64 = 1 << 5;
    /// The accumulator loads the operand register, otherwise the ALU output.
    pub const A_OPERAND: u64 = 1 << 6;
    /// The bits 7 to 9 are the ALU operation.
    pub const fn alu(operation: u64) -> u64 {
        operation << 7
    }
    /// The RAM stores the accumulator.
    pub const RAM_WRITE: u64 = 1 << 10;
    /// The output register loads the accumulator.
    pub const OUT_LOAD: u64 = 1 << 11;
    /// Stops the clock.
    pub const HALT: u64 = 1 << 12;
    /// The instruction is done, the next step is 0 (fetch).
    pub const STEP_RESET: u64 = 1 << 13;
    /// The matrix stores the operand register at the pixel the accumulator addresses.
    pub const VIDEO_WRITE: u64 = 1 << 14;
    /// The matrix is cleared.
    pub const VIDEO_CLEAR: u64 = 1 << 15;
    /// The number of control lines.
    pub const WIDTH: u8 = 16;

    /// The bits of a microcode address: the operation (bits 0 to 3), the step
    /// (bits 4 and 5) and whether the accumulator is 0 (bit 6).
    pub const ADDRESS_WIDTH: u8 = 7;
    pub const STEP_SHIFT: usize = 4;
    pub const ZERO: usize = 1 << 6;
}

/// The microcode of the [`cpu`]: the control word for every operation, step and zero flag,
/// see [`control`]. Every instruction takes 2 or 3 steps:
///
/// 0. fetch: IR ← RAM[PC], PC ← PC + 1
/// 1. instructions with an operand: OPERAND ← RAM[PC], PC ← PC + 1;
///    the others are done here
/// 2. instructions with an operand are done here
///
/// The last step of an instruction resets the step counter. Operation 14 does nothing.
pub fn microcode() -> Vec<u64> {
    use control::*;
    // the ALU operations, see ALU_OPERATIONS
    let (add, sub, and, or, xor, not, pass_b) = (0, 1, 2, 3, 4, 5, 7);
    let alu_to_a = |operation| A_LOAD | ADDRESS_OPERAND | alu(operation);
    (0..1 << ADDRESS_WIDTH)
        .map(|address: usize| {
            let (operation, step, zero) = (
                address & 0xF,
                address >> STEP_SHIFT & 3,
                address & ZERO != 0,
            );
            // what the instruction does, and whether it has an operand
            let (has_operand, done) = match operation {
                0x0 => (true, alu_to_a(pass_b)),
                0x1 => (true, alu_to_a(add)),
                0x2 => (true, alu_to_a(sub)),
                0x3 => (true, RAM_WRITE | ADDRESS_OPERAND),
                0x4 => (true, A_LOAD | A_OPERAND),
                0x5 => (true, PC_LOAD),
                0x6 => (true, if zero { PC_LOAD } else { 0 }),
                0x7 => (false, OUT_LOAD),
                0x8 => (true, alu_to_a(and)),
                0x9 => (true, alu_to_a(or)),
                0xA => (true, alu_to_a(xor)),
                0xB => (false, A_LOAD | alu(not)),
                0xC => (true, VIDEO_WRITE),
                0xD => (false, VIDEO_CLEAR),
                0xF => (false, HALT),
                _ => (false, 0),
            };
            match (step, has_operand) {
                (0, _) => IR_LOAD | PC_COUNT,
                (1, true) => OPERAND_LOAD | PC_COUNT,
                (1, false) | (2, true) => done | STEP_RESET,
                _ => STEP_RESET,
            }
        })
        .collect()
}

/// A program that computes the Fibonacci numbers and outputs them, forever
/// (they wrap around at 256). It uses the addresses 0x20 to 0x22 as variables.
pub fn fibonacci_program() -> Vec<u64> {
    use instructions::*;
    let (x, y, t) = (0x20, 0x21, 0x22);
    let start = [ldi(0), sta(x), ldi(1), sta(y)].concat();
    let repeat = start.len() as u64;
    [
        start,
        // repeat: output x, then (x, y) = (y, x + y)
        lda(x),
        out(),
        add(y),
        sta(t),
        lda(y),
        sta(x),
        lda(t),
        sta(y),
        jmp(repeat),
    ]
    .concat()
}

/// Builds a [`cpu`] program from instructions, with labels as jump targets:
///
/// ```ignore
/// let mut asm = Assembler::new();
/// asm.label("loop").emit(add(ONE)).to(jmp, "loop");
/// let program = asm.finish(&[(ONE, 1)]);
/// ```
#[derive(Default)]
pub struct Assembler {
    bytes: Vec<u64>,
    labels: std::collections::HashMap<String, u64>,
    /// Operand bytes to fill in: (where, label, added to its address).
    fixups: Vec<(usize, String, u64)>,
}

impl Assembler {
    pub fn new() -> Self {
        Self::default()
    }

    /// The address of the next byte.
    pub fn here(&self) -> u64 {
        self.bytes.len() as u64
    }

    /// Names the address of the next instruction.
    pub fn label(&mut self, name: &str) -> &mut Self {
        let previous = self.labels.insert(name.to_string(), self.here());
        assert!(previous.is_none(), "label {name} is defined twice");
        self
    }

    /// Adds instructions (or any bytes).
    pub fn emit(&mut self, bytes: Vec<u64>) -> &mut Self {
        self.bytes.extend(bytes);
        self
    }

    /// Adds an instruction whose operand is the address of `label`, e.g. `to(jmp, "loop")`.
    pub fn to(&mut self, instruction: fn(u64) -> Vec<u64>, label: &str) -> &mut Self {
        self.to_offset(instruction, label, 0)
    }

    /// Adds an instruction whose operand is the address of `label` plus `offset`,
    /// e.g. the operand byte of the instruction at a label for self-modifying code.
    pub fn to_offset(
        &mut self,
        instruction: fn(u64) -> Vec<u64>,
        label: &str,
        offset: u64,
    ) -> &mut Self {
        let bytes = instruction(0);
        assert_eq!(bytes.len(), 2, "the instruction has no operand");
        self.fixups
            .push((self.bytes.len() + 1, label.to_string(), offset));
        self.bytes.extend(bytes);
        self
    }

    /// The program: the labels filled in, and `data` (address, value) placed after the code.
    pub fn finish(mut self, data: &[(u64, u64)]) -> Vec<u64> {
        for (at, label, offset) in &self.fixups {
            let address = self
                .labels
                .get(label)
                .unwrap_or_else(|| panic!("unknown label {label}"));
            self.bytes[*at] = address + offset;
        }
        let code = self.bytes.len();
        for &(address, value) in data {
            let address = address as usize;
            assert!(address >= code, "data at {address:#X} overlaps the code");
            if self.bytes.len() <= address {
                self.bytes.resize(address + 1, 0);
            }
            self.bytes[address] = value;
        }
        assert!(
            self.bytes.len() <= 256,
            "the program does not fit into 256 bytes"
        );
        self.bytes
    }
}

/// A program that bounces a pixel around the matrix, diagonally, with a fading trail of three
/// pixels. It runs forever.
///
/// The position is `x` and `y16` (`y * 16`), the address of the pixel is `y16 + x`. A direction
/// is 1 or -1 (FF) for x, 16 or -16 (F0) for y. When a coordinate reaches an edge (0, or
/// 15 / F0: `XOR` with it is 0) its direction is negated: `0 - direction`.
pub fn bouncing_pixel_program() -> Vec<u64> {
    use instructions::*;
    // variables and constants
    let (x, dx, y16, dy, current) = (0xE0, 0xE1, 0xE2, 0xE3, 0xE4);
    let (trail_1, trail_2, trail_3) = (0xE5, 0xE6, 0xE7);
    let (zero, right_edge, bottom_edge) = (0xE8, 0xE9, 0xEA);

    let mut asm = Assembler::new();
    asm.label("move");
    // x: move, bounce at 0 and 15
    asm.emit(lda(x)).emit(add(dx)).emit(sta(x));
    asm.to(jz, "flip x");
    asm.emit(xor(right_edge)).to(jz, "flip x");
    asm.to(jmp, "move y");
    asm.label("flip x");
    asm.emit(lda(zero)).emit(sub(dx)).emit(sta(dx));
    // y: the same, in steps of 16
    asm.label("move y");
    asm.emit(lda(y16)).emit(add(dy)).emit(sta(y16));
    asm.to(jz, "flip y");
    asm.emit(xor(bottom_edge)).to(jz, "flip y");
    asm.to(jmp, "draw");
    asm.label("flip y");
    asm.emit(lda(zero)).emit(sub(dy)).emit(sta(dy));
    // draw: the oldest trail pixel off, the others one step darker, the new pixel on
    asm.label("draw");
    asm.emit(lda(trail_3)).emit(pix(0x00));
    asm.emit(lda(trail_2)).emit(sta(trail_3)).emit(pix(0x18));
    asm.emit(lda(trail_1)).emit(sta(trail_2)).emit(pix(0x50));
    asm.emit(lda(current)).emit(sta(trail_1)).emit(pix(0xA0));
    asm.emit(lda(y16))
        .emit(add(x))
        .emit(sta(current))
        .emit(pix(0xFF));
    asm.to(jmp, "move");

    // starts at (3, 0), moving right and down
    asm.finish(&[
        (x, 3),
        (dx, 1),
        (y16, 0),
        (dy, 16),
        (current, 3),
        (trail_1, 3),
        (trail_2, 3),
        (trail_3, 3),
        (zero, 0),
        (right_edge, 15),
        (bottom_edge, 0xF0),
    ])
}

/// Munching squares, a classic display hack of the PDP-1 (1962): in round `t` (0 to 15) the
/// pixels where `x XOR y = t` are lit, each round a bit brighter, so the squares grow out of
/// the diagonal. In the next 16 rounds they are erased in the same order, then it starts over.
///
/// As in [`sierpinski_program`] a counter holds `x * 16`, and the round is held as `t * 16`:
/// the pixel `(x, x XOR t)` has the address `(x16 XOR t16) + x`. The brightness is written into
/// the operand of the `PIX` instruction before every round (self-modifying code, the program
/// is in the same memory as its data): `(t16 OR 0F) AND mask`, the mask is FF while drawing and
/// 00 while erasing.
pub fn munching_squares_program() -> Vec<u64> {
    use instructions::*;
    let (x, x16, t16, mask) = (0xE0, 0xE1, 0xE2, 0xE3);
    let (one, sixteen, low_bits) = (0xE4, 0xE5, 0xE6);

    let mut asm = Assembler::new();
    asm.to(jmp, "round");
    // one pixel per x of the round
    asm.label("pixel");
    asm.emit(lda(x16)).emit(xor(t16)).emit(add(x));
    asm.label("plot").emit(pix(0xFF));
    asm.emit(lda(x)).emit(add(one)).emit(sta(x));
    asm.emit(lda(x16)).emit(add(sixteen)).emit(sta(x16));
    // x16 wrapped around: all 16 pixels of the round are done
    asm.to(jz, "next round");
    asm.to(jmp, "pixel");

    asm.label("next round");
    asm.emit(lda(t16)).emit(add(sixteen)).emit(sta(t16));
    asm.to(jz, "flip");
    asm.to(jmp, "round");
    // after 16 rounds: drawing becomes erasing and the other way round
    asm.label("flip");
    asm.emit(lda(mask)).emit(not()).emit(sta(mask));

    // the brightness of the round goes into the operand of PIX, x starts at 0
    asm.label("round");
    asm.emit(lda(t16)).emit(or(low_bits)).emit(and(mask));
    asm.to_offset(sta, "plot", 1);
    asm.emit(ldi(0)).emit(sta(x)).emit(sta(x16));
    asm.to(jmp, "pixel");

    asm.finish(&[
        (x, 0),
        (x16, 0),
        (t16, 0),
        (mask, 0xFF),
        (one, 1),
        (sixteen, 16),
        (low_bits, 0x0F),
    ])
}

/// A program that draws a diagonal line on the matrix, from the bottom right to the top left,
/// then halts. It uses the address 0x20 for the distance between the pixels (17).
pub fn line_program() -> Vec<u64> {
    use instructions::*;
    let step = 0x20;
    let start = ldi(0xFF);
    let repeat = start.len() as u64;
    // pix, jz, sub, jmp are 2 bytes each
    let end = repeat + 8;
    let mut program = [start, pix(0xFF), jz(end), sub(step), jmp(repeat), hlt()].concat();
    program.resize(step as usize, 0);
    program.push(17);
    program
}

/// A program that draws a Sierpiński triangle on the matrix, then halts: the pixel (x, y) is lit
/// when `x AND y` is 0.
///
/// The address of a pixel is `y * 16 + x`, so `address AND F0` is `y * 16`. As there is no shift
/// instruction, a second counter holds `x * 16`: it counts up by 16 with every pixel and wraps
/// around to 0 at the end of every row by itself. A pixel is lit when
/// `(address AND F0) AND x16` is 0.
pub fn sierpinski_program() -> Vec<u64> {
    use instructions::*;
    // variables and constants
    let (address, x16, row_mask, sixteen, one) = (0x40, 0x41, 0x42, 0x43, 0x44);

    // the loop starts with the address in A
    let start = [ldi(0), sta(address), sta(x16)].concat();
    let test_at = start.len() as u64;
    let test_len = 6; // and, and, jz
    let next_at = test_at + test_len;
    let next_len = 16; // lda, add, sta, lda, add, sta, jz, jmp
    let draw_at = next_at + next_len;
    let draw_len = 6; // lda, pix, jmp
    let end_at = draw_at + draw_len;

    let test = [and(row_mask), and(x16), jz(draw_at)].concat();
    let next = [
        lda(x16),
        add(sixteen),
        sta(x16),
        lda(address),
        add(one),
        sta(address),
        // the address wrapped around: all 256 pixels are done
        jz(end_at),
        jmp(test_at),
    ]
    .concat();
    let draw = [lda(address), pix(0xFF), jmp(next_at)].concat();
    let mut program = [start, test, next, draw, hlt()].concat();
    debug_assert_eq!(program.len() as u64, end_at + 1);

    program.resize(row_mask as usize, 0);
    program.extend([0xF0, 16, 1]);
    program
}

/// A simple 8 bit CPU with a von Neumann architecture: program and data are in one RAM of
/// 256 bytes, loaded with `program`. An instruction is one or two bytes (see [`instructions`])
/// and takes two or three clock cycles, counted by a step counter: fetching the instruction,
/// fetching its operand into the operand register, doing it. The arithmetic is done by the ALU
/// chip ([`alu_chip`] has to be made first).
///
/// It is built from parts like the 74 series chips of a breadboard CPU: registers with enable
/// (74HC377) and loadable counters (74HC161) as program counter and step counter. The control
/// unit is a microcode ROM: its address is the operation, the step and whether the accumulator
/// is 0, its word the control lines (see [`control`] and [`microcode`]). New instructions only
/// need new words in the ROM.
///
/// RESET clears the registers and the counters and starts the program again
/// (the RAM keeps its contents).
pub fn cpu(b: &mut CircuitBuilder, program: &[u64]) -> Cpu {
    cpu_with_microcode(b, program, &microcode())
}

/// The [`cpu`] with other microcode.
pub fn cpu_with_microcode(b: &mut CircuitBuilder, program: &[u64], microcode: &[u64]) -> Cpu {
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

    // clock, reset and halt
    let clock = b.place("CLOCK", -1500.0, 0.0);
    let reset = b.place("BUTTON", -1500.0, -600.0);
    let halt_ff = b.place("JK-FF", -1200.0, -300.0);
    b.name(halt_ff, "HALT FF");
    b.connect(clock.pin("Q"), halt_ff.pin("C"));
    b.connect(reset.pin("Q"), halt_ff.pin("K"));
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
    // the registers with enable, all clocked and cleared together
    let register = |b: &mut CircuitBuilder, name: &str, x: f32, y: f32, width: u8| {
        let register = b.place("BUS REG EN", x, y);
        b.name(register, name);
        b.width(register, width);
        b.connect(clock_gated.clone(), register.pin("C"));
        b.connect(reset.pin("Q"), register.pin("CLR"));
        register
    };
    let high = b.place("HIGH", -1500.0, 350.0);

    // step counter: counts every cycle, the microcode sets it back to 0 (loading the
    // unconnected D) when an instruction is done
    let step = b.place("BUS CNT LD", -1100.0, 300.0);
    b.name(step, "STEP CNT");
    b.width(step, 2);
    b.connect(clock_gated.clone(), step.pin("C"));
    b.connect(reset.pin("Q"), step.pin("CLR"));
    b.connect(high.pin("Q"), step.pin("EN"));
    let step_bits = b.place("SPLIT", -800.0, 300.0);
    b.name(step_bits, "STEP BITS");
    b.width(step_bits, 2);
    b.connect(step.pin("Q"), step_bits.pin("B"));

    // control unit: the microcode ROM, its address is the operation (bits 4 to 7 of the
    // instruction), the step and whether the accumulator is 0, its word the control lines
    let rom = b.place("ROM", 1300.0, 300.0);
    b.name(rom, "MICROCODE");
    b.address_width(rom, control::ADDRESS_WIDTH);
    b.width(rom, control::WIDTH);
    b.contents(rom, microcode.iter().copied());
    let rom_address = b.place_rotated("SPLIT", 1050.0, 300.0, 2);
    b.name(rom_address, "UADDR");
    b.width(rom_address, control::ADDRESS_WIDTH);
    b.connect(rom_address.pin("B"), rom.pin("A"));
    let lines = b.place("SPLIT", 1550.0, 300.0);
    b.name(lines, "CONTROL");
    b.width(lines, control::WIDTH);
    b.connect(rom.pin("Q"), lines.pin("B"));
    let line = |mask: u64| lines.pin(mask.trailing_zeros().to_string());
    b.connect(line(control::HALT), halt_ff.pin("J"));
    b.connect(line(control::STEP_RESET), step.pin("LD"));
    for k in 0..2 {
        b.connect(
            step_bits.pin(k.to_string()),
            rom_address.pin((control::STEP_SHIFT + k).to_string()),
        );
    }

    // program counter: counts up or loads the operand (a jump)
    let pc = b.place("BUS CNT LD", -500.0, 700.0);
    b.name(pc, "PC CNT");
    b.connect(clock_gated.clone(), pc.pin("C"));
    b.connect(reset.pin("Q"), pc.pin("CLR"));
    b.connect(line(control::PC_COUNT), pc.pin("EN"));
    b.connect(line(control::PC_LOAD), pc.pin("LD"));

    // memory, the address is the program counter or the operand
    let ram = b.place("RAM", 0.0, 300.0);
    b.address_width(ram, 8);
    b.contents(ram, program.iter().copied());
    b.connect(clock_gated.clone(), ram.pin("C"));
    b.connect(line(control::RAM_WRITE), ram.pin("WE"));

    // instruction register, its high 4 bits are the operation
    let ir = register(b, "IR REG", 400.0, 700.0, 8);
    b.connect(line(control::IR_LOAD), ir.pin("EN"));
    b.connect(ram.pin("Q"), ir.pin("D"));
    let ir_bits = b.place("SPLIT", 650.0, 700.0);
    b.name(ir_bits, "IR BITS");
    b.connect(ir.pin("Q"), ir_bits.pin("B"));
    for k in 0..4 {
        b.connect(
            ir_bits.pin((4 + k).to_string()),
            rom_address.pin(k.to_string()),
        );
    }

    // operand register: the second byte of an instruction, an address or a number
    let operand = register(b, "OPR REG", 400.0, 1100.0, 8);
    b.connect(line(control::OPERAND_LOAD), operand.pin("EN"));
    b.connect(ram.pin("Q"), operand.pin("D"));
    b.connect(operand.pin("Q"), pc.pin("D"));
    let address = b.place("BUS MUX", -250.0, 400.0);
    b.name(address, "ADDR SEL");
    b.connect(line(control::ADDRESS_OPERAND), address.pin("S"));
    b.connect(pc.pin("Q"), address.pin("A"));
    b.connect(operand.pin("Q"), address.pin("B"));
    b.connect(address.pin("Q"), ram.pin("A"));

    // ALU, the operation comes from the microcode
    let alu = b.place(ALU_CHIP, 2100.0, 400.0);
    b.name(alu, "ALU");
    let operation = b.place_rotated("SPLIT", 1850.0, 0.0, 2);
    b.width(operation, 3);
    b.name(operation, "ALU OP");
    for k in 0..3 {
        b.connect(line(control::alu(1 << k)), operation.pin(k.to_string()));
    }
    b.connect(operation.pin("B"), alu.pin("OP"));
    b.connect(ram.pin("Q"), alu.pin("B"));

    // accumulator: loads the ALU output or the operand
    let accumulator = register(b, "A REG", 2800.0, 500.0, 8);
    b.connect(accumulator.pin("Q"), alu.pin("A"));
    b.connect(line(control::A_LOAD), accumulator.pin("EN"));
    let accumulator_next = b.place("BUS MUX", 2600.0, 700.0);
    b.name(accumulator_next, "A SEL");
    b.connect(line(control::A_OPERAND), accumulator_next.pin("S"));
    b.connect(alu.pin("Y"), accumulator_next.pin("A"));
    b.connect(operand.pin("Q"), accumulator_next.pin("B"));
    b.connect(accumulator_next.pin("Q"), accumulator.pin("D"));
    b.connect(accumulator.pin("Q"), ram.pin("D"));

    // the zero flag, for conditional jumps
    let zero = b.place("CMP", 2800.0, 100.0);
    b.name(zero, "A = 0");
    b.connect(accumulator.pin("Q"), zero.pin("A"));
    b.connect(zero.pin("EQ"), rom_address.pin("6"));

    // output register
    let out_register = register(b, "OUT REG", 3200.0, 900.0, 8);
    b.connect(line(control::OUT_LOAD), out_register.pin("EN"));
    b.connect(accumulator.pin("Q"), out_register.pin("D"));

    // the matrix display: the accumulator addresses the pixel, the operand is its value
    let matrix = b.place("MATRIX", 3800.0, 250.0);
    b.width(matrix, 8);
    b.connect(clock_gated.clone(), matrix.pin("C"));
    let clearing = gate(
        b,
        "OR-2",
        "CLS",
        3500.0,
        -100.0,
        reset.pin("Q"),
        line(control::VIDEO_CLEAR),
    );
    b.connect(clearing, matrix.pin("CLR"));
    b.connect(line(control::VIDEO_WRITE), matrix.pin("WE"));
    b.connect(accumulator.pin("Q"), matrix.pin("A"));
    b.connect(operand.pin("Q"), matrix.pin("D"));

    // what to look at
    let out_display = b.place("BUS OUT", 3500.0, 900.0);
    b.connect(out_register.pin("Q"), out_display.pin("Q"));
    let pc_display = b.place("BUS OUT", -200.0, 900.0);
    b.connect(pc.pin("Q"), pc_display.pin("Q"));
    let accumulator_display = b.place("BUS OUT", 3200.0, 500.0);
    b.connect(accumulator.pin("Q"), accumulator_display.pin("Q"));
    let ir_display = b.place("BUS OUT", 650.0, 1000.0);
    b.connect(ir.pin("Q"), ir_display.pin("Q"));
    let operand_display = b.place("BUS OUT", 650.0, 1300.0);
    b.connect(operand.pin("Q"), operand_display.pin("Q"));
    let step_display = b.place("BUS OUT", -800.0, 550.0);
    b.width(step_display, 2);
    b.connect(step.pin("Q"), step_display.pin("Q"));
    let halted_light = b.place("LED", -900.0, -300.0);
    b.connect(halt_ff.pin("Q"), halted_light.pin("Q"));
    for (device, name) in [
        (clock, "CLOCK"),
        (reset, "RESET"),
        (out_display, "OUT"),
        (pc_display, "PC"),
        (accumulator_display, "A"),
        (ir_display, "IR"),
        (operand_display, "OPERAND"),
        (step_display, "STEP"),
        (halted_light, "HALTED"),
        (ram, "RAM"),
        (matrix, "SCREEN"),
    ] {
        b.name(device, name);
    }

    Cpu {
        ram,
        reset,
        out: out_display,
        halted: halted_light,
        pc: pc_display,
        accumulator: accumulator_display,
        matrix,
        clock,
    }
}
