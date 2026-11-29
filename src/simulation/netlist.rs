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

use crate::{
    model::{
        chips::{ChipLibrary, ChipLogic},
        devices::{
            bus::Splitter,
            custom_chip::ChipInterface,
            device::DeviceCategory,
            generic_chip::GenericChip,
            memory::{Matrix, MemoryContents, Ram},
        },
        pin::{DevicePins, PinModel, PinOf},
        signal::{Signal, SignalState, Value},
        wire::{NetWidth, SegmentEnd, SegmentStart, WireNode, WireSegment},
    },
    notification::Notification,
};

/// Inputs of clocked chips that do not wait for the clock: the clock itself and the clears.
const ASYNCHRONOUS_INPUTS: [&str; 3] = ["C", "CLR", "R"];

/// Bits of an output pin: the first drive slot and the number of bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slots {
    pub first: usize,
    pub width: usize,
}

impl Slots {
    pub fn range(self) -> std::ops::Range<usize> {
        self.first..self.first + self.width
    }
}

/// Pins connected by wires.
#[derive(Debug)]
pub struct Net {
    /// The slot of every bit. Slots can be shared with other nets (see [`Splitter`]).
    pub slots: Vec<usize>,
    /// The pins of the net do not all have the same width, its signal is a conflict.
    pub error: bool,
}

/// A chip of the circuit, with the slots of its pins in the order of its
/// [`ChipDef`](crate::model::chips::ChipDef). A bus pin has one slot per bit.
#[derive(Debug)]
pub struct ChipInstance {
    pub device: Entity,
    pub logic: ChipLogic,
    /// For clocked chips (flip-flops, registers, counters): the net slot of the clock `C` and
    /// the slots of the inputs it samples (not the asynchronous clear), for timing analysis.
    pub clocked: Option<(usize, Vec<usize>)>,
    /// The net slot of every input bit.
    pub inputs: Vec<usize>,
    /// The drive slot of every output bit.
    pub outputs: Vec<usize>,
}

/// A RAM, ROM or matrix of the circuit, with a copy of its contents that the simulation works on.
/// The contents are written to the model after the ticks of a frame, when they changed.
#[derive(Debug)]
pub struct MemoryInstance {
    pub device: Entity,
    /// The net slots of the address and the data input, bit 0 first.
    pub address: Vec<usize>,
    pub data: Vec<usize>,
    /// The net slots of write enable and clock, a ROM does not have them.
    pub write: Option<(usize, usize)>,
    /// The net slot of the clear input of a matrix.
    pub clear: Option<usize>,
    /// The drive slots of the output, a matrix does not have one.
    pub output: Vec<usize>,
    pub words: Vec<u64>,
    /// Set when a word was written, the contents have to be written to the model.
    pub written: bool,
}

/// Where the signal of a model comes from, to show it.
#[derive(Debug, Clone)]
enum Source {
    Net(Vec<usize>),
    Drive(Slots),
}

#[derive(Resource, Debug)]
pub struct Netlist {
    pub nets: Vec<Net>,
    pub chips: Vec<ChipInstance>,
    pub memories: Vec<MemoryInstance>,
    /// The signal of every slot (net bit), in this and in the previous tick.
    pub current: Vec<Signal>,
    pub previous: Vec<Signal>,
    /// The drive slots of the output pins on every slot.
    pub slot_drivers: Vec<Vec<usize>>,
    /// Slots of nets with an error, they are always in conflict.
    pub slot_errors: Vec<bool>,
    /// The signal every output pin bit drives, in this and in the previous tick.
    pub drive_current: Vec<Signal>,
    pub drive_previous: Vec<Signal>,
    /// Output pins whose signal is set from outside the simulation, with their drive slots.
    pub external: Vec<(Entity, Slots)>,
    /// Every pin, segment and node whose signal comes from the simulation.
    shown: Vec<(Entity, Source)>,
    /// The number of nets with an error, to notify about new ones.
    pub errors: usize,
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
            memories: Vec::new(),
            current: Vec::new(),
            previous: Vec::new(),
            slot_drivers: Vec::new(),
            slot_errors: Vec::new(),
            drive_current: Vec::new(),
            drive_previous: Vec::new(),
            external: Vec::new(),
            shown: Vec::new(),
            errors: 0,
            dirty: true,
            changed: false,
        }
    }
}

