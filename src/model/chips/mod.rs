//! The chip library: definitions of all chips that can be placed as a [`GenericChip`].
//!
//! A chip is fully described by its [`ChipDef`]: its id, the labels of its input and output pins
//! and a pure logic function. Adding a chip only means adding a definition,
//! see [`builtin`] for the builtin chips.

pub mod builtin;

use bevy::{platform::collections::HashMap, prelude::*};

use crate::model::{
    devices::{
        device::{DeviceCategory, DeviceInfo, DeviceRegistry, DeviceSymbol},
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
}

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

    /// Spawns the model of this chip with all of its pins.
    pub fn spawn(&'static self, commands: &mut Commands, position: Position) -> Entity {
        let (inputs, outputs) = (self.inputs.len(), self.outputs.len());
        let size = chip_size(inputs, outputs);
        let pins: Vec<PinModel> = self
            .inputs
            .iter()
            .enumerate()
            .map(|(i, &label)| PinModel::input(label, pin_offset(size, Side::Left, i, inputs)))
            .chain(self.outputs.iter().enumerate().map(|(i, &label)| {
                PinModel::output(label, pin_offset(size, Side::Right, i, outputs))
            }))
            .collect();

        commands
            .spawn((
                GenericChip::new(self.id),
                position,
                DevicePins::spawn(SpawnIter(pins.into_iter())),
            ))
            .id()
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
