//! Bus devices: bus input and output, and the splitter between a bus and its bits.

use bevy::prelude::*;

use crate::model::{
    chips::DEFAULT_BUS_WIDTH,
    devices::{
        device::{Device, DeviceCategory, DeviceInfo, DeviceModel, DeviceSymbol, DeviceWidth},
        layout::{middle_pin_offset, pin_offset, Side, PIN_GAP},
    },
    grid::GRID_SIZE,
    pin::{DevicePins, PinModel},
    position::Position,
};

/// Size of a bus input or output, its pin is in the middle of one side.
pub const BUS_IO_SIZE: Vec2 = Vec2::new(6.0 * GRID_SIZE, 3.0 * GRID_SIZE);

/// A bus as input, its value is set with the buttons on the device.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct BusInput;

/// Shows the value of a bus.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct BusOutput;

/// Connects a bus (pin `B`) with its bits (pins `0`, `1`, ...), in both directions.
/// It does not drive anything, bit `k` of the bus and the wire at pin `k` are the same signal.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct Splitter;

pub fn bus_input_pins(width: u8) -> Vec<PinModel> {
    vec![PinModel::output("Q", middle_pin_offset(BUS_IO_SIZE, Side::Right)).with_width(width)]
}

pub fn bus_output_pins(width: u8) -> Vec<PinModel> {
    vec![PinModel::input("Q", middle_pin_offset(BUS_IO_SIZE, Side::Left)).with_width(width)]
}

/// Size of a splitter: one pin gap wide, as high as its bit pins need.
pub fn splitter_size(width: u8) -> Vec2 {
    Vec2::new(PIN_GAP, PIN_GAP * (width as f32 + 0.5))
}

/// The pins of a splitter: the bus on the left, the bits on the right, bit 0 at the bottom.
pub fn splitter_pins(width: u8) -> Vec<PinModel> {
    let size = splitter_size(width);
    std::iter::once(PinModel::input("B", middle_pin_offset(size, Side::Left)).with_width(width))
        .chain((0..width as usize).map(|bit| {
            PinModel::input(
                bit.to_string(),
                pin_offset(size, Side::Right, bit, width as usize),
            )
        }))
        .collect()
}

fn spawn_with_pins(component: impl Bundle, position: Position, pins: Vec<PinModel>) -> impl Bundle {
    (
        component,
        position,
        DeviceWidth(DEFAULT_BUS_WIDTH),
        DevicePins::spawn(SpawnIter(pins.into_iter())),
    )
}

impl Device for BusInput {
    fn create_bundle(position: Position) -> impl Bundle {
        spawn_with_pins(BusInput, position, bus_input_pins(DEFAULT_BUS_WIDTH))
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "BUS IN",
            category: DeviceCategory::InputOutput,
            inputs: 0,
            outputs: 1,
            symbol: DeviceSymbol::Text("##"),
            size: BUS_IO_SIZE,
        }
    }
}

impl Device for BusOutput {
    fn create_bundle(position: Position) -> impl Bundle {
        spawn_with_pins(BusOutput, position, bus_output_pins(DEFAULT_BUS_WIDTH))
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "BUS OUT",
            category: DeviceCategory::InputOutput,
            inputs: 1,
            outputs: 0,
            symbol: DeviceSymbol::Text("FF"),
            size: BUS_IO_SIZE,
        }
    }
}

impl Device for Splitter {
    fn create_bundle(position: Position) -> impl Bundle {
        spawn_with_pins(Splitter, position, splitter_pins(DEFAULT_BUS_WIDTH))
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "SPLIT",
            category: DeviceCategory::Plexers,
            inputs: 1,
            outputs: DEFAULT_BUS_WIDTH as usize,
            symbol: DeviceSymbol::Text("<"),
            size: splitter_size(DEFAULT_BUS_WIDTH),
        }
    }
}
