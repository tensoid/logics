//! Memory: RAM, ROM and the matrix display.
//!
//! A memory has `2^address width` words of the data width ([`DeviceWidth`]), stored in
//! [`MemoryContents`] and saved with the device. The output `Q` always shows the word at the
//! address `A`. A RAM stores the data `D` at `A` on the rising edge of the clock `C` while the
//! write enable `WE` is high.
//!
//! A [`Matrix`] is a RAM that shows its words as pixels instead of putting them out.

use bevy::prelude::*;

use crate::model::{
    chips::DEFAULT_BUS_WIDTH,
    devices::{
        device::{Device, DeviceCategory, DeviceInfo, DeviceModel, DeviceSymbol, DeviceWidth},
        layout::{chip_size, pin_offset, Side},
    },
    pin::{set_pins, DevicePins, PinModel},
    position::Position,
};

/// The address width of a memory when it is placed: 16 words.
pub const DEFAULT_ADDRESS_WIDTH: u8 = 4;
/// The largest address width: 4096 words.
pub const MAX_ADDRESS_WIDTH: u8 = 12;

/// Random access memory, see the [module documentation](self).
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct Ram;

/// Read only memory, its contents are only set in its properties.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct Rom;

/// A square display of `2^(address width / 2)` pixels per side, the words of its memory are
/// the pixels: address `y * side + x`, from the top left. It stores the data `D` at `A` like a
/// RAM, `CLR` clears it while high. A pixel is off at 0 and brightest at the largest value
/// of the data width.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(DeviceModel)]
pub struct Matrix;

/// The address width of a matrix when it is placed: 16x16 pixels.
pub const DEFAULT_MATRIX_ADDRESS_WIDTH: u8 = 8;
/// The largest matrix: 32x32 pixels.
pub const MAX_MATRIX_ADDRESS_WIDTH: u8 = 10;

/// The words of a memory, one per address.
#[derive(Component, Reflect, Clone, Default, Debug, PartialEq)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct MemoryContents(pub Vec<u64>);

/// The width of the address of a memory.
#[derive(Component, Reflect, Clone, Copy, Debug, PartialEq, Eq)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct AddressWidth(pub u8);

/// Size of a RAM, with four inputs on the left.
pub fn ram_size() -> Vec2 {
    chip_size(4, 1)
}

/// Size of a ROM, a bit bigger than its two pins need, for its name.
pub fn rom_size() -> Vec2 {
    chip_size(2, 1)
}

/// Size of a matrix, the same for every resolution: the pixels get smaller.
pub fn matrix_size() -> Vec2 {
    Vec2::new(250.0, 225.0)
}

/// The pixels per side of a matrix with `address` bits.
pub fn matrix_side(address: u8) -> usize {
    1 << (address / 2)
}

/// The pins of a matrix: from the top `A`, `D`, `WE`, `C` and `CLR` on the left.
pub fn matrix_pins(address: u8, data: u8) -> Vec<PinModel> {
    let size = matrix_size();
    let inputs = [("CLR", 1), ("C", 1), ("WE", 1), ("D", data), ("A", address)];
    inputs
        .iter()
        .enumerate()
        .map(|(i, &(label, width))| {
            PinModel::input(label, pin_offset(size, Side::Left, i, inputs.len())).with_width(width)
        })
        .collect()
}

/// The pins of a RAM: from the top `A`, `D`, `WE` and `C` on the left, `Q` on the right.
pub fn ram_pins(address: u8, data: u8) -> Vec<PinModel> {
    let size = ram_size();
    let inputs = [("C", 1), ("WE", 1), ("D", data), ("A", address)];
    inputs
        .iter()
        .enumerate()
        .map(|(i, &(label, width))| {
            PinModel::input(label, pin_offset(size, Side::Left, i, inputs.len())).with_width(width)
        })
        .chain(std::iter::once(
            PinModel::output("Q", pin_offset(size, Side::Right, 0, 1)).with_width(data),
        ))
        .collect()
}

/// The pins of a ROM: `A` on the left, `Q` on the right.
pub fn rom_pins(address: u8, data: u8) -> Vec<PinModel> {
    let size = rom_size();
    vec![
        PinModel::input("A", pin_offset(size, Side::Left, 0, 1)).with_width(address),
        PinModel::output("Q", pin_offset(size, Side::Right, 0, 1)).with_width(data),
    ]
}

fn memory_bundle(component: impl Bundle, position: Position, pins: Vec<PinModel>) -> impl Bundle {
    (
        component,
        position,
        DeviceWidth(DEFAULT_BUS_WIDTH),
        AddressWidth(DEFAULT_ADDRESS_WIDTH),
        MemoryContents(vec![0; 1 << DEFAULT_ADDRESS_WIDTH]),
        DevicePins::spawn(SpawnIter(pins.into_iter())),
    )
}

impl Device for Ram {
    fn create_bundle(position: Position) -> impl Bundle {
        memory_bundle(
            Ram,
            position,
            ram_pins(DEFAULT_ADDRESS_WIDTH, DEFAULT_BUS_WIDTH),
        )
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "RAM",
            category: DeviceCategory::FlipFlops,
            inputs: 4,
            outputs: 1,
            symbol: DeviceSymbol::Text("RAM"),
            size: ram_size(),
        }
    }
}

