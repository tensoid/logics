//! Sizes of devices and where their pins are.
//!
//! Pin offsets are relative to the device center before rotation. Device centers are on
//! grid points and every pin offset is a whole number of grid steps, also after a quarter turn,
//! so pins are always on grid points (see [`crate::model::grid`]).

use bevy::prelude::*;

use crate::model::grid::GRID_SIZE;

/// The distance between two pins on the same side of a chip.
pub const PIN_GAP: f32 = 2.0 * GRID_SIZE;

/// Size of a binary switch, its output is in the middle of the right side.
pub const SWITCH_SIZE: Vec2 = Vec2::new(6.0 * GRID_SIZE, 2.0 * GRID_SIZE);
/// Size of a binary display, its input is in the middle of the left side.
pub const DISPLAY_SIZE: Vec2 = Vec2::new(4.0 * GRID_SIZE, 2.0 * GRID_SIZE);
/// Size of a clock, its output is in the middle of the right side.
pub const CLOCK_SIZE: Vec2 = Vec2::new(4.0 * GRID_SIZE, 2.0 * GRID_SIZE);
/// Size of a push button, its output is in the middle of the right side.
pub const BUTTON_SIZE: Vec2 = Vec2::new(4.0 * GRID_SIZE, 2.0 * GRID_SIZE);
/// Size of a light, its input is in the middle of the left side.
pub const LED_SIZE: Vec2 = Vec2::new(2.0 * GRID_SIZE, 2.0 * GRID_SIZE);
/// Size of a hex input or display, with four pins on one side.
pub const HEX_SIZE: Vec2 = Vec2::new(6.0 * GRID_SIZE, 9.0 * GRID_SIZE);

/// The side of a device that pins are on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// Size of a chip with the given number of pins on the left and right side.
/// The width is a whole number of pin gaps, so the pins on the sides are a whole number
/// of grid steps from the center. It grows with the pins up to four pin gaps.
pub fn chip_size(inputs: usize, outputs: usize) -> Vec2 {
    let pins = inputs.max(outputs);
    Vec2::new(
        PIN_GAP * (pins.min(3) + 1) as f32,
        PIN_GAP * (pins as f32 + 0.5),
    )
}

/// The offset of pin `index` of `count` pins on one side of a body of `size`:
/// centered around the middle of the side, one pin gap apart, from bottom to top.
pub fn pin_offset(size: Vec2, side: Side, index: usize, count: usize) -> Vec2 {
    let x = match side {
        Side::Left => -size.x / 2.0,
        Side::Right => size.x / 2.0,
    };
    let first_y = -(count as f32 - 1.0) / 2.0 * PIN_GAP;
    Vec2::new(x, first_y + index as f32 * PIN_GAP)
}

/// The offset of the single pin in the middle of one side.
pub fn middle_pin_offset(size: Vec2, side: Side) -> Vec2 {
    pin_offset(size, side, 0, 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{grid::snap_to_grid, rotation::Rotation};

    fn assert_on_grid_in_every_rotation(offset: Vec2) {
        for quarter_turns in 0..4 {
            let rotated = Rotation::quarter_turns(quarter_turns).rotate(offset);
            assert_eq!(
                rotated,
                snap_to_grid(rotated),
                "pin offset {offset} is not on the grid after {quarter_turns} quarter turns",
            );
        }
    }

    #[test]
    fn chip_pins_are_on_the_grid() {
        for inputs in 1..=8 {
            for outputs in 1..=3 {
                let size = chip_size(inputs, outputs);
                for index in 0..inputs {
                    assert_on_grid_in_every_rotation(pin_offset(size, Side::Left, index, inputs));
                }
                for index in 0..outputs {
                    assert_on_grid_in_every_rotation(pin_offset(size, Side::Right, index, outputs));
                }
            }
        }
    }

    #[test]
    fn pins_are_one_pin_gap_apart_around_the_middle() {
        let size = chip_size(3, 1);
        let offsets: Vec<_> = (0..3).map(|i| pin_offset(size, Side::Left, i, 3)).collect();
        assert_eq!(offsets[1].y, 0.0);
        assert_eq!(offsets[1].y - offsets[0].y, PIN_GAP);
        assert_eq!(offsets[2].y - offsets[1].y, PIN_GAP);
        assert_eq!(pin_offset(size, Side::Right, 0, 1).y, 0.0);
    }

    #[test]
    fn io_device_pins_are_on_the_grid() {
        for size in [SWITCH_SIZE, DISPLAY_SIZE, CLOCK_SIZE, BUTTON_SIZE, LED_SIZE] {
            assert_on_grid_in_every_rotation(middle_pin_offset(size, Side::Left));
            assert_on_grid_in_every_rotation(middle_pin_offset(size, Side::Right));
        }
        for index in 0..4 {
            assert_on_grid_in_every_rotation(pin_offset(HEX_SIZE, Side::Left, index, 4));
            assert_on_grid_in_every_rotation(pin_offset(HEX_SIZE, Side::Right, index, 4));
        }
    }
}
