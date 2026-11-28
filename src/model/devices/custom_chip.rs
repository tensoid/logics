//! Custom chips: circuits that are used as chips.
//!
//! A [`ChipDefinition`] is a whole circuit, stored as text in the save file format.
//! Its switches and hex inputs become the inputs of the chip, its displays and hex displays
//! its outputs (see [`ChipDefinition::from_circuit`] for the order and the pin names).
//!
//! A placed chip ([`CustomChip`]) is expanded: a copy of its circuit is spawned and every entity
//! of the copy is linked to the chip with [`InsideChip`]. The copy is simulated like any other
//! circuit, the netlist only joins each pin of the chip with the pin inside that it stands for
//! ([`ChipInterface`]). The entities inside a chip are hidden: they have no views, they cannot
//! be selected and the wire cleanup leaves them alone. They are saved, so the state inside
//! a chip (flip-flops, clocks) is kept, and they are despawned together with the chip.
//!
//! Every save file stores the definitions of the chips used in it ([`EmbeddedChips`]),
//! so it can be loaded even where those chips are not in the chip library.

use bevy::{
    asset::{AssetPath, LoadFromPath, UntypedHandle},
    ecs::{entity::EntityHashMap, observer::ObservedBy},
    platform::collections::{HashMap, HashSet},
    prelude::*,
    world_serialization::{serde::WorldDeserializer, DynamicWorld, DynamicWorldBuilder},
};
use moonshine_save::save::Save;
use serde::de::DeserializeSeed;

use crate::notification::{notify, Notification};

use crate::model::{
    devices::{
        binary_io::{BinaryDisplay, BinarySwitch},
        device::{DeviceCategory, DeviceInfo, DeviceModel, DeviceRegistry, DeviceSymbol},
        hex::{HexDisplay, HexInput},
        layout::{chip_size, pin_offset, Side, PIN_GAP},
    },
    pin::{DevicePins, PinModel, PinOf},
    position::Position,
};

/// The name of a device. The names of switches and displays are the names of the pins
/// of a custom chip made from their circuit.
#[derive(Component, Reflect, Clone, Debug, Default, PartialEq)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct DeviceName(pub String);

/// A placed custom chip, by the name of its [`ChipDefinition`].
#[derive(Component, Reflect, Clone, Debug, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct CustomChip {
    pub name: String,
}

/// The custom chip an entity belongs to: a device, pin, wire segment or node of its circuit.
#[derive(Component, Reflect, Debug)]
#[type_path = "logics"]
#[reflect(Component, FromWorld)]
#[relationship(relationship_target = ChipInternals)]
pub struct InsideChip(#[entities] pub Entity);

impl FromWorld for InsideChip {
    fn from_world(_world: &mut World) -> Self {
        Self(Entity::PLACEHOLDER)
    }
}

/// Everything inside a custom chip, despawned together with it.
#[derive(Component, Reflect, Default, Debug)]
#[type_path = "logics"]
#[reflect(Component, Default)]
#[relationship_target(relationship = InsideChip, linked_spawn)]
pub struct ChipInternals(Vec<Entity>);

/// The pins of a custom chip and the pins inside the chip they are joined with,
/// `outer[i]` with `inner[i]`. Pins are matched by their labels.
#[derive(Component, Reflect, Default, Debug)]
#[type_path = "logics"]
#[reflect(Component, Default)]
pub struct ChipInterface {
    #[entities]
    pub outer: Vec<Entity>,
    #[entities]
    pub inner: Vec<Entity>,
}

impl ChipInterface {
    pub fn pairs(&self) -> impl Iterator<Item = (Entity, Entity)> + '_ {
        self.outer.iter().copied().zip(self.inner.iter().copied())
    }
}

/// A pin of a custom chip: its label and the pin inside the circuit it stands for,
/// as entity bits of the stored circuit.
#[derive(Reflect, Clone, Debug, PartialEq)]
#[type_path = "logics"]
pub struct InterfacePin {
    pub label: String,
    pub pin: u64,
}

/// A circuit that can be placed as chip.
#[derive(Reflect, Clone, Debug, PartialEq)]
#[type_path = "logics"]
pub struct ChipDefinition {
    pub name: String,
    /// The input pins, from the bottom of the chip to the top.
    pub inputs: Vec<InterfacePin>,
    /// The output pins, from the bottom of the chip to the top.
    pub outputs: Vec<InterfacePin>,
    /// The circuit in the save file format, without resources.
    pub circuit: String,
}

