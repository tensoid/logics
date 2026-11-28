//! The grid that devices, wire joints and pins are aligned to.
//!
//! Device positions are snapped to grid points and every pin offset is a whole number of
//! grid steps (also after rotating by 90°), so pins and wire joints always line up.

use bevy::prelude::*;

/// The distance between two grid points, half the distance between two chip pins.
/// (12.5 is exact in binary, so multiples of it have no rounding error.)
pub const GRID_SIZE: f32 = 12.5;

/// The grid point closest to `point`.
pub fn snap_to_grid(point: Vec2) -> Vec2 {
    (point / GRID_SIZE).round() * GRID_SIZE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_to_the_closest_grid_point() {
        assert_eq!(snap_to_grid(Vec2::new(6.0, -6.0)), Vec2::new(0.0, 0.0));
        assert_eq!(snap_to_grid(Vec2::new(6.5, -6.5)), Vec2::new(12.5, -12.5));
        assert_eq!(snap_to_grid(Vec2::new(30.0, 40.0)), Vec2::new(25.0, 37.5));
        assert_eq!(
            snap_to_grid(Vec2::new(-1000.1, 1000.1)),
            Vec2::new(-1000.0, 1000.0)
        );
    }
}
