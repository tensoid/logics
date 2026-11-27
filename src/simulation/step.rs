//! One simulation step over the [`Netlist`].

use bevy::prelude::*;

use crate::{
    model::signal::{PinSignal, Signal, SignalState, TrackedSignal},
    simulation::netlist::Netlist,
};

/// Computes the outputs of all chips from their inputs.
pub fn evaluate_chips(netlist: Res<Netlist>, mut q_signals: Query<&mut SignalState>) {
    let mut inputs: Vec<PinSignal> = Vec::new();
    let mut outputs: Vec<Signal> = Vec::new();

    for chip in netlist.chips.iter() {
        inputs.clear();
        inputs.extend(chip.inputs.iter().map(|&pin| {
            q_signals
                .get(pin)
                .map(PinSignal::from)
                .unwrap_or(PinSignal::steady(Signal::Low))
        }));

        outputs.clear();
        outputs.extend(chip.outputs.iter().map(|&pin| {
            q_signals
                .get(pin)
                .map(|state| state.get_signal())
                .unwrap_or_default()
        }));

        (chip.logic)(&inputs, &mut outputs);

        for (&pin, &signal) in chip.outputs.iter().zip(outputs.iter()) {
            if let Ok(mut state) = q_signals.get_mut(pin) {
                state.set_signal_tracked(signal);
            }
        }
    }
}

/// Sets the signal of every net on its input pins and wires.
///
/// A net without drivers is low, a net whose drivers disagree is in conflict.
pub fn resolve_nets(netlist: Res<Netlist>, mut q_signals: Query<&mut SignalState>) {
    for net in netlist.nets.iter() {
        let signal = resolve(
            net.drivers
                .iter()
                .filter_map(|&pin| q_signals.get(pin).ok().map(|state| state.get_signal())),
        );

        for &entity in net.readers.iter().chain(net.wires.iter()) {
            if let Ok(mut state) = q_signals.get_mut(entity) {
                state.set_signal_tracked(signal);
            }
        }
    }
}

/// The signal of a net driven by the given signals.
pub fn resolve(mut drivers: impl Iterator<Item = Signal>) -> Signal {
    let Some(first) = drivers.next() else {
        return Signal::Low;
    };

    match drivers.all(|signal| signal == first) {
        true => first,
        false => Signal::Conflict,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Signal::*;

    #[test]
    fn net_resolution() {
        assert_eq!(resolve([].into_iter()), Low);
        assert_eq!(resolve([High].into_iter()), High);
        assert_eq!(resolve([High, High].into_iter()), High);
        assert_eq!(resolve([High, Low].into_iter()), Conflict);
    }
}
