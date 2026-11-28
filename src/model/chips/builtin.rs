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
    logic: |i, o| o[0] = gate(i[0].current, i[1].current, |a, b| a && b),
};

pub static NAND_2: ChipDef = ChipDef {
    id: "NAND-2",
    category: DeviceCategory::Gates,
    show_pin_labels: false,
    symbol: "!&",
    inputs: &["B", "A"],
    outputs: &["Q"],
    logic: |i, o| o[0] = gate(i[0].current, i[1].current, |a, b| !(a && b)),
};

pub static OR_2: ChipDef = ChipDef {
    id: "OR-2",
    category: DeviceCategory::Gates,
    show_pin_labels: false,
    symbol: "|",
    inputs: &["B", "A"],
    outputs: &["Q"],
    logic: |i, o| o[0] = gate(i[0].current, i[1].current, |a, b| a || b),
};

pub static XOR_2: ChipDef = ChipDef {
    id: "XOR-2",
    category: DeviceCategory::Gates,
    show_pin_labels: false,
    symbol: "^",
    inputs: &["B", "A"],
    outputs: &["Q"],
    logic: |i, o| o[0] = gate(i[0].current, i[1].current, |a, b| a != b),
};

pub static NOT: ChipDef = ChipDef {
    id: "NOT",
    category: DeviceCategory::Gates,
    show_pin_labels: false,
    symbol: "!",
    inputs: &["A"],
    outputs: &["Q"],
    logic: |i, o| o[0] = i[0].current.negate(),
};

/// JK flip-flop, triggered by the rising edge of the clock `C`.
pub static JK_FF: ChipDef = ChipDef {
    id: "JK-FF",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "JK",
    inputs: &["K", "C", "J"],
    outputs: &["Q"],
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

/// 4 bit register: stores `D0` to `D3` on the rising edge of the clock `C`.
pub static REG_4: ChipDef = ChipDef {
    id: "REG-4",
    category: DeviceCategory::FlipFlops,
    show_pin_labels: true,
    symbol: "R4",
    inputs: &["C", "D0", "D1", "D2", "D3"],
    outputs: &["Q0", "Q1", "Q2", "Q3"],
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
        &AND_2, &NAND_2, &OR_2, &XOR_2, &NOT, &JK_FF, &D_FF, &T_FF, &HIGH, &LOW, &MUX_2, &MUX_4,
        &DEC_2, &REG_4, &CNT_4,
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
