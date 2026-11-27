//! Common device model types and the device registry.

use bevy::prelude::*;

use moonshine_save::save::Save;

use crate::model::{position::Position, rotation::Rotation};

/// A device with its own model and view, e.g. a clock or a binary switch.
pub trait Device: 'static + Send + Sync + Component {
    /// The components of the device model, including its pins (see [`DevicePins`](crate::model::pin::DevicePins)).
    fn create_bundle(position: Position) -> impl Bundle;
    fn device_id() -> &'static str;
}

/// Spawns the model of a device and returns its entity.
pub type SpawnDeviceFn = Box<dyn Fn(&mut Commands, Position) -> Entity + Send + Sync>;

/// All devices that can be placed, in registration order.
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

    pub fn register(
        &mut self,
        id: &'static str,
        spawn: impl Fn(&mut Commands, Position) -> Entity + Send + Sync + 'static,
    ) {
        assert!(
            self.ids().all(|registered| registered != id),
            "device {id} is registered twice"
        );
        self.devices.push((id, Box::new(spawn)));
    }
}

pub trait RegisterDevice {
    /// Registers a device with its own model and view (see [`Device`]).
    /// Logic chips are registered with [`RegisterChip`](crate::model::chips::RegisterChip) instead.
    fn register_device<T: Device>(&mut self) -> &mut Self;
}

impl RegisterDevice for App {
    fn register_device<T: Device>(&mut self) -> &mut Self {
        self.world_mut()
            .get_resource_or_init::<DeviceRegistry>()
            .register(T::device_id(), |commands, position| {
                commands.spawn(T::create_bundle(position)).id()
            });

        self
    }
}

/// Marker component for device models.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(Save, Position, Rotation)]
pub struct DeviceModel;
