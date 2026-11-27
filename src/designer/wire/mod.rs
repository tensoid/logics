use bevy::{prelude::*, transform::TransformSystems};
use bevy_prototype_lyon::{plugin::BuildShapes, prelude::*};
use moonshine_view::prelude::*;
use uuid::Uuid;
use wire_joint::{create_wire_joint, WireJointModel};

pub mod wire_joint;

use crate::{
    get_cursor, get_cursor_mut, simulation::simulation::propagate_signals,
    ui::cursor_captured::IsCursorCaptured,
};

use super::{
    bounding_box::{BoundingBox, BoundingShape},
    cursor::{Cursor, CursorState},
    model::{Model, ModelId, ModelRegistry},
    pin::PinView,
    position::Position,
    render_settings::CircuitBoardRenderingSettings,
    selection::Selected,
    shape_path::build_path,
    signal::{Signal, SignalState},
};

//TODO: refactor highlight code (observers)
//TODO: fix line jank (LineList)
//TODO: split into files
//TODO: Only ever access model, view only accessed from model itself for syncing
pub struct WirePlugin;

impl Plugin for WirePlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<WireNodes>()
            .register_type::<WireJointModel>()
            .register_type::<WireModel>();

        app.add_observer(on_create_wire);
        app.add_observer(on_remove_wire);

        app.register_viewable::<WireModel>()
            .add_observer(build_wire_view);
        app.add_systems(
            Update,
            (
                finish_wire_placement,
                create_wire_joint.before(propagate_signals),
                update_wire_drag_point,
                create_wire,
            )
                .chain()
                .run_if(resource_equals(IsCursorCaptured(false))),
        )
        .add_systems(Update, cancel_wire_placement)
        .add_systems(
            Update,
            update_wire_view_signal_colors.after(propagate_signals),
        )
        // These read the pins' GlobalTransform, so they have to run after transform propagation,
        // otherwise freshly spawned pins are still at the origin. Running before BuildShapes lets
        // lyon mesh the updated paths in the same frame.
        .add_systems(
            PostUpdate,
            (update_wire_views, update_wire_bbox)
                .after(TransformSystems::Propagate)
                .before(BuildShapes),
        );
        //TODO: observers or Changed<> Filter
    }
}

//TODO: rename
#[derive(Clone, Reflect, Debug, PartialEq, Eq, Hash)]
pub enum WireNode {
    Pin(Uuid),
    Joint(Uuid),
}

#[derive(Component, Reflect, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[reflect(Component, Default)]
pub struct WireNodes(pub Vec<WireNode>);

/// Marker component for wire models
#[derive(Component, Reflect, Clone)]
#[reflect(Component)]
pub struct WireModel;

impl ViewableKind for WireModel {}

#[derive(Bundle)]
pub struct WireModelBundle {
    pub wire_model: WireModel,
    pub wire_nodes: WireNodes,
    pub model: Model,
    pub signal_state: SignalState,
}

impl WireModelBundle {
    pub fn new(wire_nodes: Vec<WireNode>) -> Self {
        Self {
            wire_model: WireModel,
            model: Model::new(),
            wire_nodes: WireNodes(wire_nodes),
            signal_state: SignalState::new(Signal::Low),
        }
    }
}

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
            commands.entity(joint_entity).remove::<Selected>();
        }
    }
}

