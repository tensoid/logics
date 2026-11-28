//! Common device model types and the device registry.

use bevy::prelude::*;

use moonshine_save::save::Save;

use crate::model::{position::Position, rotation::Rotation};

/// What kind of device it is, used to group devices (e.g. in the chip selector).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DeviceCategory {
    Gates,
    /// Multiplexers and decoders.
    Plexers,
    /// Flip-flops, registers and counters.
    FlipFlops,
    /// Adders and comparators.
    Arithmetic,
    InputOutput,
    /// Custom chips, see [`crate::model::devices::custom_chip`].
    Custom,
}

impl DeviceCategory {
    pub const ALL: [Self; 6] = [
        Self::Gates,
        Self::Plexers,
        Self::FlipFlops,
        Self::Arithmetic,
        Self::InputOutput,
        Self::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Gates => "Gates",
            Self::Plexers => "Plexers",
            Self::FlipFlops => "Memory",
            Self::Arithmetic => "Arithmetic",
            Self::InputOutput => "Input / Output",
            Self::Custom => "Custom",
        }
    }
}

/// A short symbol describing a device, shown on its preview in the chip selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceSymbol {
    Text(&'static str),
    /// The power icon of the binary switch.
    Power,
}

/// Everything known about a device without spawning it.
#[derive(Clone, Copy, Debug)]
pub struct DeviceInfo {
    /// Unique id, also shown as name of the device.
    pub id: &'static str,
    pub category: DeviceCategory,
    pub inputs: usize,
    pub outputs: usize,
    pub symbol: DeviceSymbol,
    /// Size of the device body before rotation, see [`crate::model::devices::layout`].
    pub size: Vec2,
}

/// A device with its own model and view, e.g. a clock or a binary switch.
pub trait Device: 'static + Send + Sync + Component {
    /// The components of the device model, including its pins (see [`DevicePins`](crate::model::pin::DevicePins)).
    fn create_bundle(position: Position) -> impl Bundle;
    fn info() -> DeviceInfo;
}

/// Spawns the model of a device and returns its entity.
pub type SpawnDeviceFn = Box<dyn Fn(&mut Commands, Position) -> Entity + Send + Sync>;

/// All devices that can be placed, in registration order.
#[derive(Resource, Default)]
pub struct DeviceRegistry {
    devices: Vec<(DeviceInfo, SpawnDeviceFn)>,
}

impl DeviceRegistry {
    /// All registered devices.
    pub fn devices(&self) -> impl Iterator<Item = &DeviceInfo> + '_ {
        self.devices.iter().map(|(info, _)| info)
    }

    /// Spawns the model of the device with the given id,
    /// returns `None` if no such device is registered.
    pub fn spawn(&self, id: &str, commands: &mut Commands, position: Position) -> Option<Entity> {
        self.devices
            .iter()
            .find(|(info, _)| info.id == id)
            .map(|(_, spawn)| spawn(commands, position))
    }

    pub fn register(
        &mut self,
        info: DeviceInfo,
        spawn: impl Fn(&mut Commands, Position) -> Entity + Send + Sync + 'static,
    ) {
        assert!(
            self.devices().all(|registered| registered.id != info.id),
            "device {} is registered twice",
            info.id
        );
        self.devices.push((info, Box::new(spawn)));
    }

    /// Registers a device, or replaces the device with the same id.
    pub fn register_or_replace(
        &mut self,
        info: DeviceInfo,
        spawn: impl Fn(&mut Commands, Position) -> Entity + Send + Sync + 'static,
    ) {
        match self
            .devices
            .iter_mut()
            .find(|(registered, _)| registered.id == info.id)
        {
            Some(registered) => *registered = (info, Box::new(spawn)),
            None => self.devices.push((info, Box::new(spawn))),
        }
    }

    /// The device with the given id.
    pub fn info(&self, id: &str) -> Option<&DeviceInfo> {
        self.devices().find(|info| info.id == id)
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
            .register(T::info(), |commands, position| {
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

/// The largest width of a bus.
pub const MAX_WIDTH: u8 = 32;

/// The width of the buses of a device whose width can be set (bus parts, splitters, ...).
/// See [`set_device_width`](crate::model::devices::width::set_device_width).
#[derive(Component, Reflect, Clone, Copy, Debug, PartialEq, Eq)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct DeviceWidth(pub u8);
