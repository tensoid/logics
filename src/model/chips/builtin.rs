//! The builtin chips.

use crate::model::{
    chips::ChipDef,
    devices::device::DeviceCategory,
    signal::{PinSignal, Signal},
};

use Signal::*;

pub static AND_2: ChipDef = ChipDef {
    id: "AND-2",
    category: DeviceCategory::Gates,
    show_pin_labels: false,
    symbol: "&",
    inputs: &["B", "A"],
    outputs: &["Q"],
    bus_pins: &["B", "A", "Q"],
    default_width: 1,
    logic: |i, o| bitwise(i, o, |a, b| a && b),
};

pub static NAND_2: ChipDef = ChipDef {
    id: "NAND-2",
    category: DeviceCategory::Gates,
    show_pin_labels: false,
    symbol: "!&",
    inputs: &["B", "A"],
    outputs: &["Q"],
    bus_pins: &["B", "A", "Q"],
    default_width: 1,
    logic: |i, o| bitwise(i, o, |a, b| !(a && b)),
};

pub static OR_2: ChipDef = ChipDef {
    id: "OR-2",
    category: DeviceCategory::Gates,
    show_pin_labels: false,
    symbol: "|",
    inputs: &["B", "A"],
    outputs: &["Q"],
    bus_pins: &["B", "A", "Q"],
    default_width: 1,
    logic: |i, o| bitwise(i, o, |a, b| a || b),
};

pub static XOR_2: ChipDef = ChipDef {
    id: "XOR-2",
    category: DeviceCategory::Gates,
    show_pin_labels: false,
    symbol: "^",
    inputs: &["B", "A"],
    outputs: &["Q"],
    bus_pins: &["B", "A", "Q"],
    default_width: 1,
    logic: |i, o| bitwise(i, o, |a, b| a != b),
};

pub static NOT: ChipDef = ChipDef {
    id: "NOT",
    category: DeviceCategory::Gates,
    show_pin_labels: false,
    symbol: "!",
    inputs: &["A"],
    outputs: &["Q"],
    bus_pins: &["A", "Q"],
    default_width: 1,
    logic: |i, o| {
        for (output, input) in o.iter_mut().zip(i) {
            *output = input.current.negate();
        }
    },
};

/// JK flip-flop, triggered by the rising edge of the clock `C`.
pub static JK_FF: ChipDef = ChipDef {
    id: "JK-FF",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "JK",
    inputs: &["K", "C", "J"],
    outputs: &["Q"],
    bus_pins: &[],
    default_width: 1,
    logic: |i, o| {
        let [k, c, j] = [i[0], i[1], i[2]];
        if !c.rising_edge() {
            return;
        }
        o[0] = match (j.current, k.current) {
            (Conflict, _) | (_, Conflict) => Conflict,
            (Low, Low) => o[0],
            (Low, High) => Low,
            (High, Low) => High,
            (High, High) => o[0].negate(),
        };
    },
};

/// D flip-flop, triggered by the rising edge of the clock `C`.
pub static D_FF: ChipDef = ChipDef {
    id: "D-FF",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "D",
    inputs: &["C", "D"],
    outputs: &["Q"],
    bus_pins: &[],
    default_width: 1,
    logic: |i, o| {
        let [c, d] = [i[0], i[1]];
        if c.rising_edge() {
            o[0] = d.current;
        }
    },
};

/// T flip-flop, triggered by the rising edge of the clock `C`.
pub static T_FF: ChipDef = ChipDef {
    id: "T-FF",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "T",
    inputs: &["C", "T"],
    outputs: &["Q"],
    bus_pins: &[],
    default_width: 1,
    logic: |i, o| {
        let [c, t] = [i[0], i[1]];
        if !c.rising_edge() {
            return;
        }
        o[0] = match t.current {
            Conflict => Conflict,
            Low => o[0],
            High => o[0].negate(),
        };
    },
};

/// Always high.
pub static HIGH: ChipDef = ChipDef {
    id: "HIGH",
    category: DeviceCategory::InputOutput,
    show_pin_labels: false,
    symbol: "1",
    inputs: &[],
    outputs: &["Q"],
    bus_pins: &[],
    default_width: 1,
    logic: |_, o| o[0] = High,
};

