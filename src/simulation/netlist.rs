//! The netlist: the circuit in a form that is fast to simulate.
//!
//! Pins connected by wires form a [`Net`], all pins and wire parts of a net carry the same signal.
//! Chips are stored with their pins already resolved, so simulating does not need to look
//! up pins by label.
//!
//! The netlist is only rebuilt when the circuit changes (see [`mark_netlist_dirty`]).

use bevy::{
    ecs::entity::{EntityHashMap, EntityHashSet},
    prelude::*,
};
use moonshine_save::prelude::Loaded;

use crate::model::{
    chips::{ChipLibrary, ChipLogic},
    devices::{custom_chip::ChipInterface, generic_chip::GenericChip},
    pin::{DevicePins, PinModel, PinOf},
    wire::{SegmentEnd, SegmentStart, WireNode},
};

/// Pins connected by wires.
#[derive(Debug, Default)]
pub struct Net {
    /// Output pins that drive the signal of the net.
    pub drivers: Vec<Entity>,
    /// Input pins that read the signal of the net.
    pub readers: Vec<Entity>,
    /// Wire segments, nodes and the pins of custom chips (see [`ChipInterface`]) of the net,
    /// they show its signal.
    pub wires: Vec<Entity>,
}

/// A chip of the circuit with its pins in the order of its [`ChipDef`](crate::model::chips::ChipDef).
#[derive(Debug)]
pub struct ChipInstance {
    pub logic: ChipLogic,
    pub inputs: Vec<Entity>,
    pub outputs: Vec<Entity>,
}

#[derive(Resource, Debug)]
pub struct Netlist {
    pub nets: Vec<Net>,
    pub chips: Vec<ChipInstance>,
    /// Set when the circuit changed, the netlist is rebuilt before the next simulation step.
    pub dirty: bool,
}

impl Default for Netlist {
    fn default() -> Self {
        Self {
            nets: Vec::new(),
            chips: Vec::new(),
            dirty: true,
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

/// Rebuilds the [`Netlist`] from the model.
#[allow(clippy::too_many_arguments)]
pub fn rebuild_netlist(
    mut netlist: ResMut<Netlist>,
    q_pins: Query<(Entity, &PinModel)>,
    q_nodes: Query<Entity, With<WireNode>>,
    q_segments: Query<(Entity, &SegmentStart, &SegmentEnd)>,
    q_custom_chips: Query<(&DevicePins, &ChipInterface)>,
    q_pin_models: Query<&PinModel>,
    q_chips: Query<(&GenericChip, &DevicePins)>,
    chip_library: Res<ChipLibrary>,
) {
    // union find over all endpoints (pins and nodes), joined by segments
    let pins: Vec<(Entity, &PinModel)> = q_pins.iter().collect();
    let endpoints: Vec<Entity> = pins
        .iter()
        .map(|(pin, _)| *pin)
        .chain(q_nodes.iter())
        .collect();
    let index: EntityHashMap<usize> = endpoints
        .iter()
        .enumerate()
        .map(|(i, endpoint)| (*endpoint, i))
        .collect();
    let mut sets = DisjointSets::new(endpoints.len());

    for (_, start, end) in q_segments.iter() {
        if let (Some(&a), Some(&b)) = (index.get(&start.0), index.get(&end.0)) {
            sets.union(a, b);
        }
    }

    // the pins of custom chips are joined with the pins inside them. Neither of them drives
    // or reads the net, the devices inside do, they only show the signal.
    let mut joined = EntityHashSet::default();
    for (pins, interface) in q_custom_chips.iter() {
        for (pin, inside) in pins.iter().zip(interface.0.iter().copied()) {
            if let (Some(&a), Some(&b)) = (index.get(&pin), index.get(&inside)) {
                sets.union(a, b);
                joined.extend([pin, inside]);
            }
        }
    }

    // one net per set
    let mut net_of_set: EntityHashMap<usize> = EntityHashMap::default();
    let mut nets: Vec<Net> = Vec::new();
    let mut net_of = |endpoint: usize, nets: &mut Vec<Net>| -> usize {
        let root = endpoints[sets.find(endpoint)];
        *net_of_set.entry(root).or_insert_with(|| {
            nets.push(Net::default());
            nets.len() - 1
        })
    };

    for (i, (pin, model)) in pins.iter().enumerate() {
        let net = net_of(i, &mut nets);
        match (joined.contains(pin), model.is_output()) {
            (true, _) => nets[net].wires.push(*pin),
            (false, true) => nets[net].drivers.push(*pin),
            (false, false) => nets[net].readers.push(*pin),
        }
    }

    for node in q_nodes.iter() {
        let net = net_of(index[&node], &mut nets);
        nets[net].wires.push(node);
    }

    for (segment, start, _) in q_segments.iter() {
        if let Some(&endpoint) = index.get(&start.0) {
            let net = net_of(endpoint, &mut nets);
            nets[net].wires.push(segment);
        }
    }

    // resolve the pins of every chip in the order of its definition
    let chips = q_chips
        .iter()
        .filter_map(|(chip, device_pins)| {
            let Some(def) = chip_library.get(&chip.name) else {
                warn_once!("Unknown chip: {}", chip.name);
                return None;
            };

            let resolve = |labels: &[&str]| -> Option<Vec<Entity>> {
                labels
                    .iter()
                    .map(|label| device_pins.find(&q_pin_models, label))
                    .collect()
            };

            let (Some(inputs), Some(outputs)) = (resolve(def.inputs), resolve(def.outputs)) else {
                warn_once!("Chip {} is missing pins", chip.name);
                return None;
            };

            Some(ChipInstance {
                logic: def.logic,
                inputs,
                outputs,
            })
        })
        .collect();

    *netlist = Netlist {
        nets,
        chips,
        dirty: false,
    };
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