/// The definitions of the custom chips used in the circuit, saved with it.
#[derive(Resource, Reflect, Clone, Default, Debug)]
#[type_path = "logics"]
#[reflect(Resource, Default)]
pub struct EmbeddedChips(pub Vec<ChipDefinition>);

/// All known chip definitions, with their circuits ready to be spawned.
#[derive(Resource, Default)]
pub struct ChipDefinitions {
    chips: HashMap<String, KnownChip>,
}

struct KnownChip {
    definition: ChipDefinition,
    circuit: DynamicWorld,
}

impl ChipDefinitions {
    pub fn get(&self, name: &str) -> Option<&ChipDefinition> {
        self.chips.get(name).map(|chip| &chip.definition)
    }
}

#[derive(Debug, PartialEq)]
pub enum ChipError {
    /// The circuit has no switches or displays, so the chip would have no pins.
    NoPins,
    /// A builtin device already has this name.
    NameTaken(String),
    /// The circuit could not be read.
    Invalid(String),
}

impl std::fmt::Display for ChipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoPins => write!(f, "the circuit has no switches or displays to use as pins"),
            Self::NameTaken(name) => write!(f, "a builtin device is already called {name}"),
            Self::Invalid(error) => write!(f, "the circuit could not be read: {error}"),
        }
    }
}

impl std::error::Error for ChipError {}

/// Asset handles are not used in circuits, loading one is a bug.
struct NoAssets;

impl LoadFromPath for NoAssets {
    fn load_from_path_erased(
        &mut self,
        _type_id: std::any::TypeId,
        path: AssetPath<'static>,
    ) -> UntypedHandle {
        panic!("circuits do not contain assets, but {path} was loaded");
    }
}

/// The circuit in `world`: every saved entity, without resources.
pub fn circuit_of(world: &mut World) -> DynamicWorld {
    let entities: Vec<Entity> = world
        .query_filtered::<Entity, With<Save>>()
        .iter(world)
        .collect();
    circuit_of_entities(world, entities)
}

/// The circuit made of the given entities, which have to contain everything they refer to.
pub fn circuit_of_entities(world: &World, entities: Vec<Entity>) -> DynamicWorld {
    let registry = world.resource::<AppTypeRegistry>().read();
    DynamicWorldBuilder::from_world(world, &registry)
        .deny_all_resources()
        .deny_component::<ObservedBy>()
        .extract_entities(entities.into_iter())
        .build()
}

fn read_circuit(text: &str, registry: &AppTypeRegistry) -> Result<DynamicWorld, ChipError> {
    let registry = registry.read();
    let mut deserializer =
        ron::Deserializer::from_str(text).map_err(|error| ChipError::Invalid(error.to_string()))?;
    let mut circuit = WorldDeserializer {
        type_registry: &registry,
        load_from_path: &mut NoAssets,
    }
    .deserialize(&mut deserializer)
    .map_err(|error| ChipError::Invalid(error.to_string()))?;
    circuit.resources.clear();
    Ok(circuit)
}

fn write_circuit(circuit: &DynamicWorld, registry: &AppTypeRegistry) -> Result<String, ChipError> {
    circuit
        .serialize(&registry.read())
        .map_err(|error| ChipError::Invalid(error.to_string()))
}

