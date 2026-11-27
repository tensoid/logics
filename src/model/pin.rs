//! Pin models: the signal state of a device's inputs and outputs.

use bevy::prelude::*;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use uuid::Uuid;

use crate::model::{signal::Signal, wire::WireNode, SignalState, WireNodes};

#[derive(Reflect, PartialEq, Clone)]
#[type_path = "logics"]
pub enum PinType {
    Input,
    Output,
}

//TODO: maybe make pinmodel an entity. its weird having these inside a component.
#[derive(Reflect, Clone)]
#[type_path = "logics"]
pub struct PinModel {
    pub signal_state: SignalState,
    pub pin_type: PinType,
    pub label: String,
    pub uuid: Uuid,
}

impl PinModel {
    /// Creates a new PinModel with [`PinType::Input`].
    pub fn new_input(label: String) -> Self {
        Self {
            label,
            pin_type: PinType::Input,
            signal_state: SignalState::new(Signal::Low),
            uuid: Uuid::new_v4(),
        }
    }

    /// Creates a new PinModel with [`PinType::Output`].
    pub fn new_output(label: String) -> Self {
        Self {
            label,
            pin_type: PinType::Output,
            signal_state: SignalState::new(Signal::Low),
            uuid: Uuid::new_v4(),
        }
    }
}

#[derive(Component, Reflect, Clone)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct PinModelCollection(pub Vec<PinModel>);

#[allow(dead_code)]
impl PinModelCollection {
    pub fn find_in_collections<'a>(
        uuid: Uuid,
        collections: impl Iterator<Item = &'a PinModelCollection>,
    ) -> Option<&'a PinModel> {
        for collection in collections {
            if let Some(pin_model) = collection.get_model(uuid) {
                return Some(pin_model);
            }
        }
        None
    }

    // TODO: fix this jank, maybe panic if not found i dunno
    pub fn pin_model_scope<'a, F, R>(
        collections: impl Iterator<Item = Mut<'a, PinModelCollection>>,
        uuid: Uuid,
        f: F,
    ) -> Option<R>
    where
        F: FnOnce(&mut PinModel) -> R,
    {
        for mut collection in collections {
            if let Some(pin_model) = collection.get_model_mut(uuid) {
                // Apply the closure to mutate the PinModel
                return Some(f(pin_model));
            }
        }
        None
    }

    pub fn get_model(&self, uuid: Uuid) -> Option<&PinModel> {
        self.iter().find(|m| m.uuid.eq(&uuid))
    }

    pub fn get_model_mut(&mut self, uuid: Uuid) -> Option<&mut PinModel> {
        self.iter_mut().find(|m| m.uuid.eq(&uuid))
    }

    pub fn iter_inputs(&self) -> impl Iterator<Item = &PinModel> {
        self.iter().filter(|m| m.pin_type.eq(&PinType::Input))
    }

    pub fn iter_inputs_mut(&mut self) -> impl Iterator<Item = &mut PinModel> {
        self.iter_mut().filter(|m| m.pin_type.eq(&PinType::Input))
    }

    pub fn iter_outputs(&self) -> impl Iterator<Item = &PinModel> {
        self.iter().filter(|m| m.pin_type.eq(&PinType::Output))
    }

    pub fn iter_outputs_mut(&mut self) -> impl Iterator<Item = &mut PinModel> {
        self.iter_mut().filter(|m| m.pin_type.eq(&PinType::Input))
    }

    pub fn num_inputs(&self) -> usize {
        self.iter_inputs().count()
    }

    pub fn num_outputs(&self) -> usize {
        self.iter_outputs().count()
    }

    pub fn randomize_pin_uuids(&mut self) {
        self.iter_mut().for_each(|m| m.uuid = Uuid::new_v4());
    }
}

/// Despawns all wires connected to a device when it is despawned.
pub fn on_remove_pin_model_collection(
    event: On<Remove<PinModelCollection>>,
    q_pin_model_collection: Query<&PinModelCollection>,
    q_wire_nodes: Query<(Entity, &WireNodes)>,
    mut commands: Commands,
) {
    let pin_model_collection = q_pin_model_collection.get(event.entity).unwrap();
    let uuids_in_pin_model_collection: Vec<Uuid> =
        pin_model_collection.0.iter().map(|p| p.uuid).collect();

    let mut entities_to_delete: Vec<Entity> = Vec::new();

    for (wire_entity, wire_nodes) in q_wire_nodes.iter() {
        for wire_node in wire_nodes.0.iter() {
            let WireNode::Pin(pin_uuid) = wire_node else {
                continue;
            };

            if uuids_in_pin_model_collection.contains(pin_uuid) {
                entities_to_delete.push(wire_entity);
                break;
            }
        }
    }

    for entity in entities_to_delete {
        commands.entity(entity).despawn();
    }
}

impl Deref for PinModelCollection {
    type Target = Vec<PinModel>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for PinModelCollection {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Index<&str> for PinModelCollection {
    type Output = PinModel;

    fn index(&self, index: &str) -> &Self::Output {
        self.iter().find(|m| m.label == index).unwrap()
    }
}

impl IndexMut<&str> for PinModelCollection {
    fn index_mut(&mut self, index: &str) -> &mut Self::Output {
        self.iter_mut().find(|m| m.label == index).unwrap()
    }
}
