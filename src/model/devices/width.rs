//! Changing the width of a device: the pins are rebuilt with the new width.

use bevy::prelude::*;

use crate::model::{
    chips::ChipLibrary,
    devices::{
        bus::{bus_input_pins, bus_output_pins, splitter_pins, BusInput, BusOutput, Splitter},
        device::{DeviceWidth, MAX_WIDTH},
        generic_chip::GenericChip,
        memory::{mask_contents, memory_pins, AddressWidth},
    },
    pin::{set_pins, PinModel},
};

/// The pins of `device` with `width` bits, `None` if its width can not be set.
fn pins_for_width(world: &World, device: Entity, width: u8) -> Option<Vec<PinModel>> {
    let entity = world.get_entity(device).ok()?;
    if entity.contains::<BusInput>() {
        return Some(bus_input_pins(width));
    }
    if entity.contains::<BusOutput>() {
        return Some(bus_output_pins(width));
    }
    if entity.contains::<Splitter>() {
        return Some(splitter_pins(width));
    }
    if let Some(address) = entity.get::<AddressWidth>() {
        return memory_pins(world, device, address.0, width);
    }
    let chip = entity.get::<GenericChip>()?;
    let def = world.resource::<ChipLibrary>().get(&chip.name)?;
    def.has_buses().then(|| def.pins(width))
}

/// Whether the width of `device` can be set.
pub fn has_width(world: &World, device: Entity) -> bool {
    pins_for_width(world, device, 1).is_some()
}

/// Sets the width of a device and rebuilds its pins. Pins keep their wires,
/// a net whose pins do not have the same width anymore is an error until it is fixed.
pub fn set_device_width(world: &mut World, device: Entity, width: u8) -> Result<(), String> {
    if !(1..=MAX_WIDTH).contains(&width) {
        return Err(format!("the width has to be between 1 and {MAX_WIDTH}"));
    }
    let pins = pins_for_width(world, device, width).ok_or("this device has no width")?;
    if world.get::<DeviceWidth>(device) == Some(&DeviceWidth(width)) {
        return Ok(());
    }
    world.entity_mut(device).insert(DeviceWidth(width));
    mask_contents(world, device, width);
    set_pins(world, device, pins);
    Ok(())
}
