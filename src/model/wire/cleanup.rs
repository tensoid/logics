//! Keeps the wire graph clean after every edit.
//!
//! Wires are connected by touching: wire ends are only put down at points, and this cleanup
//! decides what they connect to. The rules, applied until nothing changes anymore:
//!
//! 1. A node at the same point as a pin or another node is merged into it.
//! 2. Segments from an endpoint to itself and duplicate segments are removed.
//! 3. A segment is split at every node that lies on it, which makes a junction.
//! 4. Nodes without segments are removed.
//! 5. A node between exactly two segments in a straight line is removed,
//!    and the two segments become one.
//!
//! Crossing segments are not connected, only nodes on segments are.
//!
//! The circuits inside custom chips are left alone, they are not part of the board.

use bevy::{
    ecs::entity::{EntityHashMap, EntityHashSet},
    platform::collections::HashMap,
    prelude::*,
};

use crate::model::{
    devices::custom_chip::InsideChip,
    pin::{PinModel, PinOf},
    position::Position,
    rotation::Rotation,
};

use super::{SegmentEnd, SegmentStart, WireNode, WireSegment};

/// How far apart two points can be and still count as the same point.
const EPSILON: f32 = 1e-3;

/// Maximum number of passes over all rules, a safeguard against rules undoing each other.
const MAX_PASSES: usize = 32;

/// Applies all cleanup rules, see the [module documentation](self).
pub fn cleanup_wires(world: &mut World) {
    for _ in 0..MAX_PASSES {
        let changed = merge_coincident_endpoints(world)
            | remove_degenerate_segments(world)
            | split_segments_at_nodes(world)
            | remove_unused_nodes(world)
            | merge_straight_nodes(world);
        if !changed {
            return;
        }
    }
    warn!("Wire cleanup did not finish after {MAX_PASSES} passes");
}

/// A snapshot of the wire graph, taken before each rule.
struct Graph {
    /// Segments with their start and end.
    segments: Vec<(Entity, Entity, Entity)>,
    /// Positions of all nodes.
    nodes: EntityHashMap<Vec2>,
    /// Positions of all pins.
    pins: EntityHashMap<Vec2>,
}

impl Graph {
    fn read(world: &mut World) -> Self {
        let segments = world
            .query_filtered::<(Entity, &SegmentStart, &SegmentEnd), (With<WireSegment>, Without<InsideChip>)>()
            .iter(world)
            .map(|(segment, start, end)| (segment, start.0, end.0))
            .collect();

        let nodes = world
            .query_filtered::<(Entity, &Position), (With<WireNode>, Without<InsideChip>)>()
            .iter(world)
            .map(|(node, position)| (node, position.0))
            .collect();

        let devices: EntityHashMap<(Position, Rotation)> = world
            .query_filtered::<(Entity, &Position, &Rotation), Without<InsideChip>>()
            .iter(world)
            .map(|(device, position, rotation)| (device, (*position, *rotation)))
            .collect();
        let pins = world
            .query_filtered::<(Entity, &PinModel, &PinOf), Without<InsideChip>>()
            .iter(world)
            .filter_map(|(pin, model, pin_of)| {
                let (position, rotation) = devices.get(&pin_of.0)?;
                Some((pin, model.position(*position, *rotation)))
            })
            .collect();

        Self {
            segments,
            nodes,
            pins,
        }
    }

    fn position(&self, endpoint: Entity) -> Option<Vec2> {
        self.nodes
            .get(&endpoint)
            .or_else(|| self.pins.get(&endpoint))
            .copied()
    }

    /// The segments at every endpoint.
    fn segments_at(&self) -> EntityHashMap<Vec<Entity>> {
        let mut segments_at: EntityHashMap<Vec<Entity>> = EntityHashMap::default();
        for &(segment, start, end) in &self.segments {
            segments_at.entry(start).or_default().push(segment);
            segments_at.entry(end).or_default().push(segment);
        }
        segments_at
    }
}

/// Moves every segment end at `from` to `into`.
fn reconnect(world: &mut World, from: Entity, into: Entity, segments: &[(Entity, Entity, Entity)]) {
    for &(segment, start, end) in segments {
        if start == from {
            world.entity_mut(segment).insert(SegmentStart(into));
        }
        if end == from {
            world.entity_mut(segment).insert(SegmentEnd(into));
        }
    }
}

