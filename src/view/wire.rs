//! Wire views: a line for every [`WireSegment`] and a dot for every [`WireNode`].
//!
//! The dot of a node shows what it is: a junction (three or more segments) gets a big dot,
//! a loose end a medium one, and a bend a dot as wide as the wire, which rounds the corner.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_core::kind::Kind;
use moonshine_view::prelude::*;

use crate::{
    model::{
        devices::custom_chip::InsideChip,
        position::Position,
        signal::{Signal, SignalState},
        wire::{NetWidth, WireGraph, WireNode, WireSegment},
    },
    view::{
        bounding_box::{BoundingBox, BoundingShape},
        render_settings::CircuitBoardRenderingSettings,
        shape_path::build_path,
    },
};

/// Wire segments on the board, not the ones inside custom chips.
pub struct SegmentViewKind;

impl Kind for SegmentViewKind {
    type Filter = (With<WireSegment>, Without<InsideChip>);
}

impl ViewableKind for SegmentViewKind {}

/// Wire nodes on the board, not the ones inside custom chips.
pub struct NodeViewKind;

impl Kind for NodeViewKind {
    type Filter = (With<WireNode>, Without<InsideChip>);
}

impl ViewableKind for NodeViewKind {}

/// Height of wires above the board: segments, node dots.
const SEGMENT_Z: f32 = 0.005;
const NODE_Z: f32 = 0.006;

/// The view of a segment: a straight line between its endpoints.
#[derive(Component)]
pub struct SegmentView {
    /// The points the line was last built with.
    points: [Vec2; 2],
}

/// The view of a node: an invisible circle that can be pointed at, with the visible dot as child.
#[derive(Component)]
pub struct NodeView {
    /// The number of segments the dot was last built for, and whether it is on a bus.
    degree: usize,
    bus: bool,
}

/// The visible dot of a node.
#[derive(Component)]
pub struct NodeDot;

impl CircuitBoardRenderingSettings {
    pub fn signal_color(&self, signal: Signal) -> Color {
        match signal {
            Signal::Low => self.signal_low_color,
            Signal::High => self.signal_high_color,
            Signal::Conflict => self.signal_conflict_color,
        }
    }

    /// The radius of the dot of a node with `degree` segments, bigger on a bus.
    fn node_dot_radius(&self, degree: usize, bus: bool) -> f32 {
        let extra = if bus { 1.5 } else { 0.0 };
        match degree {
            0 | 2 => self.line_width(bus) / 2.0,
            1 => self.wire_loose_end_radius + extra,
            _ => self.wire_junction_radius + extra,
        }
    }

    fn line_width(&self, bus: bool) -> f32 {
        match bus {
            true => self.bus_line_width,
            false => self.wire_line_width,
        }
    }

    /// The color and line width of a wire with `state` on a net of `width`.
    /// Single bit wires show their signal. A bus is blue, lighter when its value is not 0,
    /// and red if a bit is in conflict or its pins do not agree on the width.
    pub fn wire_look(&self, state: &SignalState, width: Option<&NetWidth>) -> (Color, f32) {
        let width = width.copied().unwrap_or(NetWidth {
            width: 1,
            error: false,
        });
        let value = state.get_value();
        let color = match (width.width > 1, width.error) {
            (_, true) => self.signal_conflict_color,
            (false, false) => self.signal_color(value.bit(0)),
            (true, false) => match (value.conflict != 0, value.bits != 0) {
                (true, _) => self.signal_conflict_color,
                (false, true) => self.bus_high_color,
                (false, false) => self.bus_low_color,
            },
        };
        (color, self.line_width(width.width > 1))
    }
}

fn line(points: [Vec2; 2]) -> tess::path::Path {
    build_path(&shapes::Line(points[0], points[1]))
}

fn dot(radius: f32) -> tess::path::Path {
    build_path(&shapes::Circle {
        radius,
        ..default()
    })
}

/// Builds the view of a segment once its [`Viewable`] is spawned.
pub fn build_segment_view(
    event: On<Add<Viewable<SegmentViewKind>>>,
    q_segments: Query<(&Viewable<SegmentViewKind>, &SignalState)>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, signal)) = q_segments.get(event.entity) else {
        return;
    };

    commands.entity(viewable.view().entity()).insert((
        Name::new("Segment"),
        SegmentView {
            points: [Vec2::ZERO; 2],
        },
        ShapeBuilder::with(&shapes::Line(Vec2::ZERO, Vec2::ZERO))
            .stroke((
                render_settings.signal_color(signal.get_signal()),
                render_settings.wire_line_width,
            ))
            .build(),
        Transform::from_xyz(0.0, 0.0, SEGMENT_Z),
        BoundingBox::wire(),
    ));
}