impl ChipDefinition {
    /// The definition of a chip made from `circuit`.
    ///
    /// Switches and hex inputs become inputs on the left, displays and hex displays outputs on
    /// the right, in the order they have in the circuit from top to bottom (left to right if
    /// they are at the same height). A pin is named after its device ([`DeviceName`]),
    /// a hex device has four pins with the bit appended to its name (`A0` to `A3`).
    /// Unnamed devices are called `I1`, `I2`, ... and `O1`, `O2`, ...
    pub fn from_circuit(
        name: &str,
        circuit: &DynamicWorld,
        registry: &AppTypeRegistry,
    ) -> Result<Self, ChipError> {
        // spawn the circuit into an empty world to look at it
        let mut scratch = World::new();
        scratch.insert_resource(registry.clone());
        let mut entity_map = EntityHashMap::default();
        circuit
            .write_to_world(&mut scratch, &mut entity_map)
            .map_err(|error| ChipError::Invalid(error.to_string()))?;
        let stored: EntityHashMap<Entity> = entity_map
            .iter()
            .map(|(&stored, &spawned)| (spawned, stored))
            .collect();

        #[allow(clippy::type_complexity)]
        let mut devices: Vec<(Vec2, Vec<Entity>, Option<String>, bool, bool)> = scratch
            .query_filtered::<(
                &Position,
                &DevicePins,
                Option<&DeviceName>,
                Has<BinarySwitch>,
                Has<HexInput>,
                Has<BinaryDisplay>,
                Has<HexDisplay>,
            ), Without<InsideChip>>()
            .iter(&scratch)
            .filter(|(.., switch, hex_in, display, hex_out)| {
                *switch || *hex_in || *display || *hex_out
            })
            .map(|(position, pins, name, switch, hex_in, _, hex_out)| {
                let is_input = switch || hex_in;
                let is_hex = hex_in || hex_out;
                (
                    position.0,
                    pins.to_vec(),
                    name.map(|name| name.0.clone()),
                    is_input,
                    is_hex,
                )
            })
            .collect();
        // top to bottom, then left to right
        devices.sort_by(|a, b| b.0.y.total_cmp(&a.0.y).then(a.0.x.total_cmp(&b.0.x)));

        let mut sides = [Vec::new(), Vec::new()];
        for is_input in [true, false] {
            let side = &mut sides[usize::from(!is_input)];
            let devices = devices.iter().filter(|device| device.3 == is_input);
            for (number, (_, pins, name, _, is_hex)) in devices.enumerate() {
                let base = name.clone().unwrap_or_else(|| {
                    format!("{}{}", if is_input { "I" } else { "O" }, number + 1)
                });
                match is_hex {
                    // the highest bit on top
                    true => side.extend(
                        pins.iter()
                            .enumerate()
                            .rev()
                            .map(|(bit, &pin)| (format!("{base}{bit}"), pin)),
                    ),
                    false => side.extend(pins.first().map(|&pin| (base, pin))),
                }
            }
        }

        let mut used = HashSet::new();
        let [inputs, outputs] = sides.map(|side| {
            side.into_iter()
                // pins are stored from the bottom
                .rev()
                .map(|(label, pin)| {
                    let mut unique = label.clone();
                    let mut count = 1;
                    while !used.insert(unique.clone()) {
                        count += 1;
                        unique = format!("{label}_{count}");
                    }
                    InterfacePin {
                        label: unique,
                        pin: stored[&pin].to_bits(),
                    }
                })
                .collect::<Vec<_>>()
        });
        if inputs.is_empty() && outputs.is_empty() {
            return Err(ChipError::NoPins);
        }

        Ok(Self {
            name: name.to_string(),
            inputs,
            outputs,
            circuit: write_circuit(circuit, registry)?,
        })
    }

    /// The definition of a chip made from the circuit in a save file.
    pub fn from_save_file(
        name: &str,
        text: &str,
        registry: &AppTypeRegistry,
    ) -> Result<Self, ChipError> {
        Self::from_circuit(name, &read_circuit(text, registry)?, registry)
    }

    /// The size of the chip: like a builtin chip with as many pins,
    /// but wide enough for its name and the labels of its pins.
    pub fn size(&self) -> Vec2 {
        let size = chip_size(self.inputs.len(), self.outputs.len());
        let longest = |pins: &[InterfacePin]| {
            pins.iter()
                .map(|pin| pin.label.chars().count())
                .max()
                .unwrap_or(0) as f32
        };
        // rough widths of the characters of pin labels and the name, and some space
        let needed = (longest(&self.inputs) + longest(&self.outputs)) * 7.0
            + self.name.chars().count() as f32 * 10.0
            + 30.0;
        // a whole number of pin gaps, so the pins stay on the grid
        let width = (needed / PIN_GAP).ceil() * PIN_GAP;
        Vec2::new(size.x.max(width), size.y)
    }

    /// The pins of a placed chip: inputs on the left, outputs on the right.
    fn pins(&self) -> Vec<PinModel> {
        let size = self.size();
        let side = |pins: &[InterfacePin], side: Side, pin: fn(String, Vec2) -> PinModel| {
            pins.iter()
                .enumerate()
                .map(|(index, interface)| {
                    pin(
                        interface.label.clone(),
                        pin_offset(size, side, index, pins.len()),
                    )
                })
                .collect::<Vec<_>>()
        };
        let mut pins = side(&self.inputs, Side::Left, PinModel::input);
        pins.extend(side(&self.outputs, Side::Right, PinModel::output));
        pins
    }

