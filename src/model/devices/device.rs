//! Common device model types and the device registry.

use bevy::prelude::*;

use crate::model::{base::Model, position::Position};

pub trait Device: 'static + Send + Sync + Component {
    //TODO: add eval method (tick, simulate)
    fn create_bundle(position: Position) -> impl Bundle;
    fn device_id() -> &'static str;
}

/// Spawns the model of a device and returns its entity.
pub type SpawnDeviceFn = fn(&mut Commands, Position) -> Entity;

/// All registered devices, in registration order.
#[derive(Resource, Default)]
pub struct DeviceRegistry {
    devices: Vec<(&'static str, SpawnDeviceFn)>,
}

impl DeviceRegistry {
    /// Ids of all registered devices.
    pub fn ids(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.devices.iter().map(|(id, _)| *id)
    }

    /// Spawns the model of the device with the given id,
    /// returns `None` if no such device is registered.
    pub fn spawn(&self, id: &str, commands: &mut Commands, position: Position) -> Option<Entity> {
        self.devices
            .iter()
            .find(|(device_id, _)| *device_id == id)
            .map(|(_, spawn)| spawn(commands, position))
    }
}

pub trait RegisterDevice {
    fn register_device<T: Device>(&mut self) -> &mut Self;
}

impl RegisterDevice for App {
    fn register_device<T: Device>(&mut self) -> &mut Self {
        self.world_mut()
            .get_resource_or_insert_with(DeviceRegistry::default)
            .devices
            .push((T::device_id(), spawn_device_model::<T>));

        self
    }
}

fn spawn_device_model<T: Device>(commands: &mut Commands, position: Position) -> Entity {
    commands.spawn(T::create_bundle(position)).id()
}

/// Marker component for device models
#[derive(Component, Reflect, Clone)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct DeviceModel;

#[derive(Bundle, Clone)]
pub struct DeviceModelBundle {
    device_model: DeviceModel,
    model: Model,
}

impl DeviceModelBundle {
    pub fn new(position: Position) -> Self {
        Self {
            device_model: DeviceModel,
            model: Model::from_position(position),
        }
    }
}
