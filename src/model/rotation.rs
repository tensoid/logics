use bevy::prelude::*;

/// The rotation of a model on the board, in radians.
#[derive(Component, Clone, Copy, Default, Reflect)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct Rotation(pub f32);