/// The components the netlist is built from.
/// (A pin model is inserted again when its width changes,
/// the contents of a memory when they are edited.)
type NetlistParts = (
    PinOf,
    PinModel,
    MemoryContents,
    SegmentStart,
    SegmentEnd,
    GenericChip,
    ChipInterface,
);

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

/// The value of the signals in the given slots, the first one is bit 0.
fn value_at(signals: &[Signal], slots: &[usize]) -> Value {
    slots
        .iter()
        .enumerate()
        .fold(Value::LOW, |value, (bit, &slot)| {
            value.with_bit(bit, signals[slot])
        })
}

/// Rebuilds the [`Netlist`] from the model.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn rebuild_netlist(
    mut netlist: ResMut<Netlist>,
    q_pins: Query<(Entity, &PinModel, &PinOf, &SignalState)>,
    q_nodes: Query<(Entity, &SignalState), With<WireNode>>,
    q_segments: Query<(Entity, &SegmentStart, &SegmentEnd, &SignalState), With<WireSegment>>,
    q_custom_chips: Query<&ChipInterface>,
    q_splitters: Query<&DevicePins, With<Splitter>>,
    q_pin_models: Query<&PinModel>,
    q_chips: Query<(Entity, &GenericChip, &DevicePins)>,
    q_memories: Query<(Entity, &DevicePins, &MemoryContents, Has<Ram>, Has<Matrix>)>,
    q_widths: Query<&NetWidth>,
    chip_library: Res<ChipLibrary>,
    mut notifications: MessageWriter<Notification>,
    mut commands: Commands,
) {
    // union find over all endpoints (pins and nodes), joined by segments
    let pins: Vec<(Entity, &PinModel, &PinOf, &SignalState)> = q_pins.iter().collect();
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

    // one net per set, as wide as its widest pin; pins of different widths are an error
    let mut net_of_root: EntityHashMap<usize> = EntityHashMap::default();
    let mut widths: Vec<(usize, usize)> = Vec::new();
    let mut net_of_endpoint = vec![0; endpoints.len()];
    for (i, net) in net_of_endpoint.iter_mut().enumerate() {
        let root = endpoints[sets.find(i)];
        *net = *net_of_root.entry(root).or_insert_with(|| {
            widths.push((usize::MAX, 0));
            widths.len() - 1
        });
    }
    for (i, (_, model, ..)) in pins.iter().enumerate() {
        let width = model.width.max(1) as usize;
        let (min, max) = &mut widths[net_of_endpoint[i]];
        *min = (*min).min(width);
        *max = (*max).max(width);
    }

    // slots: every net bit has one, splitters join the slot of a bus bit with the
    // slot of the wire of that bit
    let mut first_slot = Vec::with_capacity(widths.len());
    let mut slot_count = 0;
    for &(_, max) in &widths {
        first_slot.push(slot_count);
        slot_count += max.max(1);
    }
    let mut slot_sets = DisjointSets::new(slot_count);
    for splitter in q_splitters.iter() {
        let Some(bus) = splitter.find(&q_pin_models, "B") else {
            continue;
        };
        let bus_net = net_of_endpoint[index[&bus]];
        let bus_width = widths[bus_net].1.max(1);
        for bit in 0..bus_width {
            if let Some(pin) = splitter.find(&q_pin_models, &bit.to_string()) {
                let bit_net = net_of_endpoint[index[&pin]];
                slot_sets.union(first_slot[bus_net] + bit, first_slot[bit_net]);
            }
        }
    }
    let mut compact: Vec<Option<usize>> = vec![None; slot_count];
    let mut slots = 0;
    let mut slot_of = |slot: usize, slot_sets: &mut DisjointSets| {
        let root = slot_sets.find(slot);
        *compact[root].get_or_insert_with(|| {
            slots += 1;
            slots - 1
        })
    };
    let mut nets: Vec<Net> = widths
        .iter()
        .enumerate()
        .map(|(net, &(min, max))| Net {
            slots: (0..max.max(1))
                .map(|bit| slot_of(first_slot[net] + bit, &mut slot_sets))
                .collect(),
            // nets without pins (only wires) have no width to disagree on
            error: max > 0 && min != max,
        })
        .collect();

    let mut current = vec![Signal::Low; slots];
    let mut previous = vec![Signal::Low; slots];
    let mut slot_errors = vec![false; slots];
    for net in nets.iter().filter(|net| net.error) {
        for &slot in &net.slots {
            slot_errors[slot] = true;
        }
    }
    // a net starts with the signal stored in one of its parts
    let mut start_from = |net: &Net, state: &SignalState| {
        for (bit, &slot) in net.slots.iter().enumerate() {
            current[slot] = state.get_value().bit(bit);
            previous[slot] = state.get_previous_value().bit(bit);
        }
    };

    // output pins drive their nets, they start with the signal stored in them
    let mut slot_drivers: Vec<Vec<usize>> = vec![Vec::new(); slots];
    let mut drive_current: Vec<Signal> = Vec::new();
    let mut drive_previous: Vec<Signal> = Vec::new();
    let mut drive_of: EntityHashMap<Slots> = EntityHashMap::default();
    let mut shown: Vec<(Entity, Source)> = Vec::new();

    for (i, &(pin, model, _, state)) in pins.iter().enumerate() {
        let net = &nets[net_of_endpoint[i]];
        let width = model.width.max(1) as usize;
        let is_driver = model.is_output() && !joined.contains(&pin);
        if !is_driver {
            // the signal of a net is the one of its readers
            start_from(net, state);
            shown.push((pin, Source::Net(net.slots[..width].to_vec())));
            continue;
        }

        let drive = Slots {
            first: drive_current.len(),
            width,
        };
        drive_current.extend(bits(state.get_value(), width));
        drive_previous.extend(bits(state.get_previous_value(), width));
        for (bit, &slot) in net.slots.iter().enumerate().take(width) {
            slot_drivers[slot].push(drive.first + bit);
        }
        drive_of.insert(pin, drive);
    }

    for (node, state) in q_nodes.iter() {
        let net = &nets[net_of_endpoint[index[&node]]];
        start_from(net, state);
        shown.push((node, Source::Net(net.slots.clone())));
    }

    // wires know the width of their net, to be drawn as bus
    let mut show_width = |entity: Entity, net: &Net| {
        let width = NetWidth {
            width: net.slots.len() as u8,
            error: net.error,
        };
        if q_widths.get(entity).ok() != Some(&width) {
            commands.entity(entity).insert(width);
        }
    };
    for (node, _) in q_nodes.iter() {
        show_width(node, &nets[net_of_endpoint[index[&node]]]);
    }
    for (segment, start, _, _) in q_segments.iter() {
        if let Some(&endpoint) = index.get(&start.0) {
            let net = &nets[net_of_endpoint[endpoint]];
            show_width(segment, net);
            shown.push((segment, Source::Net(net.slots.clone())));
        }
    }

    // resolve the pins of every chip in the order of its definition, bus pins bit by bit
    let mut chip_outputs = EntityHashSet::default();
    let mut chips = Vec::new();
    for (device, chip, device_pins) in q_chips.iter() {
        let Some(def) = chip_library.get(&chip.name) else {
            warn_once!("Unknown chip: {}", chip.name);
            continue;
        };

        let find = |label: &str| device_pins.find(&q_pin_models, label);
        let input_slots = |label: &str| -> Option<Vec<usize>> {
            let pin = find(label)?;
            let width = q_pin_models.get(pin).ok()?.width.max(1) as usize;
            let net = &nets[net_of_endpoint[*index.get(&pin)?]];
            Some(net.slots[..width].to_vec())
        };
        let inputs: Option<Vec<Vec<usize>>> =
            def.inputs.iter().map(|label| input_slots(label)).collect();
        let outputs: Option<Vec<Entity>> = def.outputs.iter().map(|label| find(label)).collect();
        let (Some(inputs), Some(outputs)) = (inputs, outputs) else {
            warn_once!("Chip {} is missing pins", chip.name);
            continue;
        };
        let Some(output_slots) = outputs
            .iter()
            .map(|pin| drive_of.get(pin).map(|slots| slots.range()))
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };

        let clocked = (def.category == DeviceCategory::FlipFlops)
            .then(|| {
                let clock = def.inputs.iter().position(|&label| label == "C")?;
                let sampled = def
                    .inputs
                    .iter()
                    .zip(&inputs)
                    .filter(|(&label, _)| !ASYNCHRONOUS_INPUTS.contains(&label))
                    .flat_map(|(_, slots)| slots.iter().copied())
                    .collect();
                Some((inputs[clock][0], sampled))
            })
            .flatten();
        chip_outputs.extend(outputs.iter().copied());
        chips.push(ChipInstance {
            device,
            logic: def.logic,
            clocked,
            inputs: inputs.into_iter().flatten().collect(),
            outputs: output_slots.into_iter().flatten().collect(),
        });
    }

    // memories: their inputs are read from the nets, their output is driven like a chip output
    let mut memories = Vec::new();
    for (device, device_pins, contents, is_ram, is_matrix) in q_memories.iter() {
        let find = |label: &str| device_pins.find(&q_pin_models, label);
        let slots_of = |label: &str| -> Option<Vec<usize>> {
            let pin = find(label)?;
            let width = q_pin_models.get(pin).ok()?.width.max(1) as usize;
            Some(nets[net_of_endpoint[*index.get(&pin)?]].slots[..width].to_vec())
        };
        let output = find("Q").and_then(|pin| Some((pin, *drive_of.get(&pin)?)));
        if output.is_none() && !is_matrix {
            continue;
        }
        let (Some(address), data) = (slots_of("A"), slots_of("D").unwrap_or_default()) else {
            continue;
        };
        let write = match is_ram || is_matrix {
            true => slots_of("WE")
                .zip(slots_of("C"))
                .map(|(write_enable, clock)| (write_enable[0], clock[0])),
            false => None,
        };
        if let Some((pin, _)) = output {
            chip_outputs.insert(pin);
        }
        memories.push(MemoryInstance {
            device,
            address,
            data,
            write,
            clear: slots_of("CLR").map(|clear| clear[0]),
            output: output.map_or(Vec::new(), |(_, slots)| slots.range().collect()),
            words: contents.0.clone(),
            written: false,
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

    let errors = nets.iter().filter(|net| net.error).count();
    if errors > netlist.errors {
        notifications.write(Notification::error(
            "Wires connect pins of different widths, they are shown in red",
        ));
    }
    nets.shrink_to_fit();

    *netlist = Netlist {
        nets,
        chips,
        memories,
        current,
        previous,
        slot_drivers,
        slot_errors,
        drive_current,
        drive_previous,
        external,
        shown,
        errors,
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

/// Writes the simulated signals (and memory contents) to the models, after the ticks of a frame.
pub fn write_back_signals(
    mut netlist: ResMut<Netlist>,
    mut q_signals: Query<&mut SignalState>,
    mut q_contents: Query<&mut MemoryContents>,
) {
    netlist.changed = false;
    for memory in netlist.memories.iter_mut().filter(|memory| memory.written) {
        memory.written = false;
        if let Ok(mut contents) = q_contents.get_mut(memory.device) {
            contents.0.clone_from(&memory.words);
        }
    }
    for (entity, source) in &netlist.shown {
        let entity = *entity;
        let Ok(mut state) = q_signals.get_mut(entity) else {
            continue;
        };
        let (now, before) = match source {
            Source::Net(slots) => (
                value_at(&netlist.current, slots),
                value_at(&netlist.previous, slots),
            ),
            Source::Drive(slots) => (
                value_of(&netlist.drive_current[slots.range()]),
                value_of(&netlist.drive_previous[slots.range()]),
            ),
        };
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
