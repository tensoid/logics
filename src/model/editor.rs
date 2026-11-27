//! Editor state stored on model entities.
//!
//! These components describe what the user is currently doing with a model
//! (selecting, dragging, ...). They are not saved, and they live in the model layer
//! so that both the view and the interaction layer can use them.

use bevy::prelude::*;

use super::position::Position;

#[derive(Component)]
pub struct Selected;

#[derive(Component)]
pub struct Dragged {
    pub cursor_offset: Position,
}

/// The point a wire that is currently being placed is dragged to,
/// usually the cursor position.
#[derive(Component, Clone, Copy)]
pub struct WireDragPoint(pub Vec2);
