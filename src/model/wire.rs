//! Wire and wire joint models.

use bevy::prelude::*;
use uuid::Uuid;

use crate::model::{base::Model, position::Position, signal::Signal, ModelRegistry, SignalState};

//TODO: rename
#[derive(Clone, Reflect, Debug, PartialEq, Eq, Hash)]
#[type_path = "logics"]
pub enum WireNode {
    Pin(Uuid),
    Joint(Uuid),
}

#[derive(Component, Reflect, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[type_path = "logics"]
#[reflect(Component, Default)]
pub struct WireNodes(pub Vec<WireNode>);

/// Marker component for wire models
#[derive(Component, Reflect, Clone)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct WireModel;

#[derive(Bundle)]
pub struct WireModelBundle {
    pub wire_model: WireModel,
    pub wire_nodes: WireNodes,
    pub model: Model,
    pub signal_state: SignalState,
}

impl WireModelBundle {
    pub fn new(wire_nodes: Vec<WireNode>) -> Self {
        Self {
            wire_model: WireModel,
            model: Model::new(),
            wire_nodes: WireNodes(wire_nodes),
            signal_state: SignalState::new(Signal::Low),
        }
    }
}

/// HACK:
/// Failsafe for when a wire is being deleted but its wire joints arent.
/// Should be obsolete once wires can survive without needing to be connected to a device.
pub fn on_remove_wire(
    event: On<Remove<WireNodes>>,
    q_wires: Query<&WireNodes>,
    model_registry: Res<ModelRegistry>,
    mut commands: Commands,
) {
    let wire_nodes = q_wires.get(event.entity).unwrap();

    let mut entities_to_delete: Vec<Entity> = Vec::new();

    for wire_node in wire_nodes.0.iter() {
        let WireNode::Joint(wire_joint) = wire_node else {
            continue;
        };

        if let Some(entity) = model_registry.try_get_model_entity(wire_joint) {
            entities_to_delete.push(entity);
        }
    }

    for entity in entities_to_delete {
        commands.entity(entity).try_despawn();
    }
}

#[derive(Component, Reflect)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct WireJointModel;

#[derive(Bundle)]
pub struct WireJointModelBundle {
    pub wire_joint: WireJointModel,
    pub signal_state: SignalState,
    pub model: Model,
}

impl WireJointModelBundle {
    pub fn new(position: Position) -> Self {
        Self {
            wire_joint: WireJointModel,
            signal_state: SignalState::new(Signal::Low),
            model: Model::from_position(position),
        }
    }
}
