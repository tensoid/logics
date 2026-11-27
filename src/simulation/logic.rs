//! Evaluation of builtin chips.

use bevy::prelude::*;

use crate::model::{
    devices::generic_chip::GenericChip,
    pin::{DevicePins, PinModel},
    signal::{Signal, SignalState, TrackedSignal},
};

/// The signal on a pin in the current and in the previous simulation step.
#[derive(Clone, Copy, Debug)]
pub struct PinSignal {
    pub previous: Signal,
    pub current: Signal,
}

impl PinSignal {
    fn rising_edge(self) -> bool {
        self.previous == Signal::Low && self.current == Signal::High
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct UnknownChip;

/// Computes the next signal of the output pin `Q` of a builtin chip.
///
/// `pin(label)` returns the signal of the chip's pin with that label.
/// Returns `Ok(None)` if the output keeps its signal (no clock edge or a pin is missing).
pub fn evaluate_chip(
    name: &str,
    pin: impl Fn(&str) -> Option<PinSignal>,
) -> Result<Option<Signal>, UnknownChip> {
    use Signal::*;

    let signal = |label: &str| pin(label).map(|pin| pin.current);
    let rising_clock = || pin("C").is_some_and(PinSignal::rising_edge);

    let next = match name {
        "AND-2" => signal("A").zip(signal("B")).map(|ab| match ab {
            (Conflict, _) | (_, Conflict) => Conflict,
            (High, High) => High,
            _ => Low,
        }),
        "NAND-2" => signal("A").zip(signal("B")).map(|ab| match ab {
            (Conflict, _) | (_, Conflict) => Conflict,
            (High, High) => Low,
            _ => High,
        }),
        "OR-2" => signal("A").zip(signal("B")).map(|ab| match ab {
            (Conflict, _) | (_, Conflict) => Conflict,
            (Low, Low) => Low,
            _ => High,
        }),
        "XOR-2" => signal("A").zip(signal("B")).map(|ab| match ab {
            (Conflict, _) | (_, Conflict) => Conflict,
            (Low, High) | (High, Low) => High,
            _ => Low,
        }),
        "NOT" => signal("A").map(Signal::negate),
        "JK-FF" if rising_clock() => {
            let q = signal("Q");
            signal("J").zip(signal("K")).zip(q).map(|(jk, q)| match jk {
                (Conflict, _) | (_, Conflict) => Conflict,
                (Low, Low) => q,
                (Low, High) => Low,
                (High, Low) => High,
                (High, High) => q.negate(),
            })
        }
        "D-FF" if rising_clock() => signal("D"),
        "T-FF" if rising_clock() => signal("T").zip(signal("Q")).map(|(t, q)| match t {
            Conflict => Conflict,
            Low => q,
            High => q.negate(),
        }),
        "JK-FF" | "D-FF" | "T-FF" => None,
        _ => return Err(UnknownChip),
    };

    Ok(next)
}

/// Evaluates all builtin chips and sets their output pins.
pub fn evaluate_builtin_chips(
    q_chips: Query<(&GenericChip, &DevicePins)>,
    q_pins: Query<&PinModel>,
    mut q_signals: Query<&mut SignalState>,
) {
    for (chip, pins) in q_chips.iter() {
        let pin = |label: &str| {
            let state = q_signals.get(pins.find(&q_pins, label)?).ok()?;
            Some(PinSignal {
                previous: state.get_previous_signal(),
                current: state.get_signal(),
            })
        };

        let next = match evaluate_chip(&chip.name, pin) {
            Ok(next) => next,
            Err(UnknownChip) => {
                warn_once!("Tried to evaluate unknown builtin chip: {}", chip.name);
                continue;
            }
        };

        let Some(next) = next else {
            continue;
        };

        let Some(output) = pins.find(&q_pins, "Q") else {
            continue;
        };

        if let Ok(mut state) = q_signals.get_mut(output) {
            state.set_signal_tracked(next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Signal::*;

    fn steady(signal: Signal) -> PinSignal {
        PinSignal {
            previous: signal,
            current: signal,
        }
    }

    fn eval(name: &str, pins: &[(&str, PinSignal)]) -> Option<Signal> {
        evaluate_chip(name, |label| {
            pins.iter()
                .find(|(l, _)| *l == label)
                .map(|(_, signal)| *signal)
        })
        .unwrap()
    }

    #[test]
    fn and_gate() {
        assert_eq!(
            eval("AND-2", &[("A", steady(High)), ("B", steady(High))]),
            Some(High)
        );
        assert_eq!(
            eval("AND-2", &[("A", steady(High)), ("B", steady(Low))]),
            Some(Low)
        );
        assert_eq!(
            eval("AND-2", &[("A", steady(Conflict)), ("B", steady(Low))]),
            Some(Conflict)
        );
    }

    #[test]
    fn missing_pin_keeps_output() {
        assert_eq!(eval("AND-2", &[("A", steady(High))]), None);
    }

    #[test]
    fn flip_flops_only_change_on_rising_clock_edge() {
        let rising = PinSignal {
            previous: Low,
            current: High,
        };
        assert_eq!(
            eval("D-FF", &[("C", steady(High)), ("D", steady(High))]),
            None
        );
        assert_eq!(
            eval("D-FF", &[("C", rising), ("D", steady(High))]),
            Some(High)
        );
        assert_eq!(
            eval(
                "T-FF",
                &[("C", rising), ("T", steady(High)), ("Q", steady(Low))]
            ),
            Some(High)
        );
        assert_eq!(
            eval(
                "JK-FF",
                &[
                    ("C", rising),
                    ("J", steady(High)),
                    ("K", steady(High)),
                    ("Q", steady(High))
                ]
            ),
            Some(Low)
        );
    }

    #[test]
    fn unknown_chip() {
        assert_eq!(evaluate_chip("FOO", |_| None), Err(UnknownChip));
    }
}
