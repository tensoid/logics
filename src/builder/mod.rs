//! Building circuits from code: place devices, say which pins are connected,
//! and the wires are routed automatically (see [`router`]).
//!
//! ```ignore
//! let mut circuit = CircuitBuilder::new();
//! let switch = circuit.place("SWITCH", -100.0, 0.0);
//! let not = circuit.place("NOT", 100.0, 0.0);
//! circuit.connect(switch.pin("Q"), not.pin("A"));
//! let built = circuit.build(world)?;
//! ```
//!
//! Building spawns the models into a world, routes every net and checks that the wires
//! connect exactly the pins that were connected, nothing more and nothing less.

pub mod blocks;
pub mod router;

use std::fmt;

use bevy::{
    ecs::entity::EntityHashMap,
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

use crate::model::{
    chips::ChipLibrary,
    devices::{
        custom_chip::{
            circuit_of, expand_custom_chips, register_chip, ChipDefinition, ChipDefinitions,
            DeviceName,
        },
        device::DeviceRegistry,
        hex::HEX_PIN_LABELS,
        memory::{set_address_width, set_contents},
        width::set_device_width,
    },
    grid::snap_to_grid,
    pin::{DevicePins, PinModel},
    position::Position,
    rotation::Rotation,
    wire::{cleanup::cleanup_wires, spawn_wire, SegmentEnd, SegmentStart},
};
use crate::simulation::clock::set_clock_period;

use router::{to_cell, NetId, Router};

/// A device placed with [`CircuitBuilder::place`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DeviceRef(usize);

impl DeviceRef {
    /// The pin of this device with the given label.
    pub fn pin(self, label: impl Into<String>) -> PinRef {
        PinRef {
            device: self,
            label: label.into(),
        }
    }

    /// Bit `k` of a hex input or display, from the lowest bit.
    pub fn bit(self, k: usize) -> PinRef {
        self.pin(HEX_PIN_LABELS[k])
    }
}

/// A pin of a placed device, by its label.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PinRef {
    device: DeviceRef,
    label: String,
}

struct PlannedDevice {
    id: String,
    position: Vec2,
    quarter_turns: i32,
    name: Option<String>,
    width: Option<u8>,
    address_width: Option<u8>,
    contents: Option<Vec<u64>>,
    period: Option<u32>,
}

/// Collects devices and connections, see the [module documentation](self).
#[derive(Default)]
pub struct CircuitBuilder {
    devices: Vec<PlannedDevice>,
    connections: Vec<(PinRef, PinRef)>,
}

/// The built circuit: the entity of every placed device.
pub struct BuiltCircuit {
    devices: Vec<Entity>,
}

impl BuiltCircuit {
    pub fn device(&self, device: DeviceRef) -> Entity {
        self.devices[device.0]
    }
}

#[derive(Debug, PartialEq)]
pub enum BuildError {
    UnknownDevice(String),
    UnknownPin {
        device: String,
        label: String,
    },
    Overlap {
        a: String,
        b: String,
    },
    NoRoute {
        from: String,
    },
    /// The routed wires do not connect the requested pins, e.g. `from` and `to`
    /// are connected but should not be, or the other way around.
    WrongNets {
        from: String,
        to: String,
    },
    /// The circuit could not be made into a chip.
    Chip(String),
    /// The width of a device could not be set.
    Width {
        device: String,
        error: String,
    },
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownDevice(id) => write!(f, "unknown device {id}"),
            Self::UnknownPin { device, label } => write!(f, "{device} has no pin {label}"),
            Self::Overlap { a, b } => write!(f, "{a} and {b} overlap"),
            Self::NoRoute { from } => write!(f, "found no route from {from}"),
            Self::WrongNets { from, to } => write!(
                f,
                "the routed wires do not connect the requested pins, e.g. {from} and {to}"
            ),
            Self::Chip(error) => write!(f, "the circuit is no chip: {error}"),
            Self::Width { device, error } => write!(f, "{device}: {error}"),
        }
    }
}

impl std::error::Error for BuildError {}

