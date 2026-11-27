//! Wire and wire joint models.
//!
//! A wire connects two pins: it starts at the pin in [`WireStart`] and ends at the pin in [`WireEnd`].
//! While a wire is being placed it has no [`WireEnd`] yet.
//! In between, a wire can bend at [`WireJointModel`]s, which belong to exactly one wire.
//!
//! Despawning a pin despawns its wires, despawning a wire despawns its joints.
//!
//! The relationship targets ([`StartOfWires`], [`EndOfWires`], [`WireJoints`]) are saved as well,
//! because relationship hooks do not run when loading.

use bevy::prelude::*;
use moonshine_save::save::Save;

use crate::model::{position::Position, signal::SignalState};

/// Marker component for wire models.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(Save, SignalState)]
pub struct WireModel;

/// The pin a wire starts at.
#[derive(Component, Reflect, Debug)]
#[type_path = "logics"]
#[reflect(Component, FromWorld)]
#[relationship(relationship_target = StartOfWires)]
pub struct WireStart(#[entities] pub Entity);

/// The pin a wire ends at.
#[derive(Component, Reflect, Debug)]
#[type_path = "logics"]
#[reflect(Component, FromWorld)]
#[relationship(relationship_target = EndOfWires)]
pub struct WireEnd(#[entities] pub Entity);

/// All wires starting at a pin.
#[derive(Component, Reflect, Default, Debug)]
#[type_path = "logics"]
#[reflect(Component, Default)]
#[relationship_target(relationship = WireStart, linked_spawn)]
pub struct StartOfWires(Vec<Entity>);

/// All wires ending at a pin.
#[derive(Component, Reflect, Default, Debug)]
#[type_path = "logics"]
#[reflect(Component, Default)]
#[relationship_target(relationship = WireEnd, linked_spawn)]
pub struct EndOfWires(Vec<Entity>);

impl FromWorld for WireStart {
    fn from_world(_world: &mut World) -> Self {
        Self(Entity::PLACEHOLDER)
    }
}

impl FromWorld for WireEnd {
    fn from_world(_world: &mut World) -> Self {
        Self(Entity::PLACEHOLDER)
    }
}

/// A point a wire bends at.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(Save, Position)]
pub struct WireJointModel;

/// The wire a joint belongs to.
#[derive(Component, Reflect, Debug)]
#[type_path = "logics"]
#[reflect(Component, FromWorld)]
#[relationship(relationship_target = WireJoints)]
pub struct JointOf(#[entities] pub Entity);

impl FromWorld for JointOf {
    fn from_world(_world: &mut World) -> Self {
        Self(Entity::PLACEHOLDER)
    }
}

/// All joints of a wire, in order from the start to the end of the wire.
#[derive(Component, Reflect, Default, Debug)]
#[type_path = "logics"]
#[reflect(Component, Default)]
#[relationship_target(relationship = JointOf, linked_spawn)]
pub struct WireJoints(Vec<Entity>);

impl std::ops::Deref for WireJoints {
    type Target = [Entity];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
