//! Wire placement tool, active in [`ToolState::PlacingWire`].
//!
//! A wire is placed point by point. It starts at a pin, a wire node or a point on a segment.
//! Every click on the board adds a bend; clicking a pin, node or segment, or the last point
//! again (a double click), finishes the wire. A right click finishes it where the preview ends,
//! Backspace takes back the last bend and Escape cancels the wire.
//!
//! Until it is finished, the wire is only a preview ([`WirePlacement`]), not a model.
//! A finished wire is spawned with [`spawn_wire`], and the wire cleanup after the edit
//! connects it to what its ends touch (see [`crate::model::wire::cleanup`]).

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;

use crate::{
    interaction::{
        pointer::{CursorWorldPosition, PointerHits, PointerTarget},
        tool::ToolState,
    },
    model::{
        editor::EditCommitted,
        grid::snap_to_grid,
        wire::{spawn_wire, WireGraph},
    },
    view::{render_settings::CircuitBoardRenderingSettings, shape_path::build_path},
};

/// The wire that is being placed, drawn as a preview line.
#[derive(Component)]
pub struct WirePlacement {
    /// The start and all bends placed so far.
    points: Vec<Vec2>,
    /// Where the wire would continue to, the grid point (or pin or node) at the cursor.
    next: Vec2,
}

impl WirePlacement {
    fn preview_points(&self) -> Vec<Vec2> {
        self.points.iter().copied().chain([self.next]).collect()
    }
}

/// Starts placing a wire at `start`.
pub fn start_wire(
    commands: &mut Commands,
    render_settings: &CircuitBoardRenderingSettings,
    start: Vec2,
) {
    commands.spawn((
        Name::new("Wire Placement"),
        WirePlacement {
            points: vec![start],
            next: start,
        },
        ShapeBuilder::with(&shapes::Line(start, start))
            .stroke((
                render_settings.wire_preview_color,
                render_settings.wire_line_width,
            ))
            .build(),
        // above devices, so the preview is visible while crossing them
        Transform::from_xyz(0.0, 0.0, 0.5),
        Pickable::IGNORE,
    ));
}

/// Moves the end of the preview to what the pointer points at: the position of a hovered
/// pin or node, otherwise the closest grid point.
/// While holding shift the last segment is kept horizontal or vertical.
pub fn update_wire_placement(
    pointer: PointerHits,
    cursor: Res<CursorWorldPosition>,
    keys: Res<ButtonInput<KeyCode>>,
    wire_graph: WireGraph,
    mut q_placement: Query<(&mut WirePlacement, &mut Shape)>,
) {
    let Ok((mut placement, mut shape)) = q_placement.single_mut() else {
        return;
    };

    let mut next = match pointer.target() {
        PointerTarget::Pin(endpoint) | PointerTarget::Node(endpoint) => wire_graph
            .position(endpoint)
            .unwrap_or_else(|| snap_to_grid(cursor.0)),
        _ => snap_to_grid(cursor.0),
    };

    if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        let last = *placement.points.last().unwrap();
        let delta = (next - last).abs();
        match delta.x > delta.y {
            true => next.y = last.y,
            false => next.x = last.x,
        }
    }

    if placement.next != next {
        placement.next = next;
        shape.path = build_path(&shapes::Polygon {
            points: placement.preview_points(),
            closed: false,
        });
    }
}

/// Clicking a pin, node or segment (or the last point again) finishes the wire,
/// clicking anywhere else on the board adds a bend.
pub fn handle_placing_wire_press(
    pointer: PointerHits,
    mut q_placement: Query<&mut WirePlacement>,
    mut next_tool: ResMut<NextState<ToolState>>,
    mut edits: MessageWriter<EditCommitted>,
    mut commands: Commands,
) {
    let Ok(mut placement) = q_placement.single_mut() else {
        next_tool.set(ToolState::Idle);
        return;
    };

    let next = placement.next;
    let is_new_point = placement.points.last() != Some(&next);
    let finishes = match pointer.target() {
        PointerTarget::Ui | PointerTarget::DeleteZone => return,
        PointerTarget::Pin(_) | PointerTarget::Node(_) | PointerTarget::Segment(_) => true,
        PointerTarget::Device(_) | PointerTarget::DeviceButton(..) | PointerTarget::Nothing => {
            !is_new_point
        }
    };

    if is_new_point {
        placement.points.push(next);
    }

    // a wire needs at least one segment, e.g. clicking the start pin again does nothing
    if finishes && placement.points.len() >= 2 {
        spawn_wire(&mut commands, &placement.points);
        edits.write(EditCommitted);
        next_tool.set(ToolState::Idle);
    }
}

/// A right click finishes the wire where the preview ends, with a loose end if nothing is there.
pub fn finish_wire_here(
    mut q_placement: Query<&mut WirePlacement>,
    mut next_tool: ResMut<NextState<ToolState>>,
    mut edits: MessageWriter<EditCommitted>,
    mut commands: Commands,
) {
    let Ok(mut placement) = q_placement.single_mut() else {
        return;
    };
    let next = placement.next;
    if placement.points.last() != Some(&next) {
        placement.points.push(next);
    }
    // only the start: there is no wire to finish
    if placement.points.len() >= 2 {
        spawn_wire(&mut commands, &placement.points);
        edits.write(EditCommitted);
    }
    next_tool.set(ToolState::Idle);
}

/// Backspace takes back the last bend, or cancels the wire if there is none.
pub fn remove_last_bend(
    mut q_placement: Query<(&mut WirePlacement, &mut Shape)>,
    mut next_tool: ResMut<NextState<ToolState>>,
) {
    let Ok((mut placement, mut shape)) = q_placement.single_mut() else {
        return;
    };
    if placement.points.len() <= 1 {
        next_tool.set(ToolState::Idle);
        return;
    }
    placement.points.pop();
    shape.path = build_path(&shapes::Polygon {
        points: placement.preview_points(),
        closed: false,
    });
}

pub fn cancel_wire_placement(mut next_tool: ResMut<NextState<ToolState>>) {
    next_tool.set(ToolState::Idle);
}

/// Removes the preview when placing ends, finished or not.
pub fn end_wire_placement(q_placement: Query<Entity, With<WirePlacement>>, mut commands: Commands) {
    for entity in q_placement.iter() {
        commands.entity(entity).despawn();
    }
}