impl CircuitBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Places a device by its id (see [`DeviceRegistry`]) with its center at `(x, y)`,
    /// snapped to the grid.
    pub fn place(&mut self, id: &str, x: f32, y: f32) -> DeviceRef {
        self.place_rotated(id, x, y, 0)
    }

    /// Places a device turned counterclockwise by `quarter_turns`.
    pub fn place_rotated(&mut self, id: &str, x: f32, y: f32, quarter_turns: i32) -> DeviceRef {
        self.devices.push(PlannedDevice {
            id: id.to_string(),
            position: snap_to_grid(Vec2::new(x, y)),
            quarter_turns,
            name: None,
            width: None,
            address_width: None,
            contents: None,
            period: None,
        });
        DeviceRef(self.devices.len() - 1)
    }

    /// Names a device. The names of switches and displays are the pin names of a chip,
    /// see [`CircuitBuilder::build_chip`].
    pub fn name(&mut self, device: DeviceRef, name: impl Into<String>) {
        self.devices[device.0].name = Some(name.into());
    }

    /// Sets the width of a device with bus pins (bus parts, gates, splitters, ...).
    pub fn width(&mut self, device: DeviceRef, width: u8) {
        self.devices[device.0].width = Some(width);
    }

    /// Sets the address width of a RAM or ROM.
    pub fn address_width(&mut self, device: DeviceRef, address_width: u8) {
        self.devices[device.0].address_width = Some(address_width);
    }

    /// Sets the words of a RAM or ROM, from address 0. Missing words are 0.
    pub fn contents(&mut self, device: DeviceRef, words: impl IntoIterator<Item = u64>) {
        self.devices[device.0].contents = Some(words.into_iter().collect());
    }

    /// Sets the period of a clock in ticks (even, see [`set_clock_period`]).
    pub fn period(&mut self, device: DeviceRef, ticks: u32) {
        self.devices[device.0].period = Some(ticks);
    }

    /// Connects two pins. Connected pins form nets, a net can connect any number of pins.
    pub fn connect(&mut self, a: PinRef, b: PinRef) {
        self.connections.push((a, b));
    }

    /// Connects every pin to the first one.
    pub fn connect_all(&mut self, pins: impl IntoIterator<Item = PinRef>) {
        let mut pins = pins.into_iter();
        if let Some(first) = pins.next() {
            for pin in pins {
                self.connect(first.clone(), pin);
            }
        }
    }

    fn describe(&self, device: DeviceRef) -> String {
        let planned = &self.devices[device.0];
        format!("{} at {}", planned.id, planned.position)
    }

    /// Spawns the devices and the routed wires into `world`.
    pub fn build(self, world: &mut World) -> Result<BuiltCircuit, BuildError> {
        let bodies = self.bodies(world)?;
        self.check_overlaps(&bodies)?;

        // spawn the devices
        let mut devices = Vec::new();
        world.resource_scope(|world, registry: Mut<DeviceRegistry>| {
            let mut commands = world.commands();
            for planned in &self.devices {
                let device = registry
                    .spawn(&planned.id, &mut commands, Position(planned.position))
                    .expect("checked in `bodies`");
                commands
                    .entity(device)
                    .insert(Rotation::quarter_turns(planned.quarter_turns));
                if let Some(name) = &planned.name {
                    commands.entity(device).insert(DeviceName(name.clone()));
                }
                devices.push(device);
            }
        });
        world.flush();
        for (planned, &device) in self.devices.iter().zip(&devices) {
            let error = |error| BuildError::Width {
                device: format!("{} at {}", planned.id, planned.position),
                error,
            };
            if let Some(width) = planned.width {
                set_device_width(world, device, width).map_err(error)?;
            }
            if let Some(address_width) = planned.address_width {
                set_address_width(world, device, address_width).map_err(error)?;
            }
            if let Some(words) = &planned.contents {
                let text: Vec<String> = words.iter().map(|word| format!("{word:X}")).collect();
                set_contents(world, device, &text.join(" ")).map_err(error)?;
            }
            if let Some(period) = planned.period {
                set_clock_period(world, device, period).map_err(error)?;
            }
        }

        // every pin by its reference, with its position and the direction away from its device
        let mut pins: HashMap<PinRef, (Entity, Vec2)> = HashMap::default();
        let mut all_pins = Vec::new();
        let mut outwards: EntityHashMap<IVec2> = EntityHashMap::default();
        for (index, &device) in devices.iter().enumerate() {
            let position = *world.get::<Position>(device).unwrap();
            let rotation = *world.get::<Rotation>(device).unwrap();
            let (_, size) = bodies[index];
            let device_pins: Vec<Entity> = world.get::<DevicePins>(device).unwrap().to_vec();
            for pin in device_pins {
                let model = world.get::<PinModel>(pin).unwrap();
                let point = model.position(position, rotation);
                pins.insert(DeviceRef(index).pin(model.label.clone()), (pin, point));
                all_pins.push((pin, point));
                outwards.insert(pin, outward(point - position.0, size));
            }
        }
        let lookup = |pin: &PinRef| {
            pins.get(pin)
                .copied()
                .ok_or_else(|| BuildError::UnknownPin {
                    device: self.describe(pin.device),
                    label: pin.label.clone(),
                })
        };

        // nets: union find over the connected pins
        let mut net_of: EntityHashMap<NetId> = EntityHashMap::default();
        let mut parent: Vec<NetId> = Vec::new();
        fn find(parent: &mut [NetId], mut i: NetId) -> NetId {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        for (pin, _) in &all_pins {
            net_of.insert(*pin, parent.len());
            parent.push(parent.len());
        }
        for (a, b) in &self.connections {
            let (a, b) = (net_of[&lookup(a)?.0], net_of[&lookup(b)?.0]);
            let (a, b) = (find(&mut parent, a), find(&mut parent, b));
            parent[a] = b;
        }
        let mut nets: HashMap<NetId, Vec<(Entity, Vec2)>> = HashMap::default();
        for &(pin, point) in &all_pins {
            let net = find(&mut parent, net_of[&pin]);
            nets.entry(net).or_default().push((pin, point));
        }

        // route the nets, small ones first, they have the fewest ways around others
        let mut router = Router::new(&bodies);
        for (&net, net_pins) in &nets {
            for &(pin, point) in net_pins {
                router.add_pin(point, outwards[&pin], net);
            }
        }
        let mut order: Vec<(NetId, Vec<(Entity, Vec2)>)> = nets
            .into_iter()
            .filter(|(_, pins)| pins.len() > 1)
            .collect();
        order.sort_by_key(|(net, pins)| (spread(pins), *net));

        let mut wires = Vec::new();
        for (net, mut net_pins) in order {
            // connect the pins one by one to the part that is already connected,
            // the closest pins first
            let first = net_pins[0].1;
            net_pins.sort_by(|a, b| a.1.distance(first).total_cmp(&b.1.distance(first)));
            let mut connected: HashSet<IVec2> = [to_cell(first)].into_iter().collect();
            for &(pin, point) in &net_pins[1..] {
                let points = router.route(net, point, &connected).ok_or_else(|| {
                    if std::env::var("LOGICS_DEBUG_ROUTES").is_ok() {
                        eprintln!("{}", router.render(point, 32));
                    }
                    BuildError::NoRoute {
                        from: pin_name(world, pin),
                    }
                })?;
                // only the routed cells are connected, other pins of the net are not yet
                for pair in points.windows(2) {
                    let (from, to) = (to_cell(pair[0]), to_cell(pair[1]));
                    let step = (to - from).signum();
                    let mut cell = from;
                    connected.insert(cell);
                    while cell != to {
                        cell += step;
                        connected.insert(cell);
                    }
                }
                wires.push(points);
            }
        }

        let mut commands = world.commands();
        for points in &wires {
            spawn_wire(&mut commands, points);
        }
        world.flush();
        cleanup_wires(world);

        // the wires connect exactly the requested nets
        let requested = partition(all_pins.iter().map(|(pin, _)| {
            let net = find(&mut parent, net_of[pin]);
            (*pin, net)
        }));
        let connected = connected_pins(world, &all_pins);
        if connected != requested {
            // a pair of pins that is in the same group in one, but not in the other
            let group_of = |groups: &Vec<Vec<Entity>>, pin: Entity| {
                groups.iter().position(|group| group.contains(&pin))
            };
            let pair = connected
                .iter()
                .chain(&requested)
                .flat_map(|group| group.iter().map(move |&a| (a, group)))
                .flat_map(|(a, group)| group.iter().map(move |&b| (a, b)))
                .find(|&(a, b)| {
                    (group_of(&connected, a) == group_of(&connected, b))
                        != (group_of(&requested, a) == group_of(&requested, b))
                });
            if let (Some((a, b)), true) = (pair, std::env::var("LOGICS_DEBUG_ROUTES").is_ok()) {
                debug_reachable(world, a);
                debug_reachable(world, b);
            }
            let (from, to) = pair.map_or((String::new(), String::new()), |(a, b)| {
                (pin_name(world, a), pin_name(world, b))
            });
            return Err(BuildError::WrongNets { from, to });
        }

        Ok(BuiltCircuit { devices })
    }

    /// Builds the circuit as custom chip called `name` and makes it known, so it can be placed
    /// (also by other builders). Its switches and displays are the pins of the chip.
    ///
    /// The circuit is built in a world of its own, so it does not touch what is in `world`.
    pub fn build_chip(self, world: &mut World, name: &str) -> Result<ChipDefinition, BuildError> {
        // lend the devices and chips to the world the chip is built in
        let mut chip_world = World::new();
        chip_world.insert_resource(world.resource::<AppTypeRegistry>().clone());
        chip_world.insert_resource(world.remove_resource::<DeviceRegistry>().unwrap());
        chip_world.insert_resource(world.remove_resource::<ChipLibrary>().unwrap_or_default());
        chip_world.insert_resource(
            world
                .remove_resource::<ChipDefinitions>()
                .unwrap_or_default(),
        );

        let built = self.build(&mut chip_world).map(|_| {
            // chips used inside get their circuits
            expand_custom_chips(&mut chip_world);
            circuit_of(&mut chip_world)
        });

        world.insert_resource(chip_world.remove_resource::<DeviceRegistry>().unwrap());
        world.insert_resource(chip_world.remove_resource::<ChipLibrary>().unwrap());
        world.insert_resource(chip_world.remove_resource::<ChipDefinitions>().unwrap());
        let circuit = built?;

        let registry = world.resource::<AppTypeRegistry>().clone();
        let definition = ChipDefinition::from_circuit(name, &circuit, &registry)
            .map_err(|error| BuildError::Chip(error.to_string()))?;
        register_chip(world, definition.clone())
            .map_err(|error| BuildError::Chip(error.to_string()))?;
        Ok(definition)
    }

    /// Center and rotated size of every device body.
    fn bodies(&self, world: &World) -> Result<Vec<(Vec2, Vec2)>, BuildError> {
        let registry = world.resource::<DeviceRegistry>();
        self.devices
            .iter()
            .map(|planned| {
                let info = registry
                    .devices()
                    .find(|info| info.id == planned.id)
                    .ok_or_else(|| BuildError::UnknownDevice(planned.id.clone()))?;
                let size = match planned.quarter_turns.rem_euclid(2) {
                    0 => info.size,
                    _ => info.size.yx(),
                };
                Ok((planned.position, size))
            })
            .collect()
    }

    fn check_overlaps(&self, bodies: &[(Vec2, Vec2)]) -> Result<(), BuildError> {
        for (i, &(a, a_size)) in bodies.iter().enumerate() {
            for (j, &(b, b_size)) in bodies.iter().enumerate().skip(i + 1) {
                // bodies need a free grid line between them for wires
                let gap = (a - b).abs() - (a_size + b_size) / 2.0;
                if gap.x < 12.5 && gap.y < 12.5 {
                    return Err(BuildError::Overlap {
                        a: self.describe(DeviceRef(i)),
                        b: self.describe(DeviceRef(j)),
                    });
                }
            }
        }
        Ok(())
    }
}

