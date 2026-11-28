//! Pin models: the inputs and outputs of a device.
//!
//! Every pin is its own entity, linked to its device with the [`PinOf`] relationship.
//! Wire segments connect to pins directly, see [`crate::model::wire`].

use bevy::prelude::*;
use moonshine_save::save::Save;

use crate::model::{position::Position, rotation::Rotation, signal::SignalState};

#[derive(Reflect, PartialEq, Eq, Clone, Copy, Debug)]
#[type_path = "logics"]
pub enum PinType {
    Input,
    Output,
}

/// A pin of a device. The signal on the pin is stored in its [`SignalState`].
#[derive(Component, Reflect, Clone, Debug)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(Save, SignalState)]
pub struct PinModel {
    pub pin_type: PinType,
    pub label: String,
    /// Where the pin is, relative to the center of its device before rotation,
    /// see [`crate::model::devices::layout`].
    pub offset: Vec2,
    /// The number of bits, 1 for a single wire, more for a bus.
    pub width: u8,
}

impl PinModel {
    pub fn input(label: impl Into<String>, offset: Vec2) -> Self {
        Self {
            pin_type: PinType::Input,
            label: label.into(),
            offset,
            width: 1,
        }
    }

    /// The same pin with `width` bits.
    pub fn with_width(mut self, width: u8) -> Self {
        self.width = width;
        self
    }

    pub fn output(label: impl Into<String>, offset: Vec2) -> Self {
        Self {
            pin_type: PinType::Output,
            label: label.into(),
            offset,
            width: 1,
        }
    }

    /// The position of the pin on the board, for a device at `position` with `rotation`.
    pub fn position(&self, position: Position, rotation: Rotation) -> Vec2 {
        position.0 + rotation.rotate(self.offset)
    }

    pub fn is_input(&self) -> bool {
        self.pin_type == PinType::Input
    }

    pub fn is_output(&self) -> bool {
        self.pin_type == PinType::Output
    }
}

/// The device a pin belongs to.
#[derive(Component, Reflect, Debug)]
#[type_path = "logics"]
#[reflect(Component, FromWorld)]
#[relationship(relationship_target = DevicePins)]
pub struct PinOf(#[entities] pub Entity);

impl FromWorld for PinOf {
    fn from_world(_world: &mut World) -> Self {
        Self(Entity::PLACEHOLDER)
    }
}

/// All pins of a device, in the order they were spawned.
/// Despawning the device despawns its pins.
///
/// Saved as well, because relationship hooks do not run when loading.
#[derive(Component, Reflect, Default, Debug)]
#[type_path = "logics"]
#[reflect(Component, Default)]
#[relationship_target(relationship = PinOf, linked_spawn)]
pub struct DevicePins(Vec<Entity>);

impl DevicePins {
    /// Finds the pin with the given label.
    pub fn find(&self, q_pins: &Query<&PinModel>, label: &str) -> Option<Entity> {
        self.0
            .iter()
            .copied()
            .find(|&pin| q_pins.get(pin).is_ok_and(|pin| pin.label == label))
    }

    /// All pins together with their models, in order.
    pub fn with_models<'a>(&self, q_pins: &'a Query<&PinModel>) -> Vec<(Entity, &'a PinModel)> {
        self.0
            .iter()
            .filter_map(|&pin| q_pins.get(pin).ok().map(|model| (pin, model)))
            .collect()
    }
}

impl std::ops::Deref for DevicePins {
    type Target = [Entity];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Triggered on a device whose pins changed (e.g. its width), its view has to be rebuilt.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct PinsChanged {
    pub entity: Entity,
}

/// Gives a device the given pins, matched with its current pins by their labels:
/// pins that still exist keep their wires and signal and are updated (place, width),
/// new pins are added and pins that are gone are removed together with their wires.
pub fn set_pins(world: &mut World, device: Entity, pins: Vec<PinModel>) {
    let current: Vec<Entity> = world
        .get::<DevicePins>(device)
        .map(|pins| pins.to_vec())
        .unwrap_or_default();
    let mut existing: bevy::platform::collections::HashMap<String, Entity> = current
        .into_iter()
        .filter_map(|pin| Some((world.get::<PinModel>(pin)?.label.clone(), pin)))
        .collect();
    for model in pins {
        match existing.remove(&model.label) {
            Some(pin) => {
                world.entity_mut(pin).insert(model);
            }
            None => {
                world.spawn((model, PinOf(device)));
            }
        }
    }
    for pin in existing.into_values() {
        world.entity_mut(pin).despawn();
    }
    world.trigger(PinsChanged { entity: device });
}
