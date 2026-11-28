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

/// Reads and writes every memory. Like chips, memories see the nets of the last tick:
/// a RAM stores its data on the rising edge of its clock while write enable is high,
/// the output shows the word at the address (after the write). A matrix is cleared while
/// its `CLR` is high.
pub fn evaluate_memories(mut netlist: ResMut<Netlist>) {
    let netlist = &mut *netlist;
    let number = |slots: &[usize], signals: &[Signal]| -> Option<u64> {
        slots
            .iter()
            .enumerate()
            .try_fold(0, |value, (bit, &slot)| match signals[slot] {
                Signal::Low => Some(value),
                Signal::High => Some(value | 1 << bit),
                Signal::Conflict => None,
            })
    };

    for memory in netlist.memories.iter_mut() {
        if memory
            .clear
            .is_some_and(|clear| netlist.current[clear] == Signal::High)
        {
            if memory.words.iter().any(|&word| word != 0) {
                memory.words.fill(0);
                memory.written = true;
            }
            continue;
        }
        let address = number(&memory.address, &netlist.current)
            .map(|address| address as usize)
            .filter(|&address| address < memory.words.len());

        if let (Some((write_enable, clock)), Some(address)) = (memory.write, address) {
            let rising =
                netlist.previous[clock] == Signal::Low && netlist.current[clock] == Signal::High;
            if rising && netlist.current[write_enable] == Signal::High {
                if let Some(data) = number(&memory.data, &netlist.current) {
                    memory.words[address] = data;
                    memory.written = true;
                }
            }
        }

        let word = address.map(|address| memory.words[address]);
        for (bit, &slot) in memory.output.iter().enumerate() {
            netlist.drive_previous[slot] = netlist.drive_current[slot];
            netlist.drive_current[slot] = match word {
                Some(word) if word >> bit & 1 == 1 => Signal::High,
                Some(_) => Signal::Low,
                None => Signal::Conflict,
            };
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
