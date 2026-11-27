//! Wire views.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    model::{
        base::{ModelId, ModelRegistry},
        editor::WireDragPoint,
        position::Position,
        signal::{Signal, SignalState},
        wire::{WireJointModel, WireModel, WireNode, WireNodes},
    },
    view::{
        bounding_box::{BoundingBox, BoundingShape},
        pin::PinView,
        render_settings::CircuitBoardRenderingSettings,
        shape_path::build_path,
    },
};

impl ViewableKind for WireModel {}

#[derive(Component)]
pub struct WireView;

#[derive(Bundle)]
pub struct WireViewBundle {
    wire_view: WireView,
    shape: Shape,
    transform: Transform,
    bounding_box: BoundingBox,
}

impl WireViewBundle {
    pub fn new(render_settings: &CircuitBoardRenderingSettings) -> Self {
        Self {
            shape: ShapeBuilder::with(&shapes::Line(Vec2::ZERO, Vec2::ZERO))
                .stroke((
                    render_settings.signal_low_color,
                    render_settings.wire_line_width,
                ))
                .build(),
            transform: Transform::from_xyz(0.0, 0.0, 0.005),
            wire_view: WireView,
            bounding_box: BoundingBox::wire_new(Vec::new(), render_settings.wire_line_width, true),
        }
    }
}

/// Builds the view of a wire once its [`Viewable`] is spawned.
pub fn build_wire_view(
    event: On<Add<Viewable<WireModel>>>,
    q_wires: Query<&Viewable<WireModel>>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok(viewable) = q_wires.get(event.entity) else {
        return;
    };

    commands
        .entity(viewable.view().entity())
        .insert(WireViewBundle::new(&render_settings));
}

/// Resolves the world positions of all nodes of a wire.
/// Pin positions are taken from the pins' [`GlobalTransform`],
/// so this has to run after transform propagation to be up to date.
pub fn wire_points(
    wire_nodes: &WireNodes,
    q_wire_joints: &Query<(&ModelId, &Position), With<WireJointModel>>,
    q_pins: &Query<(&GlobalTransform, &PinView)>,
    model_registry: &ModelRegistry,
) -> Vec<Vec2> {
    wire_nodes
        .0
        .iter()
        .map(|wire_node| match wire_node {
            WireNode::Joint(joint_uuid) => {
                q_wire_joints
                    .get(model_registry.get_model_entity(joint_uuid))
                    .unwrap()
                    .1
                     .0
            }
            WireNode::Pin(pin_uuid) => q_pins
                .iter()
                .find(|(_, pin_view)| pin_view.uuid == *pin_uuid)
                .unwrap()
                .0
                .translation()
                .truncate(),
        })
        .collect()
}

#[allow(clippy::type_complexity)]
pub fn update_wire_views(
    q_wires: Query<(&WireNodes, &Viewable<WireModel>, Option<&WireDragPoint>)>,
    q_pins: Query<(&GlobalTransform, &PinView)>,
    q_wire_joints: Query<(&ModelId, &Position), With<WireJointModel>>,
    model_registry: Res<ModelRegistry>,
    mut q_wire_views: Query<&mut Shape, With<WireView>>,
) {
    for (wire, wire_viewable, drag_point) in q_wires.iter() {
        let mut wire_shape = q_wire_views.get_mut(wire_viewable.view().entity()).unwrap();

        let mut points = wire_points(wire, &q_wire_joints, &q_pins, &model_registry);

        //TODO: optimize by checking if dragged first otherwise only change if changed,
        //maybe get dragged wire first then update changed ones

        // wire that is currently being placed
        if let Some(drag_point) = drag_point {
            points.push(drag_point.0);
        }

        let new_wire = shapes::Polygon {
            points,
            closed: false,
        };

        wire_shape.path = build_path(&new_wire);
    }
}

//TODO: performance
pub fn update_wire_bbox(
    q_wires: Query<(&WireNodes, &Viewable<WireModel>)>,
    mut q_wire_views: Query<&mut BoundingBox, With<WireView>>,
    q_wire_joints: Query<(&ModelId, &Position), With<WireJointModel>>,
    q_pins: Query<(&GlobalTransform, &PinView)>,
    model_registry: Res<ModelRegistry>,
) {
    for (wire_nodes, wire_viewable) in q_wires.iter() {
        let points = wire_points(wire_nodes, &q_wire_joints, &q_pins, &model_registry);

        let mut wire_bbox = q_wire_views.get_mut(wire_viewable.view().entity()).unwrap();

        match &mut wire_bbox.bounding_shape {
            BoundingShape::Wire(wire_shape) => {
                wire_shape.points = points;
            }
            _ => panic!("invalid bounding shape for wire"),
        }
    }
}

/// Updates the wire colors to match their signal.
pub fn update_wire_view_signal_colors(
    q_wires: Query<(&Viewable<WireModel>, &SignalState)>,
    mut q_wire_views: Query<&mut Shape, With<WireView>>,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    // Color Wires
    for (wire_viewable, signal_state) in q_wires.iter() {
        let mut wire_shape = q_wire_views.get_mut(wire_viewable.view().entity()).unwrap();

        let signal_wire_stroke = Stroke::new(
            match signal_state.get_signal() {
                Signal::Low => render_settings.signal_low_color,
                Signal::High => render_settings.signal_high_color,
                Signal::Conflict => render_settings.signal_conflict_color,
            },
            render_settings.wire_line_width,
        );

        if wire_shape.stroke != Some(signal_wire_stroke) {
            wire_shape.stroke = Some(signal_wire_stroke);
        }
    }
}
