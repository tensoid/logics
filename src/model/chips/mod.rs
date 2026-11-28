//! The chip library: definitions of all chips that can be placed as a [`GenericChip`].
//!
//! A chip is fully described by its [`ChipDef`]: its id, the labels of its input and output pins
//! and a pure logic function. Adding a chip only means adding a definition,
//! see [`builtin`] for the builtin chips.

pub mod builtin;

use bevy::{platform::collections::HashMap, prelude::*};

use crate::model::{
    devices::{
        device::{DeviceCategory, DeviceInfo, DeviceRegistry, DeviceSymbol, DeviceWidth},
        generic_chip::GenericChip,
        layout::{chip_size, pin_offset, Side},
    },
    pin::{DevicePins, PinModel},
    position::Position,
    signal::{PinSignal, Signal},
};

/// Computes the outputs of a chip from its inputs.
///
/// `inputs` are in the order of [`ChipDef::inputs`], `outputs` in the order of [`ChipDef::outputs`].
/// A bus pin (see [`ChipDef::bus_pins`]) has one entry per bit, from bit 0, so the width of a
/// chip follows from the number of inputs and outputs.
/// `outputs` contains the current output signals, outputs that are not written keep their signal
/// (e.g. a flip-flop without a clock edge).
pub type ChipLogic = fn(inputs: &[PinSignal], outputs: &mut [Signal]);

/// The definition of a chip.
#[derive(Debug)]
pub struct ChipDef {
    /// Unique id, also shown as label on the chip and stored in [`GenericChip::name`].
    pub id: &'static str,
    /// Labels of the input pins, in the order they are passed to [`ChipDef::logic`].
    pub inputs: &'static [&'static str],
    /// Labels of the output pins, in the order they are passed to [`ChipDef::logic`].
    pub outputs: &'static [&'static str],
    pub logic: ChipLogic,
    pub category: DeviceCategory,
    /// Short symbol shown on the preview in the chip selector.
    pub symbol: &'static str,
    /// Whether the labels of the pins are shown on the chip. Not needed for gates,
    /// whose inputs are interchangeable.
    pub show_pin_labels: bool,
    /// Labels of the pins that are buses, they have the width of the chip ([`DeviceWidth`]).
    /// All other pins are single bits.
    pub bus_pins: &'static [&'static str],
    /// The width of the bus pins when the chip is placed. Gates have a width of 1,
    /// they work on every bit when they are made wider.
    pub default_width: u8,
}

/// The width of bus parts when they are placed.
pub const DEFAULT_BUS_WIDTH: u8 = 8;

impl ChipDef {
    pub fn info(&self) -> DeviceInfo {
        DeviceInfo {
            id: self.id,
            category: self.category,
            inputs: self.inputs.len(),
            outputs: self.outputs.len(),
            symbol: DeviceSymbol::Text(self.symbol),
            size: chip_size(self.inputs.len(), self.outputs.len()),
        }
    }

    /// Whether the chip has bus pins, so its width can be set.
    pub fn has_buses(&self) -> bool {
        !self.bus_pins.is_empty()
    }

    /// The pins of this chip, bus pins with `width` bits.
    pub fn pins(&self, width: u8) -> Vec<PinModel> {
        let (inputs, outputs) = (self.inputs.len(), self.outputs.len());
        let size = chip_size(inputs, outputs);
        let width_of = |label: &str| match self.bus_pins.contains(&label) {
            true => width,
            false => 1,
        };
        self.inputs
            .iter()
            .enumerate()
            .map(|(i, &label)| {
                PinModel::input(label, pin_offset(size, Side::Left, i, inputs))
                    .with_width(width_of(label))
            })
            .chain(self.outputs.iter().enumerate().map(|(i, &label)| {
                PinModel::output(label, pin_offset(size, Side::Right, i, outputs))
                    .with_width(width_of(label))
            }))
            .collect()
    }

    /// Spawns the model of this chip with all of its pins.
    pub fn spawn(&'static self, commands: &mut Commands, position: Position) -> Entity {
        let mut chip = commands.spawn((
            GenericChip::new(self.id),
            position,
            DevicePins::spawn(SpawnIter(self.pins(self.default_width).into_iter())),
        ));
        if self.has_buses() {
            chip.insert(DeviceWidth(self.default_width));
        }
        chip.id()
    }
}

/// All registered chips by id.
#[derive(Resource, Default)]
pub struct ChipLibrary {
    chips: HashMap<&'static str, &'static ChipDef>,
}

impl ChipLibrary {
    pub fn get(&self, id: &str) -> Option<&'static ChipDef> {
        self.chips.get(id).copied()
    }
}

pub trait RegisterChip {
    /// Adds a chip to the [`ChipLibrary`] and makes it spawnable as a device.
    fn register_chip(&mut self, chip: &'static ChipDef) -> &mut Self;
}

impl RegisterChip for App {
    fn register_chip(&mut self, chip: &'static ChipDef) -> &mut Self {
        let previous = self
            .world_mut()
            .get_resource_or_init::<ChipLibrary>()
            .chips
            .insert(chip.id, chip);
        assert!(previous.is_none(), "chip {} is registered twice", chip.id);

        self.world_mut()
            .get_resource_or_init::<DeviceRegistry>()
            .register(chip.info(), move |commands, position| {
                chip.spawn(commands, position)
            });

        self
    }
}
