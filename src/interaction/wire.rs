//! Wire placement tool, active in [`ToolState::PlacingWire`].
//!
//! The wire that is being placed is the one with a [`WireDragPoint`].

use bevy::prelude::*;

use crate::{
    interaction::{
        pointer::{CursorWorldPosition, PointerHits, PointerTarget},
        tool::ToolState,
    },
    model::{
        editor::{EditCommitted, Selected, WireDragPoint},
        grid::snap_to_grid,
        position::Position,
        wire::{JointOf, WireEnd, WireJointModel, WireJoints, WireModel, WireStart},
    },
    view::wire::WireGeometry,
};

/// Creates observers when a wire is spawned
pub fn on_create_wire(event: On<Add<WireModel>>, mut commands: Commands) {
    commands.entity(event.entity).observe(on_select_wire);
    commands.entity(event.entity).observe(on_deselect_wire);
}

/// Selects the wire joints when a wire is selected
fn on_select_wire(event: On<Add<Selected>>, q_wires: Query<&WireJoints>, mut commands: Commands) {
    let Ok(joints) = q_wires.get(event.entity) else {
        return;
    };

    for joint in joints.iter() {
        commands.entity(joint).insert(Selected);
    }
}

/// Deselects the wire joints when a wire is deselected
fn on_deselect_wire(
    event: On<Remove<Selected>>,
    q_wires: Query<&WireJoints>,
    mut commands: Commands,
) {
    let Ok(joints) = q_wires.get(event.entity) else {
        return;
    };

    for joint in joints.iter() {
        // the joint may be despawned together with the wire
        commands.entity(joint).try_remove::<Selected>();
    }
}

/// Spawns a new wire starting at `pin`, that is placed by [`ToolState::PlacingWire`].
pub fn start_wire(commands: &mut Commands, pin: Entity, cursor: Vec2) {
    commands.spawn((
        WireModel,
        WireStart(pin),
        WireDragPoint(snap_to_grid(cursor)),
    ));
}

/// Clicking a pin finishes the wire, clicking anywhere else on the board adds a joint.
pub fn handle_placing_wire_press(
    pointer: PointerHits,
    q_placed_wire: Query<(Entity, &WireStart, &WireDragPoint)>,
    mut next_tool: ResMut<NextState<ToolState>>,
    mut edits: MessageWriter<EditCommitted>,
    mut commands: Commands,
) {
    let Ok((wire, start, drag_point)) = q_placed_wire.single() else {
        next_tool.set(ToolState::Idle);
        return;
    };

    match pointer.target() {
        PointerTarget::Ui | PointerTarget::DeleteZone => {}
        PointerTarget::Pin(pin) if pin == start.0 => {}
        PointerTarget::Pin(pin) => {
            commands
                .entity(wire)
                .insert(WireEnd(pin))
                .remove::<WireDragPoint>();
            edits.write(EditCommitted);
            next_tool.set(ToolState::Idle);
        }
        _ => {
            commands.spawn((WireJointModel, Position(drag_point.0), JointOf(wire)));
        }
    }
}

/// Moves the end of the placed wire to the grid point at the cursor.
/// While holding shift the last segment is kept horizontal or vertical.
pub fn update_wire_drag_point(
    cursor: Res<CursorWorldPosition>,
    mut q_placed_wire: Query<(Entity, &mut WireDragPoint)>,
    input: Res<ButtonInput<KeyCode>>,
    wire_geometry: WireGeometry,
) {
    let Ok((wire, mut drag_point)) = q_placed_wire.single_mut() else {
        return;
    };

    let cursor = snap_to_grid(cursor.0);
    if !input.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        drag_point.0 = cursor;
        return;
    }

    let Some(&last_point) = wire_geometry
        .points(wire)
        .as_deref()
        .and_then(<[Vec2]>::last)
    else {
        return;
    };

    let delta = (last_point - cursor).abs();

    let mut new_point = cursor;
    if delta.x > delta.y {
        new_point.y = last_point.y;
    } else {
        new_point.x = last_point.x;
    }

    drag_point.0 = new_point;
}

pub fn cancel_wire_placement(mut next_tool: ResMut<NextState<ToolState>>) {
    next_tool.set(ToolState::Idle);
}

/// Despawns the placed wire if placing it was not finished.
pub fn end_wire_placement(
    q_placed_wire: Query<Entity, (With<WireModel>, With<WireDragPoint>)>,
    mut commands: Commands,
) {
    for wire in q_placed_wire.iter() {
        commands.entity(wire).try_despawn();
    }
}
