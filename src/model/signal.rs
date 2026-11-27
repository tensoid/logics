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

/// The signal of a pin or wire in the current and in the previous simulation step.
#[derive(PartialEq, Clone, Debug, Default, Component, Reflect)]
#[type_path = "logics"]
#[reflect(Component, Default)]
pub struct SignalState {
    previous_signal: Signal,
    signal: Signal,
}

impl SignalState {
    pub fn get_previous_signal(&self) -> Signal {
        self.previous_signal
    }

    pub fn get_signal(&self) -> Signal {
        self.signal
    }

    /// Sets the signal, the current signal becomes the previous one.
    /// Returns `true` if the signal changed.
    pub fn set_signal(&mut self, signal: Signal) -> bool {
        self.previous_signal = self.signal;
        self.signal = signal;
        self.signal != self.previous_signal
    }
}

/// Sets a [`SignalState`] while only triggering change detection
/// when the signal actually changes, so `Changed<SignalState>` can be used to
/// react to signal changes.
pub trait TrackedSignal {
    fn set_signal_tracked(&mut self, signal: Signal);
}

impl TrackedSignal for Mut<'_, SignalState> {
    fn set_signal_tracked(&mut self, signal: Signal) {
        if self.bypass_change_detection().set_signal(signal) {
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
