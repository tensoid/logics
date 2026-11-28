//! Wire models: wires are a graph of straight segments.
//!
//! A [`WireSegment`] connects two endpoints, its [`SegmentStart`] and [`SegmentEnd`].
//! An endpoint is either a pin or a [`WireNode`], a free point where a wire bends,
//! branches (a junction) or ends. Pins and nodes connected by segments form one net.
//!
//! Despawning a pin or node despawns its segments. After every edit the graph is
//! cleaned up, see [`cleanup`]: this is also where wires get connected, everything
//! that touches is connected.
//!
//! The relationship targets ([`StartOfSegments`], [`EndOfSegments`]) are saved as well,
//! because relationship hooks do not run when loading.

pub mod cleanup;

use bevy::{
    ecs::{entity::EntityHashMap, system::SystemParam},
    prelude::*,
};
use moonshine_save::save::Save;

use crate::model::{
    devices::custom_chip::InsideChip,
    pin::{PinModel, PinOf},
    position::Position,
    rotation::Rotation,
    signal::SignalState,
};

/// A straight piece of wire between two endpoints (pins or [`WireNode`]s).
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(Save, SignalState)]
pub struct WireSegment;

/// A point where wire segments meet that is not a pin: a bend, a junction or a loose end.
#[derive(Component, Reflect, Clone, Default)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(Save, Position, SignalState)]
pub struct WireNode;

/// The endpoint a segment starts at.
#[derive(Component, Reflect, Debug)]
#[type_path = "logics"]
#[reflect(Component, FromWorld)]
#[relationship(relationship_target = StartOfSegments)]
pub struct SegmentStart(#[entities] pub Entity);

/// The endpoint a segment ends at.
#[derive(Component, Reflect, Debug)]
#[type_path = "logics"]
#[reflect(Component, FromWorld)]
#[relationship(relationship_target = EndOfSegments)]
pub struct SegmentEnd(#[entities] pub Entity);

/// All segments starting at an endpoint.
#[derive(Component, Reflect, Default, Debug)]
#[type_path = "logics"]
#[reflect(Component, Default)]
#[relationship_target(relationship = SegmentStart, linked_spawn)]
pub struct StartOfSegments(Vec<Entity>);

/// All segments ending at an endpoint.
#[derive(Component, Reflect, Default, Debug)]
#[type_path = "logics"]
#[reflect(Component, Default)]
#[relationship_target(relationship = SegmentEnd, linked_spawn)]
pub struct EndOfSegments(Vec<Entity>);

impl FromWorld for SegmentStart {
    fn from_world(_world: &mut World) -> Self {
        Self(Entity::PLACEHOLDER)
    }
}

impl FromWorld for SegmentEnd {
    fn from_world(_world: &mut World) -> Self {
        Self(Entity::PLACEHOLDER)
    }
}

/// The width of the net of a wire segment or node and whether its pins disagree on it,
/// set by the simulation. Not saved.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct NetWidth {
    pub width: u8,
    pub error: bool,
}

/// The components of a segment from `start` to `end`.
pub fn segment(start: Entity, end: Entity) -> impl Bundle {
    (WireSegment, SegmentStart(start), SegmentEnd(end))
}

/// Spawns a wire along `points`: a node at every point and segments in between.
/// The cleanup after the next edit connects the nodes to the pins, nodes and segments
/// they touch and removes the nodes that are not needed.
pub fn spawn_wire(commands: &mut Commands, points: &[Vec2]) {
    let nodes: Vec<Entity> = points
        .iter()
        .map(|&point| commands.spawn((WireNode, Position(point))).id())
        .collect();
    for pair in nodes.windows(2) {
        commands.spawn(segment(pair[0], pair[1]));
    }
}

/// Reads the wire graph: segments, their endpoints and where they are.
#[derive(SystemParam)]
pub struct WireGraph<'w, 's> {
    segments: Query<'w, 's, (&'static SegmentStart, &'static SegmentEnd), With<WireSegment>>,
    endpoints: Query<
        'w,
        's,
        (
            Option<&'static StartOfSegments>,
            Option<&'static EndOfSegments>,
        ),
    >,
    nodes: Query<'w, 's, &'static Position, With<WireNode>>,
    pins: Query<'w, 's, (&'static PinModel, &'static PinOf)>,
    devices: Query<'w, 's, (&'static Position, &'static Rotation)>,
}

impl WireGraph<'_, '_> {
    /// The endpoints of a segment.
    pub fn ends(&self, segment: Entity) -> Option<(Entity, Entity)> {
        let (start, end) = self.segments.get(segment).ok()?;
        Some((start.0, end.0))
    }

    /// The position of an endpoint (a pin or a node).
    pub fn position(&self, endpoint: Entity) -> Option<Vec2> {
        if let Ok(position) = self.nodes.get(endpoint) {
            return Some(position.0);
        }
        let (pin, pin_of) = self.pins.get(endpoint).ok()?;
        let (position, rotation) = self.devices.get(pin_of.0).ok()?;
        Some(pin.position(*position, *rotation))
    }

    /// The positions of the endpoints of a segment.
    pub fn points(&self, segment: Entity) -> Option<[Vec2; 2]> {
        let (start, end) = self.ends(segment)?;
        Some([self.position(start)?, self.position(end)?])
    }

    /// All segments that start or end at an endpoint.
    pub fn segments_at(&self, endpoint: Entity) -> impl Iterator<Item = Entity> + '_ {
        let (starts, ends) = self.endpoints.get(endpoint).unwrap_or((None, None));
        starts
            .into_iter()
            .flat_map(|starts| starts.iter())
            .chain(ends.into_iter().flat_map(|ends| ends.iter()))
    }

    /// Whether `entity` is a [`WireNode`].
    pub fn is_node(&self, entity: Entity) -> bool {
        self.nodes.contains(entity)
    }
}

/// A snapshot of the wire graph on the board (not inside custom chips), with all positions.
pub struct GraphSnapshot {
    /// Segments with their start and end.
    pub segments: Vec<(Entity, Entity, Entity)>,
    /// Positions of all nodes.
    pub nodes: EntityHashMap<Vec2>,
    /// Positions of all pins.
    pub pins: EntityHashMap<Vec2>,
}

impl GraphSnapshot {
    pub fn read(world: &mut World) -> Self {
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

    pub fn position(&self, endpoint: Entity) -> Option<Vec2> {
        self.nodes
            .get(&endpoint)
            .or_else(|| self.pins.get(&endpoint))
            .copied()
    }

    /// The segments at every endpoint.
    pub fn segments_at(&self) -> EntityHashMap<Vec<Entity>> {
        let mut segments_at: EntityHashMap<Vec<Entity>> = EntityHashMap::default();
        for &(segment, start, end) in &self.segments {
            segments_at.entry(start).or_default().push(segment);
            segments_at.entry(end).or_default().push(segment);
        }
        segments_at
    }
}
