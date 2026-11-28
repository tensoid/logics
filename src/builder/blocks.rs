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
