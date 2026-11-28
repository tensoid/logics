//! Editor state stored on model entities.
//!
//! These components describe what the user is currently doing with a model
//! (selecting, dragging, ...). They are not saved, and they live in the model layer
//! so that both the view and the interaction layer can use them.

use bevy::prelude::*;

use super::{grid::snap_to_grid, position::Position};

#[derive(Component)]
pub struct Selected;

#[derive(Component)]
pub struct Dragged {
    pub cursor_offset: Position,
    /// Where the model was when dragging started, `None` for a device that was just spawned.
    pub start: Option<Position>,
    /// The directions the model moves in.
    pub axis: DragAxis,
}

/// The directions a dragged model moves in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DragAxis {
    /// With the cursor.
    #[default]
    Both,
    /// Only left and right, it keeps its height.
    Horizontal,
    /// Only up and down.
    Vertical,
}

impl Dragged {
    /// Dragging a model that is at `position` with the cursor at `cursor`.
    pub fn new(position: Position, cursor: Vec2, axis: DragAxis) -> Self {
        Self {
            cursor_offset: Position(position.0 - cursor),
            start: Some(position),
            axis,
        }
    }

    /// Where the model is dragged to with the cursor at `cursor`, on the grid.
    pub fn position(&self, cursor: Vec2) -> Vec2 {
        let free = snap_to_grid(cursor + self.cursor_offset.0);
        let start = self.start.map_or(free, |start| start.0);
        match self.axis {
            DragAxis::Both => free,
            DragAxis::Horizontal => Vec2::new(free.x, start.y),
            DragAxis::Vertical => Vec2::new(start.x, free.y),
        }
    }
}

/// A push button that is held down with the mouse, see
/// [`DeviceAction::Press`](crate::model::devices::action::DeviceAction::Press).
#[derive(Component)]
pub struct HeldDown;

/// Written when an edit of the circuit is finished (e.g. a wire was placed, devices were moved).
/// Every edit becomes one undo step, see [`crate::history`].
#[derive(Message, Clone, Copy, Default)]
pub struct EditCommitted;

/// The point a wire that is currently being placed is dragged to,
/// usually the cursor position.
#[derive(Component, Clone, Copy)]
pub struct WireDragPoint(pub Vec2);
