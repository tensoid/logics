use bevy::prelude::*;

#[derive(PartialEq, Eq, Clone, Copy, Debug, Default, Reflect)]
#[type_path = "logics"]
pub enum Signal {
    #[default]
    Low,
    High,
    Conflict,
}

impl Signal {
    /// Negates the signal if its Low or High, otherwise keeps original signal.
    pub fn negate(self) -> Self {
        match self {
            Signal::High => Signal::Low,
            Signal::Low => Signal::High,
            Signal::Conflict => Signal::Conflict,
        }
    }
}

/// The value of a pin or wire: up to 64 bits, each of them low, high or in conflict.
/// A single bit pin or wire only uses bit 0.
#[derive(PartialEq, Eq, Clone, Copy, Debug, Default, Hash, Reflect)]
#[type_path = "logics"]
pub struct Value {
    /// The bits that are high.
    pub bits: u64,
    /// The bits that are in conflict, their bit in `bits` is not used.
    pub conflict: u64,
}

impl Value {
    pub const LOW: Self = Self {
        bits: 0,
        conflict: 0,
    };

    /// A single bit value.
    pub fn from_signal(signal: Signal) -> Self {
        Self::LOW.with_bit(0, signal)
    }

    /// The signal of bit `bit`.
    pub fn bit(self, bit: usize) -> Signal {
        match (self.conflict >> bit & 1, self.bits >> bit & 1) {
            (1, _) => Signal::Conflict,
            (_, 1) => Signal::High,
            _ => Signal::Low,
        }
    }

    /// The value with bit `bit` set to `signal`.
    pub fn with_bit(self, bit: usize, signal: Signal) -> Self {
        let mask = 1 << bit;
        let (high, conflict) = match signal {
            Signal::Low => (false, false),
            Signal::High => (true, false),
            Signal::Conflict => (false, true),
        };
        Self {
            bits: if high {
                self.bits | mask
            } else {
                self.bits & !mask
            },
            conflict: if conflict {
                self.conflict | mask
            } else {
                self.conflict & !mask
            },
        }
    }
}

/// The value of a pin or wire in the current and in the previous simulation step.
#[derive(PartialEq, Clone, Debug, Default, Component, Reflect)]
#[type_path = "logics"]
#[reflect(Component, Default)]
pub struct SignalState {
    previous: Value,
    current: Value,
}

impl SignalState {
    pub fn new(previous: Value, current: Value) -> Self {
        Self { previous, current }
    }

    pub fn get_value(&self) -> Value {
        self.current
    }

    pub fn get_previous_value(&self) -> Value {
        self.previous
    }

    /// The signal of a single bit pin or wire (bit 0).
    pub fn get_signal(&self) -> Signal {
        self.current.bit(0)
    }

    pub fn get_previous_signal(&self) -> Signal {
        self.previous.bit(0)
    }

    /// Sets the value, the current value becomes the previous one.
    /// Returns `true` if the value changed.
    pub fn set_value(&mut self, value: Value) -> bool {
        self.previous = self.current;
        self.current = value;
        self.current != self.previous
    }

    /// Sets the signal of a single bit pin or wire, see [`SignalState::set_value`].
    pub fn set_signal(&mut self, signal: Signal) -> bool {
        self.set_value(Value::from_signal(signal))
    }
}

/// Sets a [`SignalState`] while only triggering change detection
/// when the signal actually changes, so `Changed<SignalState>` can be used to
/// react to signal changes.
pub trait TrackedSignal {
    fn set_signal_tracked(&mut self, signal: Signal);
    fn set_value_tracked(&mut self, value: Value);
}

impl TrackedSignal for Mut<'_, SignalState> {
    fn set_signal_tracked(&mut self, signal: Signal) {
        self.set_value_tracked(Value::from_signal(signal));
    }

    fn set_value_tracked(&mut self, value: Value) {
        if self.bypass_change_detection().set_value(value) {
            self.set_changed();
        }
    }
}

/// The signal of a pin in the current and in the previous simulation step,
/// as seen by the logic of a chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PinSignal {
    pub previous: Signal,
    pub current: Signal,
}

impl PinSignal {
    /// A signal that did not change since the previous step.
    pub fn steady(signal: Signal) -> Self {
        Self {
            previous: signal,
            current: signal,
        }
    }

    /// Whether the signal changed from low to high in the last step.
    pub fn rising_edge(self) -> bool {
        self.previous == Signal::Low && self.current == Signal::High
    }
}

impl From<&SignalState> for PinSignal {
    fn from(state: &SignalState) -> Self {
        Self {
            previous: state.get_previous_signal(),
            current: state.get_signal(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_of_values() {
        let value = Value::LOW
            .with_bit(0, Signal::High)
            .with_bit(2, Signal::Conflict)
            .with_bit(3, Signal::High);
        assert_eq!(value.bit(0), Signal::High);
        assert_eq!(value.bit(1), Signal::Low);
        assert_eq!(value.bit(2), Signal::Conflict);
        assert_eq!(value.bit(3), Signal::High);
        assert_eq!(value.with_bit(3, Signal::Low).bit(3), Signal::Low);
        assert_eq!(
            Value::from_signal(Signal::High),
            Value {
                bits: 1,
                conflict: 0
            }
        );
    }
}
