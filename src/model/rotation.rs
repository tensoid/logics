use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

/// The rotation of a model on the board, in radians, counterclockwise.
/// Devices are only rotated in quarter turns.
#[derive(Component, Clone, Copy, Default, Reflect, Debug, PartialEq)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct Rotation(pub f32);

impl Rotation {
    pub fn quarter_turns(turns: i32) -> Self {
        Self(turns.rem_euclid(4) as f32 * FRAC_PI_2)
    }

    /// The number of counterclockwise quarter turns, from 0 to 3.
    pub fn as_quarter_turns(self) -> i32 {
        ((self.0 / FRAC_PI_2).round() as i32).rem_euclid(4)
    }

    /// Rotates `vector` by whole quarter turns, without any rounding error,
    /// so grid points stay exactly on grid points.
    pub fn rotate(self, vector: Vec2) -> Vec2 {
        match self.as_quarter_turns() {
            0 => vector,
            1 => Vec2::new(-vector.y, vector.x),
            2 => -vector,
            _ => Vec2::new(vector.y, -vector.x),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarter_turns_match_the_angle() {
        let vector = Vec2::new(37.5, -12.5);
        for turns in -4..8 {
            let rotation = Rotation::quarter_turns(turns);
            let expected = Vec2::from_angle(rotation.0).rotate(vector);
            assert!(rotation.rotate(vector).distance(expected) < 1e-4);
        }
        assert_eq!(Rotation(-FRAC_PI_2).as_quarter_turns(), 3);
    }
}