/// The direction away from the body of a device for a pin at `offset` from its center,
/// the pin is on the side of the body it is closest to.
fn outward(offset: Vec2, size: Vec2) -> IVec2 {
    let distance_to_side = size / 2.0 - offset.abs();
    match distance_to_side.x <= distance_to_side.y {
        true => IVec2::new(offset.x.signum() as i32, 0),
        false => IVec2::new(0, offset.y.signum() as i32),
    }
}

/// How far apart the pins of a net are.
fn spread(pins: &[(Entity, Vec2)]) -> i64 {
    let min = pins.iter().map(|p| p.1).reduce(Vec2::min).unwrap();
    let max = pins.iter().map(|p| p.1).reduce(Vec2::max).unwrap();
    ((max - min).element_sum() * 100.0) as i64
}

fn pin_name(world: &World, pin: Entity) -> String {
    let label = &world.get::<PinModel>(pin).unwrap().label;
    let device = world.get::<crate::model::pin::PinOf>(pin).unwrap().0;
    let position = world.get::<Position>(device).unwrap().0;
    format!("pin {label} of the device at {position}")
}

/// Groups pins by their net, as sorted lists, so partitions can be compared.
fn partition<K: std::hash::Hash + Eq>(pins: impl Iterator<Item = (Entity, K)>) -> Vec<Vec<Entity>> {
    let mut groups: HashMap<K, Vec<Entity>> = HashMap::default();
    for (pin, net) in pins {
        groups.entry(net).or_default().push(pin);
    }
    let mut groups: Vec<Vec<Entity>> = groups
        .into_values()
        .map(|mut pins| {
            pins.sort();
            pins
        })
        .collect();
    groups.sort();
    groups
}