    fn info(&self) -> DeviceInfo {
        DeviceInfo {
            id: self.name.clone().leak(),
            category: DeviceCategory::Custom,
            inputs: self.inputs.len(),
            outputs: self.outputs.len(),
            symbol: DeviceSymbol::Text(symbol(&self.name).leak()),
            size: self.size(),
        }
    }
}

/// A short symbol for the chip selector: the first letters of the name.
fn symbol(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .take(3)
        .collect::<String>()
        .to_uppercase()
}

/// Makes a chip definition known, so it can be placed. A definition with the same name
/// is replaced, chips that are already placed keep their circuit.
pub fn register_chip(world: &mut World, definition: ChipDefinition) -> Result<(), ChipError> {
    let registry = world.resource::<AppTypeRegistry>().clone();
    let circuit = read_circuit(&definition.circuit, &registry)?;

    let mut devices = world.resource_mut::<DeviceRegistry>();
    let builtin = devices
        .devices()
        .any(|info| info.id == definition.name && info.category != DeviceCategory::Custom);
    if builtin {
        return Err(ChipError::NameTaken(definition.name));
    }

    let name = definition.name.clone();
    let pins = definition.pins();
    devices.register_or_replace(definition.info(), move |commands, position| {
        commands
            .spawn((
                CustomChip { name: name.clone() },
                position,
                DevicePins::spawn(SpawnIter(pins.clone().into_iter())),
            ))
            .id()
    });

    world.resource_mut::<ChipDefinitions>().chips.insert(
        definition.name.clone(),
        KnownChip {
            definition,
            circuit,
        },
    );
    Ok(())
}

/// Spawns the circuit of every placed custom chip that has none yet
/// (it was just placed or pasted).
pub fn expand_custom_chips(world: &mut World) {
    let chips: Vec<(Entity, String)> = world
        .query_filtered::<(Entity, &CustomChip), Without<ChipInternals>>()
        .iter(world)
        .map(|(chip, custom)| (chip, custom.name.clone()))
        .collect();

    for (chip, name) in chips {
        world.resource_scope(|world, definitions: Mut<ChipDefinitions>| {
            let Some(known) = definitions.chips.get(&name) else {
                warn_once!("Unknown custom chip {name}");
                return;
            };

            let mut entity_map = EntityHashMap::default();
            if let Err(error) = known.circuit.write_to_world(world, &mut entity_map) {
                error!("Failed to expand custom chip {name}: {error}");
                return;
            }
            for &inside in entity_map.values() {
                // entities inside nested chips already belong to their chip
                if world.get::<InsideChip>(inside).is_none() {
                    world.entity_mut(inside).insert(InsideChip(chip));
                }
            }

            // join the pins of the chip with the pins inside by their labels
            let outer: HashMap<String, Entity> = world
                .get::<DevicePins>(chip)
                .map(|pins| pins.to_vec())
                .unwrap_or_default()
                .into_iter()
                .filter_map(|pin| Some((world.get::<PinModel>(pin)?.label.clone(), pin)))
                .collect();
            let mut interface = ChipInterface::default();
            for pin in known
                .definition
                .inputs
                .iter()
                .chain(&known.definition.outputs)
            {
                let (Some(&outer), Some(&inner)) = (
                    outer.get(&pin.label),
                    entity_map.get(&Entity::from_bits(pin.pin)),
                ) else {
                    continue;
                };
                interface.outer.push(outer);
                interface.inner.push(inner);
            }
            world.entity_mut(chip).insert(interface);
        });
    }
}

/// Triggered on a placed chip that was updated to a new definition, its view has to be rebuilt.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct ChipUpdated {
    pub entity: Entity,
}

