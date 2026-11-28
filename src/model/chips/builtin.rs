//! The builtin chips.

use crate::model::{chips::ChipDef, devices::device::DeviceCategory, signal::Signal};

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

    const BUILTIN_CHIPS: &[&ChipDef] =
        &[&AND_2, &NAND_2, &OR_2, &XOR_2, &NOT, &JK_FF, &D_FF, &T_FF];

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
