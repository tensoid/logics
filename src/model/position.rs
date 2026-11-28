use bevy::prelude::*;

/// The position of a model on the board.
#[derive(Component, Clone, Copy, Default, PartialEq, Debug, Reflect)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct Position(pub Vec2);

impl Position {
    pub const ZERO: Self = Position(Vec2::ZERO);

    pub fn to_translation(self, z: f32) -> Vec3 {
        self.0.extend(z)
    }
}