impl Device for Matrix {
    fn create_bundle(position: Position) -> impl Bundle {
        let address = DEFAULT_MATRIX_ADDRESS_WIDTH;
        (
            Matrix,
            position,
            DeviceWidth(1),
            AddressWidth(address),
            MemoryContents(vec![0; 1 << address]),
            DevicePins::spawn(SpawnIter(matrix_pins(address, 1).into_iter())),
        )
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "MATRIX",
            category: DeviceCategory::InputOutput,
            inputs: 5,
            outputs: 0,
            symbol: DeviceSymbol::Text("MTX"),
            size: matrix_size(),
        }
    }
}

impl Device for Rom {
    fn create_bundle(position: Position) -> impl Bundle {
        memory_bundle(
            Rom,
            position,
            rom_pins(DEFAULT_ADDRESS_WIDTH, DEFAULT_BUS_WIDTH),
        )
    }

    fn info() -> DeviceInfo {
        DeviceInfo {
            id: "ROM",
            category: DeviceCategory::FlipFlops,
            inputs: 1,
            outputs: 1,
            symbol: DeviceSymbol::Text("ROM"),
            size: rom_size(),
        }
    }
}

/// The pins of a memory with the given widths, `None` if `device` is no memory.
pub fn memory_pins(world: &World, device: Entity, address: u8, data: u8) -> Option<Vec<PinModel>> {
    let entity = world.get_entity(device).ok()?;
    if entity.contains::<Ram>() {
        Some(ram_pins(address, data))
    } else if entity.contains::<Rom>() {
        Some(rom_pins(address, data))
    } else if entity.contains::<Matrix>() {
        Some(matrix_pins(address, data))
    } else {
        None
    }
}

pub fn is_memory(world: &World, device: Entity) -> bool {
    memory_pins(world, device, 1, 1).is_some()
}

fn mask(width: u8) -> u64 {
    match width {
        64.. => u64::MAX,
        width => (1 << width) - 1,
    }
}

/// Sets the address width of a memory: the contents grow (with zeros) or shrink.
pub fn set_address_width(world: &mut World, device: Entity, address: u8) -> Result<(), String> {
    if !(1..=MAX_ADDRESS_WIDTH).contains(&address) {
        return Err(format!(
            "the address width has to be between 1 and {MAX_ADDRESS_WIDTH}"
        ));
    }
    if world.get::<Matrix>(device).is_some()
        && (!address.is_multiple_of(2) || address > MAX_MATRIX_ADDRESS_WIDTH)
    {
        return Err(format!(
            "the address width of a matrix has to be even and at most {MAX_MATRIX_ADDRESS_WIDTH}"
        ));
    }
    let data = world.get::<DeviceWidth>(device).map_or(1, |width| width.0);
    let pins = memory_pins(world, device, address, data).ok_or("this device is no memory")?;
    if world.get::<AddressWidth>(device) == Some(&AddressWidth(address)) {
        return Ok(());
    }
    let mut contents = world
        .get::<MemoryContents>(device)
        .cloned()
        .unwrap_or_default();
    contents.0.resize(1 << address, 0);
    world
        .entity_mut(device)
        .insert((AddressWidth(address), contents));
    set_pins(world, device, pins);
    Ok(())
}

/// The contents as hexadecimal words separated by spaces, without the zeros at the end.
pub fn format_contents(contents: &[u64], data: u8) -> String {
    let digits = (data as usize).div_ceil(4).max(1);
    let used = contents
        .iter()
        .rposition(|&word| word != 0)
        .map_or(0, |last| last + 1);
    contents[..used]
        .iter()
        .map(|word| format!("{word:0digits$X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Reads hexadecimal words separated by spaces or commas, the words that are not given are 0.
pub fn parse_contents(text: &str, words: usize, data: u8) -> Result<Vec<u64>, String> {
    let mut contents = Vec::with_capacity(words);
    for word in text
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|word| !word.is_empty())
    {
        let digits = word.trim_start_matches("0x").trim_start_matches("0X");
        let value =
            u64::from_str_radix(digits, 16).map_err(|_| format!("{word} is no hex number"))?;
        if value & !mask(data) != 0 {
            return Err(format!("{word} does not fit into {data} bits"));
        }
        contents.push(value);
    }
    if contents.len() > words {
        return Err(format!(
            "{} words do not fit into {words} addresses",
            contents.len()
        ));
    }
    contents.resize(words, 0);
    Ok(contents)
}

/// Sets the contents of a memory from text, see [`parse_contents`].
pub fn set_contents(world: &mut World, device: Entity, text: &str) -> Result<(), String> {
    let words = world
        .get::<MemoryContents>(device)
        .ok_or("this device is no memory")?
        .0
        .len();
    let data = world.get::<DeviceWidth>(device).map_or(1, |width| width.0);
    let contents = parse_contents(text, words, data)?;
    if world.get::<MemoryContents>(device) != Some(&MemoryContents(contents.clone())) {
        world.entity_mut(device).insert(MemoryContents(contents));
    }
    Ok(())
}

/// Cuts the words of a memory to a new data width.
pub fn mask_contents(world: &mut World, device: Entity, data: u8) {
    if let Some(mut contents) = world.get_mut::<MemoryContents>(device) {
        for word in contents.0.iter_mut() {
            *word &= mask(data);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contents_as_text() {
        let contents = parse_contents("01 a, FF 0x10", 8, 8).unwrap();
        assert_eq!(contents, [1, 10, 255, 16, 0, 0, 0, 0]);
        assert_eq!(format_contents(&contents, 8), "01 0A FF 10");
        assert_eq!(format_contents(&[0; 4], 8), "");
        assert!(parse_contents("100", 4, 8).is_err(), "too wide");
        assert!(parse_contents("1 2 3", 2, 8).is_err(), "too many");
        assert!(parse_contents("xyz", 4, 8).is_err());
    }
}