/// Always low.
pub static LOW: ChipDef = ChipDef {
    id: "LOW",
    category: DeviceCategory::InputOutput,
    show_pin_labels: false,
    symbol: "0",
    inputs: &[],
    outputs: &["Q"],
    bus_pins: &[],
    default_width: 1,
    logic: |_, o| o[0] = Low,
};

/// Multiplexer: `Q` is `A` while the select input `S` is low, `B` while it is high.
pub static MUX_2: ChipDef = ChipDef {
    id: "MUX-2",
    category: DeviceCategory::Plexers,
    show_pin_labels: true,
    symbol: "M2",
    inputs: &["S", "B", "A"],
    outputs: &["Q"],
    bus_pins: &[],
    default_width: 1,
    logic: |i, o| {
        let [s, b, a] = [i[0], i[1], i[2]];
        o[0] = match s.current {
            Low => a.current,
            High => b.current,
            Conflict => Conflict,
        };
    },
};

/// Multiplexer with four data inputs, the select inputs `S0`, `S1` pick one of `D0` to `D3`.
pub static MUX_4: ChipDef = ChipDef {
    id: "MUX-4",
    category: DeviceCategory::Plexers,
    show_pin_labels: true,
    symbol: "M4",
    inputs: &["S0", "S1", "D0", "D1", "D2", "D3"],
    outputs: &["Q"],
    bus_pins: &[],
    default_width: 1,
    logic: |i, o| {
        o[0] = match value(&i[0..2]) {
            Some(selected) => i[2 + selected].current,
            None => Conflict,
        };
    },
};

/// Decoder: of the outputs `Q0` to `Q3`, the one numbered by `A0`, `A1` is high.
pub static DEC_2: ChipDef = ChipDef {
    id: "DEC-2",
    category: DeviceCategory::Plexers,
    show_pin_labels: true,
    symbol: "D2",
    inputs: &["A0", "A1"],
    outputs: &["Q0", "Q1", "Q2", "Q3"],
    bus_pins: &[],
    default_width: 1,
    logic: |i, o| {
        let selected = value(i);
        for (index, output) in o.iter_mut().enumerate() {
            *output = match selected {
                Some(selected) if selected == index => High,
                Some(_) => Low,
                None => Conflict,
            };
        }
    },
};

/// Decoder with enable, like the 74HC138: while `EN` is high, of the outputs `Q0` to `Q7`
/// the one numbered by `A0` to `A2` is high. While `EN` is low all of them are low.
pub static DEC_3: ChipDef = ChipDef {
    id: "DEC-3",
    category: DeviceCategory::Plexers,
    show_pin_labels: true,
    symbol: "D3",
    inputs: &["EN", "A0", "A1", "A2"],
    outputs: &["Q0", "Q1", "Q2", "Q3", "Q4", "Q5", "Q6", "Q7"],
    bus_pins: &[],
    default_width: 1,
    logic: |i, o| {
        let selected = match i[0].current {
            Low => return o.fill(Low),
            Conflict => return o.fill(Conflict),
            High => value(&i[1..]),
        };
        for (index, output) in o.iter_mut().enumerate() {
            *output = match selected {
                Some(selected) if selected == index => High,
                Some(_) => Low,
                None => Conflict,
            };
        }
    },
};

/// 4 bit register: stores `D0` to `D3` on the rising edge of the clock `C`.
pub static REG_4: ChipDef = ChipDef {
    id: "REG-4",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "R4",
    inputs: &["C", "D0", "D1", "D2", "D3"],
    outputs: &["Q0", "Q1", "Q2", "Q3"],
    bus_pins: &[],
    default_width: 1,
    logic: |i, o| {
        if i[0].rising_edge() {
            for (output, input) in o.iter_mut().zip(&i[1..]) {
                *output = input.current;
            }
        }
    },
};