/// Updates a placed chip to the current definition of its chip.
///
/// The circuit inside is replaced (its state is lost). Pins are matched by their labels:
/// pins that still exist keep their wires and get their new place, new pins are added and
/// pins that are gone are removed together with their wires.
/// The new circuit is spawned by [`expand_custom_chips`].
fn update_chip(world: &mut World, chip: Entity, definition: &ChipDefinition) {
    let inside: Vec<Entity> = world
        .get::<ChipInternals>(chip)
        .map(|internals| internals.iter().collect())
        .unwrap_or_default();
    for entity in inside {
        // nested chips despawn their own circuits, some entities are gone already
        if let Ok(entity) = world.get_entity_mut(entity) {
            entity.despawn();
        }
    }
    world
        .entity_mut(chip)
        .remove::<(ChipInterface, ChipInternals)>();

    let pins: Vec<Entity> = world
        .get::<DevicePins>(chip)
        .map(|pins| pins.to_vec())
        .unwrap_or_default();
    let mut existing: HashMap<String, Entity> = pins
        .into_iter()
        .filter_map(|pin| Some((world.get::<PinModel>(pin)?.label.clone(), pin)))
        .collect();
    for model in definition.pins() {
        match existing.remove(&model.label) {
            Some(pin) => {
                world.entity_mut(pin).insert(model);
            }
            None => {
                world.spawn((model, PinOf(chip)));
            }
        }
    }
    for pin in existing.into_values() {
        world.entity_mut(pin).despawn();
    }

    world.trigger(ChipUpdated { entity: chip });
}

/// Updates every placed chip called `name` (also inside other chips) to the current definition,
/// and the definition embedded in the circuit. Returns how many chips were updated.
pub fn update_placed_chips(world: &mut World, name: &str) -> usize {
    let Some(definition) = world.resource::<ChipDefinitions>().get(name).cloned() else {
        return 0;
    };
    let chips: Vec<Entity> = world
        .query::<(Entity, &CustomChip)>()
        .iter(world)
        .filter(|(_, chip)| chip.name == name)
        .map(|(entity, _)| entity)
        .collect();
    for &chip in &chips {
        // the chip may be gone already, if it was inside an updated chip
        if world.get_entity(chip).is_ok() {
            update_chip(world, chip, &definition);
        }
    }
    expand_custom_chips(world);

    let mut embedded = world.resource_mut::<EmbeddedChips>();
    if let Some(embedded) = embedded.0.iter_mut().find(|embedded| embedded.name == name) {
        *embedded = definition;
    }
    chips.len()
}

/// Updates the placed chips whose definition changed since the circuit was saved
/// (the chip was edited in the chip library).
pub fn update_outdated_chips(world: &mut World) {
    let embedded = world.resource::<EmbeddedChips>().0.clone();
    for definition in embedded {
        let outdated = world
            .resource::<ChipDefinitions>()
            .get(&definition.name)
            .is_some_and(|known| *known != definition);
        if outdated {
            let count = update_placed_chips(world, &definition.name);
            let text = format!(
                "Updated {count} placed {} to the chip library",
                definition.name
            );
            notify(world, Notification::info(text));
            // the circuit is not the one in the file anymore
            world.write_message(crate::model::editor::EditCommitted);
        }
    }
}

/// Keeps the definition of every placed chip in [`EmbeddedChips`], so it is saved.
///
/// While a chip is expanded, the chips inside it are added as well. Their definitions are not
/// needed (their circuits are part of the expanded circuit), and [`ChipDefinitions`] is in use.
pub fn embed_chip_definition(
    event: On<Add<CustomChip>>,
    q_chips: Query<&CustomChip, Without<InsideChip>>,
    definitions: Option<Res<ChipDefinitions>>,
    mut embedded: ResMut<EmbeddedChips>,
) {
    let Some(definitions) = definitions else {
        return;
    };
    let Some(definition) = q_chips
        .get(event.entity)
        .ok()
        .and_then(|chip| definitions.get(&chip.name))
    else {
        return;
    };
    match embedded
        .0
        .iter_mut()
        .find(|embedded| embedded.name == definition.name)
    {
        Some(embedded) if embedded == definition => {}
        Some(embedded) => *embedded = definition.clone(),
        None => embedded.0.push(definition.clone()),
    }
}

/// Makes the chips embedded in a loaded save file known, unless a chip with the same name is.
pub fn register_embedded_chips(world: &mut World) {
    let embedded = world.resource::<EmbeddedChips>().0.clone();
    for definition in embedded {
        if world
            .resource::<ChipDefinitions>()
            .get(&definition.name)
            .is_some()
        {
            continue;
        }
        let name = definition.name.clone();
        if let Err(error) = register_chip(world, definition) {
            let text = format!("Failed to load the chip {name} of this circuit: {error}");
            notify(world, Notification::error(text));
        }
    }
}
