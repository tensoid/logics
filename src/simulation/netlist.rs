//! The netlist: the circuit compiled into a form that is fast to simulate.
//!
//! Every bit of a net (pins connected by wires) is a *slot* with a current and a previous signal.
//! Every bit of an output pin is a *drive* slot, the signal the pin puts on its net.
//! Chips read the slots of the nets at their inputs and write the drive slots of their outputs,
//! then every net resolves the drives of its output pins (see [`crate::simulation::step`]).
//! The simulation only works on these slots, it does not look at entities.
//!
//! Signals enter and leave the netlist through the models:
//! - Output pins that are not driven by a chip (switches, clocks, buttons, ...) are set from
//!   outside, their [`SignalState`] is read into their drive slots before every tick.
//! - The signals of all other pins, wire segments and nodes are written to their
//!   [`SignalState`] after the ticks of a frame (see [`write_back_signals`]).
//!
//! The netlist is only rebuilt when the circuit changes (see [`mark_netlist_dirty`]),
//! the slots then start from the signals stored in the models.

use bevy::{
    ecs::entity::{EntityHashMap, EntityHashSet},
    prelude::*,
};
use moonshine_save::prelude::Loaded;

use crate::model::{
    chips::{ChipLibrary, ChipLogic},
    devices::{custom_chip::ChipInterface, generic_chip::GenericChip},
    pin::{DevicePins, PinModel, PinOf},
    signal::{Signal, SignalState, Value},
    wire::{SegmentEnd, SegmentStart, WireNode, WireSegment},
};

/// Bits of a net or pin: the first slot and the number of bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slots {
    pub first: usize,
    pub width: usize,
}

impl Slots {
    fn range(self) -> std::ops::Range<usize> {
        self.first..self.first + self.width
    }
}

/// Pins connected by wires.
#[derive(Debug)]
pub struct Net {
    pub slots: Slots,
    /// The drive slots of the output pins on the net.
    pub drivers: Vec<Slots>,
}

/// A chip of the circuit, with the slots of its pins in the order of its
/// [`ChipDef`](crate::model::chips::ChipDef). Chips have single bit pins.
#[derive(Debug)]
pub struct ChipInstance {
    pub logic: ChipLogic,
    /// The net slot of every input.
    pub inputs: Vec<usize>,
    /// The drive slot of every output.
    pub outputs: Vec<usize>,
}

/// Where the signal of a model comes from, to show it.
#[derive(Debug, Clone, Copy)]
enum Source {
    Net(Slots),
    Drive(Slots),
}

#[derive(Resource, Debug)]
pub struct Netlist {
    pub nets: Vec<Net>,
    pub chips: Vec<ChipInstance>,
    /// The signal of every net bit, in this and in the previous tick.
    pub current: Vec<Signal>,
    pub previous: Vec<Signal>,
    /// The signal every output pin bit drives, in this and in the previous tick.
    pub drive_current: Vec<Signal>,
    pub drive_previous: Vec<Signal>,
    /// Output pins whose signal is set from outside the simulation, with their drive slots.
    external: Vec<(Entity, Slots)>,
    /// Every pin, segment and node whose signal comes from the simulation.
    shown: Vec<(Entity, Source)>,
    /// Set when the circuit changed, the netlist is rebuilt before the next simulation step.
    pub dirty: bool,
    /// Set by a tick, the signals have to be written to the models.
    pub changed: bool,
}

impl Default for Netlist {
    fn default() -> Self {
        Self {
            nets: Vec::new(),
            chips: Vec::new(),
            current: Vec::new(),
            previous: Vec::new(),
            drive_current: Vec::new(),
            drive_previous: Vec::new(),
            external: Vec::new(),
            shown: Vec::new(),
            dirty: true,
            changed: false,
        }
    }
}

/// The components the netlist is built from.
type NetlistParts = (PinOf, SegmentStart, SegmentEnd, GenericChip, ChipInterface);

/// Marks the netlist dirty whenever pins, segments or chips are added, removed or
/// reconnected (inserting a segment end again replaces it).
pub fn mark_netlist_dirty(_: On<Insert<NetlistParts>>, mut netlist: ResMut<Netlist>) {
    netlist.dirty = true;
}

pub fn mark_netlist_dirty_on_remove(_: On<Remove<NetlistParts>>, mut netlist: ResMut<Netlist>) {
    netlist.dirty = true;
}

pub fn mark_netlist_dirty_on_load(_: On<Loaded>, mut netlist: ResMut<Netlist>) {
    netlist.dirty = true;
}

pub fn netlist_is_dirty(netlist: Res<Netlist>) -> bool {
    netlist.dirty
}

/// Disjoint-set (union-find) with path halving.
struct DisjointSets {
    parents: Vec<usize>,
}