/// 4 bit counter: counts up on the rising edge of the clock `C`, from 15 back to 0.
/// While `R` is high it is reset to 0.
pub static CNT_4: ChipDef = ChipDef {
    id: "CNT-4",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "C4",
    inputs: &["R", "C"],
    outputs: &["Q0", "Q1", "Q2", "Q3"],
    bus_pins: &[],
    default_width: 1,
    logic: |i, o| {
        let [reset, clock] = [i[0], i[1]];
        let count = match (reset.current, clock.rising_edge()) {
            (High, _) => 0,
            (Conflict, _) => return o.fill(Conflict),
            (Low, false) => return,
            // a counter in conflict starts over
            (Low, true) => value_of(o).map_or(0, |count| (count + 1) % 16),
        };
        write_value(o, count);
    },
};

/// Bus register: stores the bus `D` on the rising edge of the clock `C`.
pub static BUS_REG: ChipDef = ChipDef {
    id: "BUS REG",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "RB",
    inputs: &["C", "D"],
    outputs: &["Q"],
    bus_pins: &["D", "Q"],
    default_width: 8,
    logic: |i, o| {
        if i[0].rising_edge() {
            for (output, input) in o.iter_mut().zip(&i[1..]) {
                *output = input.current;
            }
        }
    },
};

/// Bus counter: counts up on the rising edge of the clock `C`, wraps around at its width.
/// While `R` is high it is reset to 0.
pub static BUS_CNT: ChipDef = ChipDef {
    id: "BUS CNT",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "CB",
    inputs: &["R", "C"],
    outputs: &["Q"],
    bus_pins: &["Q"],
    default_width: 8,
    logic: |i, o| {
        let [reset, clock] = [i[0], i[1]];
        let count = match (reset.current, clock.rising_edge()) {
            (High, _) => 0,
            (Conflict, _) => return o.fill(Conflict),
            (Low, false) => return,
            (Low, true) => value_of(o).map_or(0, |count| count.wrapping_add(1)),
        };
        write_value(o, count);
    },
};

/// Bus register with enable and clear, like the 74HC377: stores the bus `D` on the rising edge
/// of the clock `C` while `EN` is high, otherwise keeps its value. While `CLR` is high it is 0.
pub static BUS_REG_EN: ChipDef = ChipDef {
    id: "BUS REG EN",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "RE",
    inputs: &["CLR", "EN", "C", "D"],
    outputs: &["Q"],
    bus_pins: &["D", "Q"],
    default_width: 8,
    logic: |i, o| {
        let [clear, enable, clock] = [i[0], i[1], i[2]];
        match (clear.current, enable.current, clock.rising_edge()) {
            (High, ..) => o.fill(Low),
            (Conflict, ..) => o.fill(Conflict),
            (Low, _, false) | (Low, Low, true) => {}
            (Low, Conflict, true) => o.fill(Conflict),
            (Low, High, true) => {
                for (output, input) in o.iter_mut().zip(&i[3..]) {
                    *output = input.current;
                }
            }
        }
    },
};

/// Loadable bus counter, like the 74HC161: on the rising edge of the clock `C` it loads the
/// bus `D` while `LD` is high, otherwise it counts up while `EN` is high (wrapping around at its
/// width). While `CLR` is high it is 0. The carry `CO` is high while it counts and is at its
/// highest value, to chain counters.
pub static BUS_CNT_LD: ChipDef = ChipDef {
    id: "BUS CNT LD",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "CL",
    inputs: &["CLR", "LD", "EN", "C", "D"],
    outputs: &["CO", "Q"],
    bus_pins: &["D", "Q"],
    default_width: 8,
    logic: |i, o| {
        let [clear, load, enable, clock] = [i[0], i[1], i[2], i[3]];
        let width = o.len() - 1;
        let mask = (1usize << width) - 1;
        let (carry, count) = o.split_at_mut(1);
        match (clear.current, load.current, enable.current) {
            (High, ..) => write_value(count, 0),
            (Conflict, ..) | (Low, Conflict, _) => count.fill(Conflict),
            (Low, High, _) if clock.rising_edge() => {
                for (output, input) in count.iter_mut().zip(&i[4..]) {
                    *output = input.current;
                }
            }
            (Low, Low, Conflict) if clock.rising_edge() => count.fill(Conflict),
            (Low, Low, High) if clock.rising_edge() => {
                // a counter in conflict starts over
                let next = value_of(count).map_or(0, |value| (value + 1) & mask);
                write_value(count, next);
            }
            _ => {}
        }
        carry[0] = match (enable.current, value_of(count)) {
            (Conflict, _) | (_, None) => Conflict,
            (High, Some(value)) if value == mask => High,
            _ => Low,
        };
    },
};