/// Rule 1: merges nodes into pins and nodes at the same point.
fn merge_coincident_endpoints(world: &mut World) -> bool {
    let graph = Graph::read(world);

    // pins first, so a node at a pin is merged into the pin
    let key = |point: Vec2| {
        (
            (point.x / EPSILON).round() as i64,
            (point.y / EPSILON).round() as i64,
        )
    };
    let mut first_at: HashMap<(i64, i64), Entity> = HashMap::default();
    for (&pin, &position) in &graph.pins {
        first_at.entry(key(position)).or_insert(pin);
    }

    let mut merges = Vec::new();
    let mut nodes: Vec<(Entity, Vec2)> = graph.nodes.iter().map(|(&n, &p)| (n, p)).collect();
    // deterministic: the oldest node survives
    nodes.sort_by_key(|(node, _)| *node);
    for (node, position) in nodes {
        match first_at.get(&key(position)) {
            Some(&into) => merges.push((node, into)),
            None => {
                first_at.insert(key(position), node);
            }
        }
    }

    for &(node, into) in &merges {
        reconnect(world, node, into, &graph.segments);
        world.entity_mut(node).despawn();
    }
    !merges.is_empty()
}

/// Rule 2: removes segments from an endpoint to itself and duplicate segments.
fn remove_degenerate_segments(world: &mut World) -> bool {
    let graph = Graph::read(world);

    let mut seen = EntityHashMap::<EntityHashSet>::default();
    let mut removed = Vec::new();
    for &(segment, start, end) in &graph.segments {
        let (a, b) = if start < end {
            (start, end)
        } else {
            (end, start)
        };
        if a == b || !seen.entry(a).or_default().insert(b) {
            removed.push(segment);
        }
    }

    for &segment in &removed {
        world.entity_mut(segment).despawn();
    }
    !removed.is_empty()
}

/// Whether `point` lies on the segment from `a` to `b`, but not at one of its ends.
fn lies_inside(point: Vec2, a: Vec2, b: Vec2) -> bool {
    let (ab, ap) = (b - a, point - a);
    let length = ab.length();
    if length < EPSILON {
        return false;
    }
    let distance_to_line = ab.perp_dot(ap).abs() / length;
    let along = ab.dot(ap) / length;
    distance_to_line < EPSILON && along > EPSILON && along < length - EPSILON
}

/// Rule 3: splits segments at the nodes that lie on them.
fn split_segments_at_nodes(world: &mut World) -> bool {
    let graph = Graph::read(world);

    let mut changed = false;
    for &(segment, start, end) in &graph.segments {
        let (Some(a), Some(b)) = (graph.position(start), graph.position(end)) else {
            continue;
        };
        // one split per segment and pass, the new parts are checked in the next pass
        let Some((&node, _)) = graph
            .nodes
            .iter()
            .filter(|(&node, _)| node != start && node != end)
            .find(|(_, &position)| lies_inside(position, a, b))
        else {
            continue;
        };

        world.entity_mut(segment).insert(SegmentEnd(node));
        world.spawn(super::segment(node, end));
        changed = true;
    }
    changed
}

/// Rule 4: removes nodes without segments.
fn remove_unused_nodes(world: &mut World) -> bool {
    let graph = Graph::read(world);
    let segments_at = graph.segments_at();

    let unused: Vec<Entity> = graph
        .nodes
        .keys()
        .copied()
        .filter(|node| !segments_at.contains_key(node))
        .collect();

    for &node in &unused {
        world.entity_mut(node).despawn();
    }
    !unused.is_empty()
}

/// Rule 5: removes nodes in the middle of a straight line, joining their two segments.
fn merge_straight_nodes(world: &mut World) -> bool {
    let graph = Graph::read(world);
    let segments_at = graph.segments_at();
    let ends: EntityHashMap<(Entity, Entity)> = graph
        .segments
        .iter()
        .map(|&(segment, start, end)| (segment, (start, end)))
        .collect();
    let other_end = |segment: Entity, endpoint: Entity| {
        let (start, end) = ends[&segment];
        if start == endpoint {
            end
        } else {
            start
        }
    };

    // segments changed in this pass, their nodes are checked again in the next pass
    let mut touched = EntityHashSet::default();
    let mut changed = false;

    let mut nodes: Vec<(Entity, Vec2)> = graph.nodes.iter().map(|(&n, &p)| (n, p)).collect();
    nodes.sort_by_key(|(node, _)| *node);
    for (node, position) in nodes {
        let Some(&[kept, removed]) = segments_at.get(&node).map(Vec::as_slice) else {
            continue;
        };
        if touched.contains(&kept) || touched.contains(&removed) {
            continue;
        }

        let (a, b) = (other_end(kept, node), other_end(removed, node));
        let (Some(pa), Some(pb)) = (graph.position(a), graph.position(b)) else {
            continue;
        };
        if a == b || !lies_inside(position, pa, pb) {
            continue;
        }

        // `kept` now reaches from `a` to `b`
        let (start, _) = ends[&kept];
        match start == node {
            true => world.entity_mut(kept).insert(SegmentStart(b)),
            false => world.entity_mut(kept).insert(SegmentEnd(b)),
        };
        world.entity_mut(removed).despawn();
        world.entity_mut(node).despawn();

        touched.insert(kept);
        touched.insert(removed);
        changed = true;
    }
    changed
}