/// Builds the view of a node once its [`Viewable`] is spawned.
pub fn build_node_view(
    event: On<Add<Viewable<NodeViewKind>>>,
    q_nodes: Query<(&Viewable<NodeViewKind>, &Position, &SignalState)>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, signal)) = q_nodes.get(event.entity) else {
        return;
    };

    commands.entity(viewable.view().entity()).insert((
        Name::new("Node"),
        NodeView {
            degree: 0,
            bus: false,
        },
        ShapeBuilder::with(&shapes::Circle {
            radius: render_settings.wire_node_pick_radius,
            ..default()
        })
        .fill(Color::NONE)
        .build(),
        Transform::from_translation(position.to_translation(NODE_Z)),
        children![(
            NodeDot,
            ShapeBuilder::with(&shapes::Circle {
                radius: render_settings.node_dot_radius(0, false),
                ..default()
            })
            .fill(render_settings.signal_color(signal.get_signal()))
            .build(),
            Transform::default(),
            Pickable::IGNORE,
        )],
    ));
}

/// Moves the lines of segments to their endpoints.
pub fn update_segment_views(
    q_segments: Query<(Entity, &Viewable<SegmentViewKind>)>,
    wire_graph: WireGraph,
    mut q_views: Query<(&mut SegmentView, &mut Shape, &mut BoundingBox)>,
) {
    for (segment, viewable) in q_segments.iter() {
        let Some(points) = wire_graph.points(segment) else {
            continue;
        };
        let Ok((mut view, mut shape, mut bbox)) = q_views.get_mut(viewable.view().entity()) else {
            continue;
        };
        if view.points == points {
            continue;
        }

        view.points = points;
        shape.path = line(points);
        bbox.bounding_shape = BoundingShape::Wire(points.to_vec());
    }
}

/// Moves the views of nodes to their position and sizes their dot by their number of segments.
pub fn update_node_views(
    q_nodes: Query<(
        Entity,
        &Viewable<NodeViewKind>,
        &Position,
        Option<&NetWidth>,
    )>,
    wire_graph: WireGraph,
    mut q_views: Query<(&mut NodeView, &mut Transform, &Children)>,
    mut q_dots: Query<&mut Shape, With<NodeDot>>,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    for (node, viewable, position, width) in q_nodes.iter() {
        let Ok((mut view, mut transform, children)) = q_views.get_mut(viewable.view().entity())
        else {
            continue;
        };

        let translation = position.to_translation(NODE_Z);
        if transform.translation != translation {
            transform.translation = translation;
        }

        let degree = wire_graph.segments_at(node).count();
        let bus = width.is_some_and(|width| width.width > 1);
        if view.degree != degree || view.bus != bus {
            view.degree = degree;
            view.bus = bus;
            for &child in children {
                if let Ok(mut shape) = q_dots.get_mut(child) {
                    shape.path = dot(render_settings.node_dot_radius(degree, bus));
                }
            }
        }
    }
}

/// Colors segments and node dots by their signal.
#[allow(clippy::type_complexity)]
pub fn update_wire_signal_colors(
    q_segments: Query<
        (&Viewable<SegmentViewKind>, &SignalState, Option<&NetWidth>),
        Or<(
            Changed<SignalState>,
            Changed<NetWidth>,
            Added<Viewable<SegmentViewKind>>,
        )>,
    >,
    q_nodes: Query<
        (&Viewable<NodeViewKind>, &SignalState, Option<&NetWidth>),
        Or<(
            Changed<SignalState>,
            Changed<NetWidth>,
            Added<Viewable<NodeViewKind>>,
        )>,
    >,
    q_children: Query<&Children>,
    mut q_shapes: Query<&mut Shape>,
    q_dots: Query<(), With<NodeDot>>,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    for (viewable, signal, width) in q_segments.iter() {
        let (color, line_width) = render_settings.wire_look(signal, width);
        let stroke = Stroke::new(color, line_width);
        if let Ok(mut shape) = q_shapes.get_mut(viewable.view().entity()) {
            if shape.stroke != Some(stroke) {
                shape.stroke = Some(stroke);
            }
        }
    }

    for (viewable, signal, width) in q_nodes.iter() {
        let fill = Fill::color(render_settings.wire_look(signal, width).0);
        let Ok(children) = q_children.get(viewable.view().entity()) else {
            continue;
        };
        for child in children.iter().filter(|&child| q_dots.contains(child)) {
            if let Ok(mut shape) = q_shapes.get_mut(child) {
                shape.fill = Some(fill);
            }
        }
    }
}