/// Bus multiplexer: `Q` is the bus `A` while `S` is low, `B` while it is high.
pub static BUS_MUX: ChipDef = ChipDef {
    id: "BUS MUX",
    category: DeviceCategory::Plexers,
    show_pin_labels: true,
    symbol: "MB",
    inputs: &["S", "B", "A"],
    outputs: &["Q"],
    bus_pins: &["B", "A", "Q"],
    default_width: 8,
    logic: |i, o| {
        let width = o.len();
        let (b, a) = (&i[1..1 + width], &i[1 + width..]);
        for (bit, output) in o.iter_mut().enumerate() {
            *output = match i[0].current {
                Low => a[bit].current,
                High => b[bit].current,
                Conflict => Conflict,
            };
        }
    },
};

/// Adder: `S` is `A + B + CIN`, `COUT` is the carry out of the highest bit.
pub static ADD: ChipDef = ChipDef {
    id: "ADD",
    category: DeviceCategory::Arithmetic,
    show_pin_labels: true,
    symbol: "+",
    inputs: &["CIN", "B", "A"],
    outputs: &["COUT", "S"],
    bus_pins: &["B", "A", "S"],
    default_width: 8,
    logic: |i, o| {
        let width = o.len() - 1;
        let (b, a) = (value(&i[1..1 + width]), value(&i[1 + width..]));
        let carry_in = value(&i[..1]);
        let (Some(a), Some(b), Some(carry_in)) = (a, b, carry_in) else {
            return o.fill(Conflict);
        };
        let sum = a + b + carry_in;
        write_value(&mut o[1..], sum);
        o[0] = match sum >> width & 1 {
            1 => High,
            _ => Low,
        };
    },
};

/// Comparator: one of `LT`, `EQ` and `GT` is high, for `A` less than, equal to or greater than `B`.
pub static CMP: ChipDef = ChipDef {
    id: "CMP",
    category: DeviceCategory::Arithmetic,
    show_pin_labels: true,
    symbol: "<>",
    inputs: &["B", "A"],
    outputs: &["LT", "EQ", "GT"],
    bus_pins: &["B", "A"],
    default_width: 8,
    logic: |i, o| {
        let width = i.len() / 2;
        let (Some(b), Some(a)) = (value(&i[..width]), value(&i[width..])) else {
            return o.fill(Conflict);
        };
        let order = a.cmp(&b);
        for (output, wanted) in o.iter_mut().zip([
            std::cmp::Ordering::Less,
            std::cmp::Ordering::Equal,
            std::cmp::Ordering::Greater,
        ]) {
            *output = if order == wanted { High } else { Low };
        }
    },
};

/// The number the signals encode, the first one is bit 0. `None` if one is in conflict.
fn value_of(signals: &[Signal]) -> Option<usize> {
    signals
        .iter()
        .enumerate()
        .try_fold(0, |value, (bit, signal)| match signal {
            Low => Some(value),
            High => Some(value | 1 << bit),
            Conflict => None,
        })
}

/// The number on input pins, see [`value_of`].
fn value(inputs: &[PinSignal]) -> Option<usize> {
    let signals: Vec<Signal> = inputs.iter().map(|input| input.current).collect();
    value_of(&signals)
}

/// Writes `value` onto the signals, the first one is bit 0.
fn write_value(signals: &mut [Signal], value: usize) {
    for (bit, signal) in signals.iter_mut().enumerate() {
        *signal = match value >> bit & 1 {
            1 => High,
            _ => Low,
        };
    }
}

