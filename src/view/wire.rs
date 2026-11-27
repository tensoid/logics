//! Wire views.

use bevy::{ecs::system::SystemParam, prelude::*};
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    model::{
        editor::WireDragPoint,
        position::Position,
        signal::{Signal, SignalState},
        wire::{WireEnd, WireJointModel, WireJoints, WireModel, WireStart},
    },
    view::{
        bounding_box::{BoundingBox, BoundingShape},
        pin::PinViewTarget,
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

/// Resolves the world positions of the points of wires:
/// the start pin, all joints in order and the end pin.
///
/// Pin positions are taken from the [`GlobalTransform`] of the pin views,
/// so this has to run after transform propagation to be up to date.
#[derive(SystemParam)]
pub struct WireGeometry<'w, 's> {
    wires: Query<
        'w,
        's,
        (
            &'static WireStart,
            Option<&'static WireEnd>,
            Option<&'static WireJoints>,
        ),
    >,
    joints: Query<'w, 's, &'static Position, With<WireJointModel>>,
    pin_views: Query<'w, 's, &'static PinViewTarget>,
    transforms: Query<'w, 's, &'static GlobalTransform>,
}

impl WireGeometry<'_, '_> {
    /// The points of a wire, or `None` if the wire or one of its pin views does not exist.
    pub fn points(&self, wire: Entity) -> Option<Vec<Vec2>> {
        let (start, end, joints) = self.wires.get(wire).ok()?;

        let mut points = vec![self.pin_position(start.0)?];
        if let Some(joints) = joints {
            points.extend(
                joints
                    .iter()
                    .filter_map(|joint| self.joints.get(joint).ok().map(|p| p.0)),
            );
        }
        if let Some(end) = end {
            points.push(self.pin_position(end.0)?);
        }

        Some(points)
    }

    fn pin_position(&self, pin: Entity) -> Option<Vec2> {
        let view = self.pin_views.get(pin).ok()?.view();
        Some(self.transforms.get(view).ok()?.translation().truncate())
    }
}

pub fn update_wire_views(
    q_wires: Query<(Entity, &Viewable<WireModel>, Option<&WireDragPoint>)>,
    wire_geometry: WireGeometry,
    mut q_wire_views: Query<&mut Shape, With<WireView>>,
) {
    for (wire, wire_viewable, drag_point) in q_wires.iter() {
        let Some(mut points) = wire_geometry.points(wire) else {
            continue;
        };
        let Ok(mut wire_shape) = q_wire_views.get_mut(wire_viewable.view().entity()) else {
            continue;
        };

        //TODO: only update wires whose points changed

        // wire that is currently being placed
        if let Some(drag_point) = drag_point {
            points.push(drag_point.0);
        }

        wire_shape.path = build_path(&shapes::Polygon {
            points,
            closed: false,
        });
    }
}

pub fn update_wire_bbox(
    q_wires: Query<(Entity, &Viewable<WireModel>)>,
    wire_geometry: WireGeometry,
    mut q_wire_views: Query<&mut BoundingBox, With<WireView>>,
) {
    for (wire, wire_viewable) in q_wires.iter() {
        let Some(points) = wire_geometry.points(wire) else {
            continue;
        };
        let Ok(mut wire_bbox) = q_wire_views.get_mut(wire_viewable.view().entity()) else {
            continue;
        };

        if let BoundingShape::Wire(wire_shape) = &mut wire_bbox.bounding_shape {
            wire_shape.points = points;
        }
    }
}

/// Updates the wire colors to match their signal.
#[allow(clippy::type_complexity)]
pub fn update_wire_view_signal_colors(
    q_wires: Query<
        (&Viewable<WireModel>, &SignalState),
        Or<(Changed<SignalState>, Added<Viewable<WireModel>>)>,
    >,
    mut q_wire_views: Query<&mut Shape, With<WireView>>,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    // Color Wires
    for (wire_viewable, signal_state) in q_wires.iter() {
        let Ok(mut wire_shape) = q_wire_views.get_mut(wire_viewable.view().entity()) else {
            continue;
        };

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