impl DisjointSets {
    fn new(len: usize) -> Self {
        Self {
            parents: (0..len).collect(),
        }
    }

    fn find(&mut self, mut i: usize) -> usize {
        while self.parents[i] != i {
            self.parents[i] = self.parents[self.parents[i]];
            i = self.parents[i];
        }
        i
    }

    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        self.parents[a] = b;
    }
}

fn bits(value: Value, width: usize) -> impl Iterator<Item = Signal> {
    (0..width).map(move |bit| value.bit(bit))
}

fn value_of(signals: &[Signal]) -> Value {
    signals
        .iter()
        .enumerate()
        .fold(Value::LOW, |value, (bit, &signal)| {
            value.with_bit(bit, signal)
        })
}

/// Rebuilds the [`Netlist`] from the model.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn rebuild_netlist(
    mut netlist: ResMut<Netlist>,
    q_pins: Query<(Entity, &PinModel, &SignalState)>,
    q_nodes: Query<(Entity, &SignalState), With<WireNode>>,
    q_segments: Query<(Entity, &SegmentStart, &SegmentEnd, &SignalState), With<WireSegment>>,
    q_custom_chips: Query<&ChipInterface>,
    q_pin_models: Query<&PinModel>,
    q_chips: Query<(&GenericChip, &DevicePins)>,
    chip_library: Res<ChipLibrary>,
) {
    // union find over all endpoints (pins and nodes), joined by segments
    let pins: Vec<(Entity, &PinModel, &SignalState)> = q_pins.iter().collect();
    let endpoints: Vec<Entity> = pins
        .iter()
        .map(|(pin, ..)| *pin)
        .chain(q_nodes.iter().map(|(node, _)| node))
        .collect();
    let index: EntityHashMap<usize> = endpoints
        .iter()
        .enumerate()
        .map(|(i, endpoint)| (*endpoint, i))
        .collect();
    let mut sets = DisjointSets::new(endpoints.len());

    for (_, start, end, _) in q_segments.iter() {
        if let (Some(&a), Some(&b)) = (index.get(&start.0), index.get(&end.0)) {
            sets.union(a, b);
        }
    }

    // the pins of custom chips are joined with the pins inside them. Neither of them drives
    // or reads the net, the devices inside do, they only show the signal.
    let mut joined = EntityHashSet::default();
    for interface in q_custom_chips.iter() {
        for (pin, inside) in interface.pairs() {
            if let (Some(&a), Some(&b)) = (index.get(&pin), index.get(&inside)) {
                sets.union(a, b);
                joined.extend([pin, inside]);
            }
        }
    }

    // a net is as wide as its widest pin
    let mut width_of_set: EntityHashMap<usize> = EntityHashMap::default();
    for (i, (_, model, _)) in pins.iter().enumerate() {
        let root = endpoints[sets.find(i)];
        let width = width_of_set.entry(root).or_insert(1);
        *width = (*width).max(model.width.max(1) as usize);
    }

    // slots of every net, and the signal it starts with: the one stored in one of its parts
    let mut net_of_set: EntityHashMap<usize> = EntityHashMap::default();
    let mut nets: Vec<Net> = Vec::new();
    let mut current: Vec<Signal> = Vec::new();
    let mut previous: Vec<Signal> = Vec::new();
    let mut net_of = |endpoint: usize, state: Option<&SignalState>, nets: &mut Vec<Net>| -> usize {
        let root = endpoints[sets.find(endpoint)];
        let net = *net_of_set.entry(root).or_insert_with(|| {
            let width = width_of_set.get(&root).copied().unwrap_or(1);
            nets.push(Net {
                slots: Slots {
                    first: current.len(),
                    width,
                },
                drivers: Vec::new(),
            });
            current.extend(std::iter::repeat_n(Signal::Low, width));
            previous.extend(std::iter::repeat_n(Signal::Low, width));
            nets.len() - 1
        });
        if let Some(state) = state {
            let slots = nets[net].slots;
            for (slot, (now, before)) in slots.range().zip(
                bits(state.get_value(), slots.width)
                    .zip(bits(state.get_previous_value(), slots.width)),
            ) {
                current[slot] = now;
                previous[slot] = before;
            }
        }
        net
    };

    // drive slots of the output pins, they start with the signal of the pin
    let mut drive_current: Vec<Signal> = Vec::new();
    let mut drive_previous: Vec<Signal> = Vec::new();
    let mut drive_of: EntityHashMap<Slots> = EntityHashMap::default();
    let mut shown: Vec<(Entity, Source)> = Vec::new();

    for (i, &(pin, model, state)) in pins.iter().enumerate() {
        let is_driver = model.is_output() && !joined.contains(&pin);
        // the signal of a net is the one of its readers, drivers drive their own signal
        let net = net_of(i, (!is_driver).then_some(state), &mut nets);
        if !is_driver {
            shown.push((pin, Source::Net(nets[net].slots)));
            continue;
        }

        let width = model.width.max(1) as usize;
        let slots = Slots {
            first: drive_current.len(),
            width,
        };
        drive_current.extend(bits(state.get_value(), width));
        drive_previous.extend(bits(state.get_previous_value(), width));
        nets[net].drivers.push(slots);
        drive_of.insert(pin, slots);
    }

    for (node, state) in q_nodes.iter() {
        let net = net_of(index[&node], Some(state), &mut nets);
        shown.push((node, Source::Net(nets[net].slots)));
    }

    for (segment, start, _, _) in q_segments.iter() {
        if let Some(&endpoint) = index.get(&start.0) {
            let net = net_of(endpoint, None, &mut nets);
            shown.push((segment, Source::Net(nets[net].slots)));
        }
    }

    // resolve the pins of every chip in the order of its definition
    let net_slot = |pin: Entity, sets: &mut DisjointSets| -> Option<usize> {
        let root = endpoints[sets.find(*index.get(&pin)?)];
        let net = *net_of_set.get(&root)?;
        Some(nets[net].slots.first)
    };
    let mut chip_outputs = EntityHashSet::default();
    let mut chips = Vec::new();
    for (chip, device_pins) in q_chips.iter() {
        let Some(def) = chip_library.get(&chip.name) else {
            warn_once!("Unknown chip: {}", chip.name);
            continue;
        };

        let find = |label: &str| device_pins.find(&q_pin_models, label);
        let inputs: Option<Vec<usize>> = def
            .inputs
            .iter()
            .map(|label| net_slot(find(label)?, &mut sets))
            .collect();
        let outputs: Option<Vec<Entity>> = def.outputs.iter().map(|label| find(label)).collect();
        let (Some(inputs), Some(outputs)) = (inputs, outputs) else {
            warn_once!("Chip {} is missing pins", chip.name);
            continue;
        };
        let Some(output_slots) = outputs
            .iter()
            .map(|pin| drive_of.get(pin).map(|slots| slots.first))
            .collect::<Option<Vec<usize>>>()
        else {
            continue;
        };

        chip_outputs.extend(outputs.iter().copied());
        chips.push(ChipInstance {
            logic: def.logic,
            inputs,
            outputs: output_slots,
        });
    }

    // output pins of chips show their drive, the others are set from outside
    let mut external = Vec::new();
    for (pin, slots) in drive_of {
        match chip_outputs.contains(&pin) {
            true => shown.push((pin, Source::Drive(slots))),
            false => external.push((pin, slots)),
        }
    }

    *netlist = Netlist {
        nets,
        chips,
        current,
        previous,
        drive_current,
        drive_previous,
        external,
        shown,
        dirty: false,
        changed: true,
    };
}

