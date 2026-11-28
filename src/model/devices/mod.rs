//! Device models.
//!
//! Logic chips are defined in the chip library (see [`crate::model::chips`]),
//! devices with their own behavior and view implement [`Device`](device::Device).

pub mod action;
pub mod binary_io;
pub mod clock;
pub mod device;
pub mod generic_chip;
pub mod hex;
pub mod layout;

use bevy::prelude::*;

use action::perform_device_action;
use binary_io::{BinaryDisplay, BinarySwitch};
use clock::Clock;
use device::{DeviceModel, DeviceRegistry, RegisterDevice};
use generic_chip::GenericChip;
use hex::{HexDisplay, HexInput};

use super::{
    chips::{builtin::*, ChipLibrary, RegisterChip},
    position::Position,
    rotation::Rotation,
};

pub struct DeviceModelPlugin;

impl Plugin for DeviceModelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DeviceRegistry>()
            .init_resource::<ChipLibrary>()
            .register_type::<DeviceModel>()
            .register_type::<Position>()
            .register_type::<Rotation>()
            .register_type::<BinarySwitch>()
            .register_type::<BinaryDisplay>()
            .register_type::<GenericChip>()
            .register_type::<Clock>()
            .register_type::<HexInput>()
            .register_type::<HexDisplay>()
            .add_observer(perform_device_action);

        // registration order is the order in the chip selector
        app.register_chip(&AND_2)
            .register_chip(&NAND_2)
            .register_chip(&OR_2)
            .register_chip(&XOR_2)
            .register_chip(&NOT)
            .register_device::<Clock>()
            .register_chip(&JK_FF)
            .register_chip(&D_FF)
            .register_chip(&T_FF)
            .register_device::<BinaryDisplay>()
            .register_device::<BinarySwitch>()
            .register_device::<HexInput>()
            .register_device::<HexDisplay>();
    }
}
