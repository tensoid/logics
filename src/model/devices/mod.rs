//! Device models.
//!
//! Logic chips are defined in the chip library (see [`crate::model::chips`]),
//! devices with their own behavior and view implement [`Device`](device::Device).

pub mod action;
pub mod binary_io;
pub mod bus;
pub mod clock;
pub mod custom_chip;
pub mod device;
pub mod generic_chip;
pub mod hex;
pub mod layout;
pub mod memory;
pub mod width;

use bevy::prelude::*;
use moonshine_save::prelude::Loaded;

use action::perform_device_action;
use binary_io::{BinaryDisplay, BinarySwitch, Led, PushButton};
use bus::{BusInput, BusOutput, Splitter};
use clock::Clock;
use device::{DeviceModel, DeviceRegistry, RegisterDevice};
use generic_chip::GenericChip;
use hex::{HexDisplay, HexInput};
use memory::{AddressWidth, Matrix, MemoryContents, Ram, Rom};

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
            .register_type::<device::DeviceWidth>()
            .register_type::<BusInput>()
            .register_type::<BusOutput>()
            .register_type::<Splitter>()
            .register_type::<Ram>()
            .register_type::<Matrix>()
            .register_type::<Rom>()
            .register_type::<MemoryContents>()
            .register_type::<AddressWidth>()
            .register_type::<BinarySwitch>()
            .register_type::<BinaryDisplay>()
            .register_type::<GenericChip>()
            .register_type::<Clock>()
            .register_type::<PushButton>()
            .register_type::<Led>()
            .register_type::<HexInput>()
            .register_type::<HexDisplay>()
            .register_type::<custom_chip::DeviceName>()
            .register_type::<custom_chip::CustomChip>()
            .register_type::<custom_chip::InsideChip>()
            .register_type::<custom_chip::ChipInternals>()
            .register_type::<custom_chip::ChipInterface>()
            .register_type::<custom_chip::EmbeddedChips>()
            .init_resource::<custom_chip::ChipDefinitions>()
            .init_resource::<custom_chip::EmbeddedChips>()
            .add_observer(custom_chip::embed_chip_definition)
            .add_observer(|_: On<Loaded>, mut commands: Commands| {
                commands.queue(custom_chip::register_embedded_chips);
                commands.queue(custom_chip::update_outdated_chips);
            })
            .add_systems(PostUpdate, custom_chip::expand_custom_chips)
            .add_observer(perform_device_action);

        // registration order is the order in the chip selector
        app.register_chip(&AND_2)
            .register_chip(&NAND_2)
            .register_chip(&OR_2)
            .register_chip(&XOR_2)
            .register_chip(&NOT)
            .register_chip(&MUX_2)
            .register_chip(&MUX_4)
            .register_chip(&DEC_2)
            .register_chip(&DEC_3)
            .register_chip(&BUS_MUX)
            .register_device::<Splitter>()
            .register_device::<Clock>()
            .register_chip(&JK_FF)
            .register_chip(&D_FF)
            .register_chip(&T_FF)
            .register_chip(&REG_4)
            .register_chip(&CNT_4)
            .register_chip(&BUS_REG)
            .register_chip(&BUS_REG_EN)
            .register_chip(&BUS_CNT)
            .register_chip(&BUS_CNT_LD)
            .register_device::<Ram>()
            .register_device::<Rom>()
            .register_chip(&ADD)
            .register_chip(&CMP)
            .register_device::<BinaryDisplay>()
            .register_device::<BinarySwitch>()
            .register_device::<PushButton>()
            .register_device::<Led>()
            .register_chip(&HIGH)
            .register_chip(&LOW)
            .register_device::<HexInput>()
            .register_device::<HexDisplay>()
            .register_device::<Matrix>()
            .register_device::<BusInput>()
            .register_device::<BusOutput>();
    }
}