/// The pins grouped by the wires that actually connect them.
fn connected_pins(world: &mut World, pins: &[(Entity, Vec2)]) -> Vec<Vec<Entity>> {
    let segments: Vec<(Entity, Entity)> = world
        .query::<(&SegmentStart, &SegmentEnd)>()
        .iter(world)
        .map(|(start, end)| (start.0, end.0))
        .collect();

    let mut parent: EntityHashMap<Entity> = EntityHashMap::default();
    fn find(parent: &mut EntityHashMap<Entity>, entity: Entity) -> Entity {
        let mut current = entity;
        while let Some(&next) = parent.get(&current) {
            if next == current {
                break;
            }
            current = next;
        }
        current
    }
    for (a, b) in segments {
        let (a, b) = (find(&mut parent, a), find(&mut parent, b));
        if a != b {
            parent.insert(a, b);
        }
    }
    partition(pins.iter().map(|&(pin, _)| (pin, find(&mut parent, pin))))
}

/// Prints everything that is connected to `start`, for debugging routes.
fn debug_reachable(world: &mut World, start: Entity) {
    let segments: Vec<(Entity, Entity, Entity)> = world
        .query::<(Entity, &SegmentStart, &SegmentEnd)>()
        .iter(world)
        .map(|(segment, start, end)| (segment, start.0, end.0))
        .collect();
    let graph = crate::model::wire::GraphSnapshot::read(world);
    let mut seen = vec![start];
    let mut queue = vec![start];
    while let Some(endpoint) = queue.pop() {
        for &(_, a, b) in &segments {
            for (from, to) in [(a, b), (b, a)] {
                if from == endpoint && !seen.contains(&to) {
                    seen.push(to);
                    queue.push(to);
                }
            }
        }
    }
    eprintln!("connected to {}:", pin_name(world, start));
    for endpoint in seen {
        let kind = if world.get::<PinModel>(endpoint).is_some() {
            pin_name(world, endpoint)
        } else {
            "node".into()
        };
        eprintln!("  {kind} at {:?}", graph.position(endpoint));
    }
}
