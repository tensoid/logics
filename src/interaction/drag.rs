//! Dragging models, active in [`ToolState::Dragging`].
//!
//! Wires keep their right angles while models are dragged:
//!
//! - A single wire segment moves sideways only. A bend at its end moves along, so the
//!   neighboring segment stretches. Where the end cannot move (a pin, a junction, a straight
//!   continuation), a new segment is inserted that connects the moved segment to it.
//! - When devices (and selected segments) are moved, every segment from a moved to a fixed part
//!   gets a new bend that only moves along the segment, so the segment stays straight and the
//!   new piece next to the moved part is at a right angle to it.
//!
//! Bends and segments that turn out not to be needed are removed by the wire cleanup.

use bevy::{
    ecs::entity::{EntityHashMap, EntityHashSet},
    prelude::*,
};

use crate::{
    interaction::{
        pointer::{CursorWorldPosition, PointerHits, PointerTarget},
        tool::ToolState,
    },
    model::{
        editor::{DragAxis, Dragged, EditCommitted},
        pin::DevicePins,
        position::Position,
        wire::{
            cleanup::cleanup_wires, segment, GraphSnapshot, SegmentEnd, SegmentStart, WireNode,
        },
    },
};

/// The direction of a segment from `a` to `b`, if it is horizontal or vertical.
fn direction(a: Vec2, b: Vec2) -> Option<DragAxis> {
    match (a.x == b.x, a.y == b.y) {
        (false, true) => Some(DragAxis::Horizontal),
        (true, false) => Some(DragAxis::Vertical),
        _ => None,
    }
}

fn perpendicular(axis: DragAxis) -> DragAxis {
    match axis {
        DragAxis::Horizontal => DragAxis::Vertical,
        DragAxis::Vertical => DragAxis::Horizontal,
        DragAxis::Both => DragAxis::Both,
    }
}

/// Replaces the end of `segment` at `endpoint` with a new node at the same place,
/// connected to `endpoint` by a new segment. Returns the new node.
fn insert_connector(
    world: &mut World,
    segment_entity: Entity,
    endpoint: Entity,
    at: Vec2,
    ends: (Entity, Entity),
) -> Entity {
    let node = world.spawn((WireNode, Position(at))).id();
    match ends.0 == endpoint {
        true => world.entity_mut(segment_entity).insert(SegmentStart(node)),
        false => world.entity_mut(segment_entity).insert(SegmentEnd(node)),
    };
    world.spawn(segment(endpoint, node));
    node
}

/// Starts dragging the selected `models` with the cursor at `cursor`.
/// `pressed_segment` is the segment the drag was started on, if any.
pub fn begin_drag(
    world: &mut World,
    models: Vec<Entity>,
    pressed_segment: Option<Entity>,
    cursor: Vec2,
) {
    let graph = GraphSnapshot::read(world);
    let segments_at = graph.segments_at();
    let ends: EntityHashMap<(Entity, Entity)> = graph
        .segments
        .iter()
        .map(|&(segment, start, end)| (segment, (start, end)))
        .collect();
    let direction_of = |segment: Entity| {
        let (start, end) = ends.get(&segment)?;
        direction(graph.position(*start)?, graph.position(*end)?)
    };

    // a single straight segment moves sideways
    if let (Some(pressed), [only]) = (pressed_segment, models.as_slice()) {
        if let (true, Some(along)) = (pressed == *only, direction_of(pressed)) {
            let sideways = perpendicular(along);
            let (start, end) = ends[&pressed];
            for endpoint in [start, end] {
                let Some(at) = graph.position(endpoint) else {
                    continue;
                };
                // a bend or loose end moves along, the segments at it stretch
                let movable = graph.nodes.contains_key(&endpoint)
                    && segments_at[&endpoint]
                        .iter()
                        .filter(|&&other| other != pressed)
                        .all(|&other| direction_of(other) == Some(sideways));
                let node = match movable {
                    true => endpoint,
                    false => insert_connector(world, pressed, endpoint, at, (start, end)),
                };
                world
                    .entity_mut(node)
                    .insert(Dragged::new(Position(at), cursor, sideways));
            }
            return;
        }
    }

    // devices and the nodes of selected segments move with the cursor
    let mut moved: Vec<Entity> = Vec::new();
    for &model in &models {
        match ends.get(&model) {
            Some(&(start, end)) => moved.extend(
                [start, end]
                    .into_iter()
                    .filter(|endpoint| graph.nodes.contains_key(endpoint)),
            ),
            None => moved.push(model),
        }
    }
    moved.sort();
    moved.dedup();

    let mut moving: EntityHashSet = moved.iter().copied().collect();
    for &model in &moved {
        if let Some(pins) = world.get::<DevicePins>(model) {
            moving.extend(pins.iter());
        }
        if let Some(&position) = world.get::<Position>(model) {
            world
                .entity_mut(model)
                .insert(Dragged::new(position, cursor, DragAxis::Both));
        }
    }

    // segments from moved to fixed parts get a bend that slides along them
    for &(segment_entity, start, end) in &graph.segments {
        let (moved_end, fixed_end) = match (moving.contains(&start), moving.contains(&end)) {
            (true, false) => (start, end),
            (false, true) => (end, start),
            _ => continue,
        };
        let (Some(at), Some(along)) = (graph.position(moved_end), direction_of(segment_entity))
        else {
            continue;
        };
        let _ = fixed_end;
        let node = insert_connector(world, segment_entity, moved_end, at, (start, end));
        world
            .entity_mut(node)
            .insert(Dragged::new(Position(at), cursor, along));
    }
}

/// Moves the dragged models with the cursor, snapped to the grid.
///
/// Every model is snapped on its own, so models that are on the grid keep their distances
/// and models that are not (yet) on the grid are moved onto it.
pub fn drag(cursor: Res<CursorWorldPosition>, mut q_dragged: Query<(&mut Position, &Dragged)>) {
    for (mut position, dragged) in q_dragged.iter_mut() {
        let target = dragged.position(cursor.0);
        if position.0 != target {
            position.0 = target;
        }
    }
}

/// Stops dragging when the mouse button is released.
/// Models dropped onto a [`DeleteDropZone`](crate::interaction::pointer::DeleteDropZone)
/// (the chip selector) are deleted.
pub fn release_drag(
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: PointerHits,
    q_dragged: Query<(Entity, &Position, &Dragged)>,
    mut next_tool: ResMut<NextState<ToolState>>,
    mut edits: MessageWriter<EditCommitted>,
    mut commands: Commands,
) {
    if mouse.pressed(MouseButton::Left) {
        return;
    }

    let dropped_on_delete_zone = pointer.target() == PointerTarget::DeleteZone;
    if dropped_on_delete_zone {
        for (entity, ..) in q_dragged.iter() {
            commands.entity(entity).try_despawn();
        }
    }

    let edited = q_dragged.iter().any(|(_, position, dragged)| {
        match (dropped_on_delete_zone, dragged.start) {
            // deleting placed models is an edit, dropping a new device back only cancels it
            (true, start) => start.is_some(),
            // placing a new device
            (false, None) => true,
            (false, Some(start)) => start != *position,
        }
    });
    if edited {
        edits.write(EditCommitted);
    }

    next_tool.set(ToolState::Idle);
}

/// Removes [`Dragged`] from all models when dragging ends, and the bends that were
/// inserted for the drag but are not needed.
pub fn end_drag(q_dragged: Query<Entity, With<Dragged>>, mut commands: Commands) {
    for entity in q_dragged.iter() {
        commands.entity(entity).try_remove::<Dragged>();
    }
    commands.queue(cleanup_wires);
}
