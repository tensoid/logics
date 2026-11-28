//! One simulation step over the [`Netlist`].

use bevy::prelude::*;

use crate::{
    model::signal::{PinSignal, Signal},
    simulation::netlist::Netlist,
};

/// Computes the outputs of all chips from their inputs.
///
/// Inputs are the signals of the nets of the last tick, outputs go to the drive slots,
/// the nets get them in [`resolve_nets`]. So a signal passes one chip per tick.
pub fn evaluate_chips(mut netlist: ResMut<Netlist>) {
    let netlist = &mut *netlist;
    let mut inputs: Vec<PinSignal> = Vec::new();
    let mut outputs: Vec<Signal> = Vec::new();

    for chip in netlist.chips.iter() {
        inputs.clear();
        inputs.extend(chip.inputs.iter().map(|&slot| PinSignal {
            previous: netlist.previous[slot],
            current: netlist.current[slot],
        }));

        outputs.clear();
        outputs.extend(chip.outputs.iter().map(|&slot| netlist.drive_current[slot]));

        (chip.logic)(&inputs, &mut outputs);

        for (&slot, &signal) in chip.outputs.iter().zip(outputs.iter()) {
            netlist.drive_previous[slot] = netlist.drive_current[slot];
            netlist.drive_current[slot] = signal;
        }
    }
}

/// Sets the signal of every slot (net bit) from the output pins driving it.
///
/// A slot without drivers is low, a slot whose drivers disagree is in conflict,
/// as well as the slots of nets with an error.
pub fn resolve_nets(mut netlist: ResMut<Netlist>) {
    let netlist = &mut *netlist;
    for slot in 0..netlist.current.len() {
        let signal = match netlist.slot_errors[slot] {
            true => Signal::Conflict,
            false => resolve(
                netlist.slot_drivers[slot]
                    .iter()
                    .map(|&drive| netlist.drive_current[drive]),
            ),
        };
        netlist.previous[slot] = netlist.current[slot];
        netlist.current[slot] = signal;
    }
    netlist.changed = true;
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
