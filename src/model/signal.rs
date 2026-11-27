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

/// The signal on a pin or wire.
///
/// Signals pushed during propagation are collected in `next_signals`
/// and resolved by [`SignalState::apply_signals`].
#[derive(PartialEq, Clone, Debug, Default, Component, Reflect)]
#[type_path = "logics"]
#[reflect(Component, Default)]
pub struct SignalState {
    previous_signal: Signal,
    signal: Signal,
    next_signals: Vec<Signal>,
}

impl SignalState {
    pub fn get_previous_signal(&self) -> Signal {
        self.previous_signal
    }

    pub fn get_signal(&self) -> Signal {
        self.signal
    }

    pub fn get_latest_signal(&self) -> Signal {
        self.next_signals.last().copied().unwrap_or(self.signal)
    }

    /// Sets the signal immediately. Returns `true` if the signal changed.
    pub fn set_signal(&mut self, signal: Signal) -> bool {
        self.next_signals.clear();
        self.next_signals.push(signal);
        self.apply_signals()
    }

    pub fn push_signal(&mut self, signal: Signal) {
        self.next_signals.push(signal);
    }

    /// Resolves the pushed signals, different signals result in a conflict.
    /// Returns `true` if the signal changed.
    pub fn apply_signals(&mut self) -> bool {
        let Some(&first) = self.next_signals.first() else {
            return false;
        };

        self.previous_signal = self.signal;
        self.signal = match self.next_signals.iter().all(|&signal| signal == first) {
            true => first,
            false => Signal::Conflict,
        };
        self.next_signals.clear();

        self.signal != self.previous_signal
    }
}

/// Updates a [`SignalState`] while only triggering change detection
/// when the resolved signal actually changes, so `Changed<SignalState>` can be used to
/// react to signal changes.
pub trait TrackedSignal {
    fn set_signal_tracked(&mut self, signal: Signal);
    fn push_signal_untracked(&mut self, signal: Signal);
    fn apply_signals_tracked(&mut self);
}

impl TrackedSignal for Mut<'_, SignalState> {
    fn set_signal_tracked(&mut self, signal: Signal) {
        if self.bypass_change_detection().set_signal(signal) {
            self.set_changed();
        }
    }

    fn push_signal_untracked(&mut self, signal: Signal) {
        self.bypass_change_detection().push_signal(signal);
    }

    fn apply_signals_tracked(&mut self) {
        if self.bypass_change_detection().apply_signals() {
            self.set_changed();
        }
    }
}
