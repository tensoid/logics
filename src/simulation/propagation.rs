//! Signal propagation through wires.

use bevy::{platform::collections::HashSet, prelude::*};
use std::collections::VecDeque;

use crate::model::{
    pin::PinModel,
    signal::{SignalState, TrackedSignal},
    wire::{pins_of_wire, wires_of_pin, EndOfWires, StartOfWires, WireEnd, WireModel, WireStart},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum SignalNode {
    Wire(Entity),
    Pin(Entity),
}

/// Propagates signals starting from all output pins using BFS.
/// The pushed signals are resolved afterwards by [`apply_signals`].
/// TODO: If different signals stack on a node, the latest one is propagated further.
/// This should probably result in a conflict signal state.
/// TODO: Optimize by only queueing changed output pins.
pub fn propagate_signals(
    q_pins: Query<(
        Entity,
        &PinModel,
        Option<&StartOfWires>,
        Option<&EndOfWires>,
    )>,
    q_wires: Query<(&WireStart, Option<&WireEnd>), With<WireModel>>,
    mut q_signals: Query<&mut SignalState>,
) {
    let mut visited: HashSet<SignalNode> = HashSet::new();
    let mut queue: VecDeque<SignalNode> = q_pins
        .iter()
        .filter(|(_, pin, ..)| pin.is_output())
        .map(|(pin, ..)| SignalNode::Pin(pin))
        .collect();

    while let Some(node) = queue.pop_front() {
        let Ok(signal) = q_signals.get(node.entity()).map(|s| s.get_latest_signal()) else {
            continue;
        };

        let neighbors: Vec<SignalNode> = match node {
            SignalNode::Pin(pin) => q_pins
                .get(pin)
                .map(|(_, _, starts, ends)| {
                    wires_of_pin(starts, ends).map(SignalNode::Wire).collect()
                })
                .unwrap_or_default(),
            SignalNode::Wire(wire) => q_wires
                .get(wire)
                .map(|(start, end)| pins_of_wire(start, end).map(SignalNode::Pin).collect())
                .unwrap_or_default(),
        };

        for neighbor in neighbors {
            if let Ok(mut state) = q_signals.get_mut(neighbor.entity()) {
                state.push_signal_untracked(signal);
            }

            if !visited.contains(&neighbor) {
                queue.push_back(neighbor);
            }
        }

        visited.insert(node);
    }
}

/// Resolves the final signal state after propagation, by checking the collected signals on every pin and wire.
pub fn apply_signals(mut q_signals: Query<&mut SignalState>) {
    for mut state in q_signals.iter_mut() {
        state.apply_signals_tracked();
    }
}

impl SignalNode {
    fn entity(self) -> Entity {
        match self {
            SignalNode::Wire(entity) | SignalNode::Pin(entity) => entity,
        }
    }
}