/// A two input gate on every bit of its inputs `B` and `A` (each as wide as the output).
fn bitwise(i: &[PinSignal], o: &mut [Signal], f: fn(bool, bool) -> bool) {
    let width = o.len();
    for (bit, output) in o.iter_mut().enumerate() {
        *output = gate(i[bit].current, i[width + bit].current, f);
    }
}

/// A two input gate, any conflicting input results in a conflict.
fn gate(a: Signal, b: Signal, f: fn(bool, bool) -> bool) -> Signal {
    match (a, b) {
        (Conflict, _) | (_, Conflict) => Conflict,
        _ => match f(a == High, b == High) {
            true => High,
            false => Low,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::signal::PinSignal;

    /// Runs the logic of a single output chip.
    fn eval(chip: &ChipDef, inputs: &[PinSignal], output: Signal) -> Signal {
        let mut outputs = [output];
        (chip.logic)(inputs, &mut outputs);
        outputs[0]
    }

    const BUILTIN_CHIPS: &[&ChipDef] = &[
        &AND_2,
        &NAND_2,
        &OR_2,
        &XOR_2,
        &NOT,
        &JK_FF,
        &D_FF,
        &T_FF,
        &HIGH,
        &LOW,
        &MUX_2,
        &MUX_4,
        &DEC_2,
        &DEC_3,
        &REG_4,
        &CNT_4,
        &BUS_REG,
        &BUS_REG_EN,
        &BUS_CNT,
        &BUS_CNT_LD,
        &BUS_MUX,
        &ADD,
        &CMP,
    ];

    /// Runs the logic of a chip.
    fn eval_all(chip: &ChipDef, inputs: &[PinSignal], outputs: &[Signal]) -> Vec<Signal> {
        let mut outputs = outputs.to_vec();
        (chip.logic)(inputs, &mut outputs);
        outputs
    }

    #[test]
    fn plexers() {
        // MUX-2: inputs S, B, A
        assert_eq!(eval(&MUX_2, &[s(Low), s(Low), s(High)], Low), High);
        assert_eq!(eval(&MUX_2, &[s(High), s(Low), s(High)], High), Low);
        assert_eq!(eval(&MUX_2, &[s(Conflict), s(Low), s(Low)], Low), Conflict);
        // MUX-4: inputs S0, S1, D0..D3, select 2 picks D2
        let d = [s(Low), s(Low), s(High), s(Low)];
        let select_2 = [s(Low), s(High)];
        let inputs: Vec<PinSignal> = select_2.iter().chain(&d).copied().collect();
        assert_eq!(eval(&MUX_4, &inputs, Low), High);
        // DEC-2: A0 high, A1 high selects Q3
        assert_eq!(
            eval_all(&DEC_2, &[s(High), s(High)], &[Low; 4]),
            [Low, Low, Low, High]
        );
    }

    #[test]
    fn registers_and_counters() {
        // REG-4: stores on the rising edge only
        let data = [s(High), s(Low), s(High), s(High)];
        let clocked: Vec<PinSignal> = [RISING].iter().chain(&data).copied().collect();
        assert_eq!(
            eval_all(&REG_4, &clocked, &[Low; 4]),
            [High, Low, High, High]
        );
        let steady: Vec<PinSignal> = [s(High)].iter().chain(&data).copied().collect();
        assert_eq!(eval_all(&REG_4, &steady, &[Low; 4]), [Low; 4]);

        // CNT-4: inputs R, C
        let count = |outputs: &[Signal]| eval_all(&CNT_4, &[s(Low), RISING], outputs);
        assert_eq!(count(&[Low; 4]), [High, Low, Low, Low]);
        assert_eq!(count(&[High, High, Low, Low]), [Low, Low, High, Low]);
        assert_eq!(count(&[High; 4]), [Low; 4], "15 + 1 wraps around");
        assert_eq!(
            eval_all(&CNT_4, &[s(High), RISING], &[High; 4]),
            [Low; 4],
            "reset"
        );
    }

    /// The signals of `value` with `width` bits, bit 0 first.
    fn bits(value: usize, width: usize) -> Vec<PinSignal> {
        (0..width)
            .map(|bit| s(if value >> bit & 1 == 1 { High } else { Low }))
            .collect()
    }

    fn number(signals: &[Signal]) -> usize {
        value_of(signals).unwrap()
    }

    #[test]
    fn arithmetic() {
        // ADD with 8 bits: inputs CIN, B, A, outputs COUT, S
        let add = |a: usize, b: usize, carry: usize| {
            let inputs: Vec<PinSignal> = bits(carry, 1)
                .into_iter()
                .chain(bits(b, 8))
                .chain(bits(a, 8))
                .collect();
            let outputs = eval_all(&ADD, &inputs, &[Low; 9]);
            (number(&outputs[1..]), outputs[0] == High)
        };
        assert_eq!(add(100, 120, 0), (220, false));
        assert_eq!(add(200, 100, 1), (45, true));

        // CMP: inputs B, A, outputs LT, EQ, GT
        let compare = |a: usize, b: usize| {
            let inputs: Vec<PinSignal> = bits(b, 8).into_iter().chain(bits(a, 8)).collect();
            eval_all(&CMP, &inputs, &[Low; 3])
        };
        assert_eq!(compare(3, 7), [High, Low, Low]);
        assert_eq!(compare(7, 7), [Low, High, Low]);
        assert_eq!(compare(9, 7), [Low, Low, High]);

        // BUS CNT with 4 bits wraps at 16
        let counted = eval_all(&BUS_CNT, &[s(Low), RISING], &[High; 4]);
        assert_eq!(number(&counted), 0);
    }

    #[test]
    fn bus_multiplexer_and_register() {
        // BUS MUX with 4 bits: inputs S, B, A
        let mux = |select| {
            let inputs: Vec<PinSignal> = [s(select)]
                .into_iter()
                .chain(bits(5, 4))
                .chain(bits(10, 4))
                .collect();
            number(&eval_all(&BUS_MUX, &inputs, &[Low; 4]))
        };
        assert_eq!(mux(Low), 10);
        assert_eq!(mux(High), 5);

        // BUS REG with 4 bits: inputs C, D
        let inputs: Vec<PinSignal> = [RISING].into_iter().chain(bits(9, 4)).collect();
        assert_eq!(number(&eval_all(&BUS_REG, &inputs, &[Low; 4])), 9);
    }

    #[test]
    fn decoder_with_enable() {
        // DEC-3: inputs EN, A0, A1, A2; 6 selects Q6
        let six = [s(High), s(Low), s(High), s(High)];
        let outputs = eval_all(&DEC_3, &six, &[Low; 8]);
        assert_eq!(outputs.iter().position(|&q| q == High), Some(6));
        assert_eq!(outputs.iter().filter(|&&q| q == High).count(), 1);
        let disabled = [s(Low), s(Low), s(High), s(High)];
        assert_eq!(eval_all(&DEC_3, &disabled, &[High; 8]), [Low; 8]);
    }

    #[test]
    fn register_with_enable() {
        // BUS REG EN with 4 bits: inputs CLR, EN, C, D
        let register = |clear, enable, clock, stored| {
            let inputs: Vec<PinSignal> = [s(clear), s(enable), clock]
                .into_iter()
                .chain(bits(9, 4))
                .collect();
            let stored: Vec<Signal> = bits(stored, 4).iter().map(|b| b.current).collect();
            number(&eval_all(&BUS_REG_EN, &inputs, &stored))
        };
        assert_eq!(register(Low, High, RISING, 3), 9, "loads");
        assert_eq!(register(Low, Low, RISING, 3), 3, "keeps while disabled");
        assert_eq!(
            register(Low, High, s(High), 3),
            3,
            "only on the rising edge"
        );
        assert_eq!(register(High, High, RISING, 3), 0, "clears");
    }

    #[test]
    fn loadable_counter() {
        // BUS CNT LD with 4 bits: inputs CLR, LD, EN, C, D, outputs CO, Q
        let counter = |clear, load, enable, stored| {
            let inputs: Vec<PinSignal> = [s(clear), s(load), s(enable), RISING]
                .into_iter()
                .chain(bits(9, 4))
                .collect();
            let outputs: Vec<Signal> = [Low]
                .into_iter()
                .chain(bits(stored, 4).iter().map(|b| b.current))
                .collect();
            let outputs = eval_all(&BUS_CNT_LD, &inputs, &outputs);
            (number(&outputs[1..]), outputs[0] == High)
        };
        assert_eq!(counter(Low, Low, High, 3), (4, false), "counts");
        assert_eq!(
            counter(Low, Low, Low, 3),
            (3, false),
            "keeps while disabled"
        );
        assert_eq!(counter(Low, High, High, 3), (9, false), "loading wins");
        assert_eq!(counter(Low, Low, High, 14), (15, true), "carry at 15");
        assert_eq!(counter(Low, Low, High, 15), (0, false), "wraps around");
        assert_eq!(counter(High, High, High, 7), (0, false), "clears");
    }

    #[test]
    fn gates_work_on_every_bit_of_a_bus() {
        // AND with 4 bits: inputs B, A
        let inputs: Vec<PinSignal> = bits(0b1100, 4).into_iter().chain(bits(0b1010, 4)).collect();
        assert_eq!(number(&eval_all(&AND_2, &inputs, &[Low; 4])), 0b1000);
        assert_eq!(number(&eval_all(&XOR_2, &inputs, &[Low; 4])), 0b0110);
        assert_eq!(number(&eval_all(&NOT, &bits(0b0101, 4), &[Low; 4])), 0b1010);
    }

    #[test]
    fn constants() {
        assert_eq!(eval(&HIGH, &[], Low), High);
        assert_eq!(eval(&LOW, &[], High), Low);
    }

    const RISING: PinSignal = PinSignal {
        previous: Low,
        current: High,
    };

    fn s(signal: Signal) -> PinSignal {
        PinSignal::steady(signal)
    }

    #[test]
    fn gates() {
        assert_eq!(eval(&AND_2, &[s(High), s(High)], Low), High);
        assert_eq!(eval(&AND_2, &[s(High), s(Low)], Low), Low);
        assert_eq!(eval(&AND_2, &[s(Conflict), s(Low)], Low), Conflict);
        assert_eq!(eval(&NAND_2, &[s(High), s(High)], Low), Low);
        assert_eq!(eval(&OR_2, &[s(Low), s(High)], Low), High);
        assert_eq!(eval(&XOR_2, &[s(High), s(High)], Low), Low);
        assert_eq!(eval(&XOR_2, &[s(Low), s(High)], Low), High);
        assert_eq!(eval(&NOT, &[s(Low)], Low), High);
    }

    #[test]
    fn flip_flops_only_change_on_rising_clock_edge() {
        // D-FF: inputs C, D
        assert_eq!(eval(&D_FF, &[s(High), s(High)], Low), Low);
        assert_eq!(eval(&D_FF, &[RISING, s(High)], Low), High);
        // T-FF: inputs C, T
        assert_eq!(eval(&T_FF, &[RISING, s(High)], Low), High);
        assert_eq!(eval(&T_FF, &[RISING, s(Low)], High), High);
        assert_eq!(eval(&T_FF, &[s(High), s(High)], Low), Low);
        // JK-FF: inputs K, C, J
        assert_eq!(eval(&JK_FF, &[s(High), RISING, s(High)], High), Low);
        assert_eq!(eval(&JK_FF, &[s(Low), RISING, s(High)], Low), High);
        assert_eq!(eval(&JK_FF, &[s(High), RISING, s(Low)], High), Low);
    }

    #[test]
    fn chip_definitions_are_consistent() {
        let mut ids: Vec<&str> = BUILTIN_CHIPS.iter().map(|chip| chip.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), BUILTIN_CHIPS.len(), "chip ids must be unique");

        // every chip must accept its declared number of pins
        for chip in BUILTIN_CHIPS {
            let inputs = vec![s(Low); chip.inputs.len()];
            let mut outputs = vec![Low; chip.outputs.len()];
            (chip.logic)(&inputs, &mut outputs);
        }
    }
}
