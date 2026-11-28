//! Hex input and hex display models: one hexadecimal digit on four pins.
//!
//! The pins are labelled with the weight of their bit (1, 2, 4, 8) and stored in that order.
//! Like the binary switch, the value of a hex input is the signal on its output pins,
//! so it is saved and simulated without extra state.

use bevy::prelude::*;

use crate::model::{
    devices::{
        device::{Device, DeviceCategory, DeviceInfo, DeviceModel, DeviceSymbol},
        layout::{pin_offset, Side, HEX_SIZE},
    },
    pin::{DevicePins, PinModel},
    position::Position,
    signal::Signal,
};

/// Labels of the pins, the weights of their bits, from the lowest bit.
pub const HEX_PIN_LABELS: [&str; 4] = ["1", "2", "4", "8"];

/// A hexadecimal digit as input, set with the buttons on the device.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct HexInput;

/// Shows the hexadecimal digit on its inputs.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct HexDisplay;

fn hex_pins(side: Side, pin: fn(&'static str, Vec2) -> PinModel) -> Vec<PinModel> {
    HEX_PIN_LABELS
        .iter()
        .enumerate()
        .map(|(bit, &label)| pin(label, pin_offset(HEX_SIZE, side, bit, 4)))
        .collect()
}

impl Device for HexInput {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            HexInput,
            position,
            DevicePins::spawn(SpawnIter(
                hex_pins(Side::Right, PinModel::output).into_iter(),
            )),
        )
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "HEX IN",
            category: DeviceCategory::InputOutput,
            inputs: 0,
            outputs: 4,
            symbol: DeviceSymbol::Text("#"),
            size: HEX_SIZE,
        }
    }
}

impl Device for HexDisplay {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            HexDisplay,
            position,
            DevicePins::spawn(SpawnIter(hex_pins(Side::Left, PinModel::input).into_iter())),
        )
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "HEX OUT",
            category: DeviceCategory::InputOutput,
            inputs: 4,
            outputs: 0,
            symbol: DeviceSymbol::Text("F"),
            size: HEX_SIZE,
        }
    }
}

/// The value of four signals from the lowest bit, `None` if one of them is in conflict.
pub fn hex_value(signals: impl IntoIterator<Item = Signal>) -> Option<u8> {
    signals
        .into_iter()
        .take(4)
        .enumerate()
        .try_fold(0, |value, (bit, signal)| match signal {
            Signal::Low => Some(value),
            Signal::High => Some(value | 1 << bit),
            Signal::Conflict => None,
        })
}

/// The signals of the four bits of `value`, from the lowest bit.
pub fn hex_signals(value: u8) -> [Signal; 4] {
    std::array::from_fn(|bit| match value >> bit & 1 {
        1 => Signal::High,
        _ => Signal::Low,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use Signal::*;

    #[test]
    fn values_and_signals() {
        assert_eq!(hex_value([Low, Low, Low, Low]), Some(0));
        assert_eq!(hex_value([High, Low, Low, Low]), Some(1));
        assert_eq!(hex_value([Low, High, Low, High]), Some(10));
        assert_eq!(hex_value([High; 4]), Some(15));
        assert_eq!(hex_value([High, Conflict, Low, Low]), None);
        for value in 0..16 {
            assert_eq!(hex_value(hex_signals(value)), Some(value));
        }
    }
}