/// Reads the signals of the output pins that are set from outside the simulation
/// (switches, clocks, buttons, ...) into their drive slots.
pub fn read_external_drivers(mut netlist: ResMut<Netlist>, q_signals: Query<&SignalState>) {
    let netlist = &mut *netlist;
    for &(pin, slots) in &netlist.external {
        let Ok(state) = q_signals.get(pin) else {
            continue;
        };
        for (slot, (now, before)) in slots.range().zip(
            bits(state.get_value(), slots.width).zip(bits(state.get_previous_value(), slots.width)),
        ) {
            netlist.drive_current[slot] = now;
            netlist.drive_previous[slot] = before;
        }
    }
}

/// Writes the simulated signals to the models, after the ticks of a frame.
pub fn write_back_signals(mut netlist: ResMut<Netlist>, mut q_signals: Query<&mut SignalState>) {
    netlist.changed = false;
    for &(entity, source) in &netlist.shown {
        let Ok(mut state) = q_signals.get_mut(entity) else {
            continue;
        };
        let (current, previous, slots) = match source {
            Source::Net(slots) => (&netlist.current, &netlist.previous, slots),
            Source::Drive(slots) => (&netlist.drive_current, &netlist.drive_previous, slots),
        };
        let now = value_of(&current[slots.range()]);
        let before = value_of(&previous[slots.range()]);
        if state.get_value() != now || state.get_previous_value() != before {
            // the previous value alone does not count as a change for the views
            let changed = state.get_value() != now;
            *state.bypass_change_detection() = SignalState::new(before, now);
            if changed {
                state.set_changed();
            }
        }
    }
}

pub fn netlist_changed(netlist: Res<Netlist>) -> bool {
    netlist.changed
}