/// HACK:
/// Failsafe for when a wire is being deleted but its wire joints arent.
/// Should be obsolete once wires can survive without needing to be connected to a device.
fn on_remove_wire(
    event: On<Remove<WireNodes>>,
    q_wires: Query<&WireNodes>,
    model_registry: Res<ModelRegistry>,
    mut commands: Commands,
) {
    let wire_nodes = q_wires.get(event.entity).unwrap();

    let mut entities_to_delete: Vec<Entity> = Vec::new();

    for wire_node in wire_nodes.0.iter() {
        let WireNode::Joint(wire_joint) = wire_node else {
            continue;
        };

        if let Some(entity) = model_registry.try_get_model_entity(wire_joint) {
            entities_to_delete.push(entity);
        }
    }

    for entity in entities_to_delete {
        commands.entity(entity).try_despawn();
    }
}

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
fn build_wire_view(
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
    q_wires: Query<(&mut WireNodes, &Viewable<WireModel>, Entity)>,
    q_pins: Query<(&GlobalTransform, &PinView)>,
    q_wire_joints: Query<(&ModelId, &Position), With<WireJointModel>>,
    model_registry: Res<ModelRegistry>,
    q_cursor: Query<&Cursor>,
    mut q_wire_views: Query<&mut Shape, With<WireView>>,
) {
    let cursor = get_cursor!(q_cursor);

    for (wire, wire_viewable, wire_entity) in q_wires.iter() {
        let mut wire_shape = q_wire_views.get_mut(wire_viewable.view().entity()).unwrap();

        let mut points = wire_points(wire, &q_wire_joints, &q_pins, &model_registry);

        //TODO: optimize by checking if dragged first otherwise only change if changed,
        //maybe get dragged wire first then update changed ones

        // straight wire when holding shift
        if let CursorState::DraggingWire(wire, drag_position) = cursor.state {
            if wire_entity == wire {
                points.push(drag_position);
            }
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
            .spawn(WireModelBundle::new(vec![WireNode::Pin(pin_view.uuid)]))
            .id();

        cursor.state = CursorState::DraggingWire(wire, cursor_transform.translation.truncate());
        return;
    }
}

///HACK: terrible, but only temporary until grid snapping is implemented
pub fn update_wire_drag_point(
    mut q_cursor: Query<(&mut Cursor, &Transform), With<Cursor>>,
    q_wires: Query<&mut WireNodes>,
    input: Res<ButtonInput<KeyCode>>,
    q_wire_joints: Query<(&ModelId, &Position), With<WireJointModel>>,
    model_registry: Res<ModelRegistry>,
    q_pins: Query<(&GlobalTransform, &PinView)>,
) {
    let (mut cursor, cursor_transform) = get_cursor_mut!(q_cursor);

    let CursorState::DraggingWire(wire, ref mut pos) = cursor.state else {
        return;
    };

    //straight wire when holding shift
    if !input.pressed(KeyCode::ShiftLeft) {
        *pos = cursor_transform.translation.truncate();
    } else {
        //HACK: duplicate code
        let last_point = match q_wires.get(wire).unwrap().0.last().unwrap() {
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
        };

        let delta = (last_point - cursor_transform.translation.truncate()).abs();

        let mut new_point = cursor_transform.translation.truncate();
        if delta.x > delta.y {
            new_point.y = last_point.y;
        } else {
            new_point.x = last_point.x;
        }

        *pos = new_point;
    }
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

    if let CursorState::DraggingWire(wire_entity, _) = cursor.state {
        cursor.state = CursorState::Idle;
        commands.entity(wire_entity).try_despawn();
    }
}

//TODO: make faster by not updating colors that havent changed.
/**
 * Updates all colors that are bound to a signal, e.g. pins or wires.
 */
#[allow(clippy::type_complexity)]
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

pub fn finish_wire_placement(
    input: Res<ButtonInput<MouseButton>>,
    q_pins: Query<(&BoundingBox, &PinView)>,
    mut q_cursor: Query<(&mut Cursor, &Transform), With<Cursor>>,
    mut q_wires: Query<&mut WireNodes>,
) {
    let (mut cursor, cursor_transform) = get_cursor_mut!(q_cursor);

    if !input.just_pressed(MouseButton::Left) {
        return;
    }

    let CursorState::DraggingWire(wire_entity, _) = cursor.state else {
        return;
    };

    let mut wire = q_wires.get_mut(wire_entity).unwrap();

    for (bbox, pin_view) in q_pins.iter() {
        if bbox.point_in_bbox(cursor_transform.translation.truncate()) {
            wire.0.push(WireNode::Pin(pin_view.uuid));
            cursor.state = CursorState::Idle;
            cursor.just_finished_wire = true;
            return;
        }
    }
}
