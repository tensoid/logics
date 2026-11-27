//! Wire placement tool.

use bevy::prelude::*;

use crate::{
    get_cursor, get_cursor_mut,
    interaction::cursor::{Cursor, CursorState},
    model::{
        base::{ModelId, ModelRegistry},
        editor::{Selected, WireDragPoint},
        position::Position,
        wire::{
            WireJointModel, WireJointModelBundle, WireModel, WireModelBundle, WireNode, WireNodes,
        },
    },
    view::{bounding_box::BoundingBox, pin::PinView, wire::wire_points},
};

/// Creates observers when a wire is spawned
pub fn on_create_wire(event: On<Add<WireModel>>, mut commands: Commands) {
    commands.entity(event.entity).observe(on_select_wire);
    commands.entity(event.entity).observe(on_deselect_wire);
}

/// Selects the wire joints when a wire is selected
fn on_select_wire(
    event: On<Add<Selected>>,
    q_wires: Query<&WireNodes>,
    model_registry: Res<ModelRegistry>,
    mut commands: Commands,
) {
    let wire_nodes = q_wires.get(event.entity).unwrap();

    for wire_node in wire_nodes.0.iter() {
        let WireNode::Joint(joint) = wire_node else {
            continue;
        };

        let joint_entity = model_registry.get_model_entity(joint);

        commands.entity(joint_entity).insert(Selected);
    }
}

/// Deselects the wire joints when a wire is deselected
fn on_deselect_wire(
    event: On<Remove<Selected>>,
    q_wires: Query<&WireNodes>,
    model_registry: Res<ModelRegistry>,
    mut commands: Commands,
) {
    let wire_nodes = q_wires.get(event.entity).unwrap();

    for wire_node in wire_nodes.0.iter() {
        let WireNode::Joint(joint) = wire_node else {
            continue;
        };

        if let Some(joint_entity) = model_registry.try_get_model_entity(joint) {
            // the joint may be despawned together with the wire
            commands.entity(joint_entity).try_remove::<Selected>();
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn create_wire(
    input: Res<ButtonInput<MouseButton>>,
    q_pins: Query<(&BoundingBox, &PinView)>,
    mut q_cursor: Query<(&mut Cursor, &Transform), With<Cursor>>,
    mut commands: Commands,
) {
    let (mut cursor, cursor_transform) = get_cursor_mut!(q_cursor);

    if !input.just_pressed(MouseButton::Left) {
        return;
    }

    if cursor.state != CursorState::Idle {
        return;
    }

    if cursor.just_finished_wire {
        return;
    }

    for (bbox, pin_view) in q_pins.iter() {
        if !bbox.point_in_bbox(cursor_transform.translation.truncate()) {
            continue;
        }

        // cursor is on pin
        let wire = commands
            .spawn((
                WireModelBundle::new(vec![WireNode::Pin(pin_view.uuid)]),
                WireDragPoint(cursor_transform.translation.truncate()),
            ))
            .id();

        cursor.state = CursorState::DraggingWire(wire);
        return;
    }
}

///HACK: terrible, but only temporary until grid snapping is implemented
pub fn update_wire_drag_point(
    q_cursor: Query<(&Cursor, &Transform)>,
    mut q_wires: Query<(&WireNodes, &mut WireDragPoint)>,
    input: Res<ButtonInput<KeyCode>>,
    q_wire_joints: Query<(&ModelId, &Position), With<WireJointModel>>,
    model_registry: Res<ModelRegistry>,
    q_pins: Query<(&GlobalTransform, &PinView)>,
) {
    let (cursor, cursor_transform) = get_cursor!(q_cursor);
    let cursor_position = cursor_transform.translation.truncate();

    let CursorState::DraggingWire(wire) = cursor.state else {
        return;
    };

    let Ok((wire_nodes, mut drag_point)) = q_wires.get_mut(wire) else {
        return;
    };

    //straight wire when holding shift
    if !input.pressed(KeyCode::ShiftLeft) {
        drag_point.0 = cursor_position;
        return;
    }

    let Some(&last_point) =
        wire_points(wire_nodes, &q_wire_joints, &q_pins, &model_registry).last()
    else {
        return;
    };

    let delta = (last_point - cursor_position).abs();

    let mut new_point = cursor_position;
    if delta.x > delta.y {
        new_point.y = last_point.y;
    } else {
        new_point.x = last_point.x;
    }

    drag_point.0 = new_point;
}

pub fn cancel_wire_placement(
    input: Res<ButtonInput<KeyCode>>,
    mut q_cursor: Query<&mut Cursor>,
    mut commands: Commands,
) {
    let mut cursor = get_cursor_mut!(q_cursor);

    if !input.just_pressed(KeyCode::Escape) {
        return;
    }

    if let CursorState::DraggingWire(wire_entity) = cursor.state {
        cursor.state = CursorState::Idle;
        commands.entity(wire_entity).try_despawn();
    }
}

pub fn finish_wire_placement(
    input: Res<ButtonInput<MouseButton>>,
    q_pins: Query<(&BoundingBox, &PinView)>,
    mut q_cursor: Query<(&mut Cursor, &Transform), With<Cursor>>,
    mut q_wires: Query<&mut WireNodes>,
    mut commands: Commands,
) {
    let (mut cursor, cursor_transform) = get_cursor_mut!(q_cursor);

    if !input.just_pressed(MouseButton::Left) {
        return;
    }

    let CursorState::DraggingWire(wire_entity) = cursor.state else {
        return;
    };

    let mut wire = q_wires.get_mut(wire_entity).unwrap();

    for (bbox, pin_view) in q_pins.iter() {
        if bbox.point_in_bbox(cursor_transform.translation.truncate()) {
            wire.0.push(WireNode::Pin(pin_view.uuid));
            commands.entity(wire_entity).remove::<WireDragPoint>();
            cursor.state = CursorState::Idle;
            cursor.just_finished_wire = true;
            return;
        }
    }
}

pub fn create_wire_joint(
    input: Res<ButtonInput<MouseButton>>,
    q_cursor: Query<&Cursor>,
    mut q_wires: Query<(&mut WireNodes, &WireDragPoint)>,
    mut commands: Commands,
) {
    let cursor = get_cursor!(q_cursor);

    if !input.just_pressed(MouseButton::Left) {
        return;
    }

    if let CursorState::DraggingWire(wire_entity) = cursor.state {
        if let Ok((mut wire, drag_point)) = q_wires.get_mut(wire_entity) {
            let position = Position(drag_point.0);
            let wire_joint = WireJointModelBundle::new(position);
            let uuid = wire_joint.model.id.0;
            commands.spawn(wire_joint);
            wire.0.push(WireNode::Joint(uuid));
        }
    }
}
