//! Selection highlighting of devices and wires.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    find_descendant, get_model,
    model::{
        base::{ModelId, ModelRegistry},
        editor::Selected,
        position::Position,
        wire::{WireJointModel, WireModel, WireNodes},
    },
    view::{
        bounding_box::{BoundingBox, BoundingShape},
        device::DeviceViewKind,
        pin::PinView,
        render_settings::CircuitBoardRenderingSettings,
        shape_path::build_path,
        wire::wire_points,
    },
};

#[derive(Component)]
pub struct DeviceSelectionOutline;

#[derive(Bundle)]
pub struct DeviceSelectionOutlineBundle {
    selection_outline: DeviceSelectionOutline,
    shape: Shape,
    transform: Transform,
}

impl DeviceSelectionOutlineBundle {
    pub fn new(
        render_settings: &CircuitBoardRenderingSettings,
        extents: Vec2,
        device_transform: Transform,
    ) -> Self {
        Self {
            selection_outline: DeviceSelectionOutline,
            shape: ShapeBuilder::with(&shapes::Rectangle {
                extents,
                ..default()
            })
            .stroke((
                render_settings.device_stroke_color_selected,
                render_settings.device_stroke_width,
            ))
            .build(),
            transform: Transform::from_xyz(0.0, 0.0, 1.0).with_rotation(device_transform.rotation),
        }
    }
}

#[derive(Component)]
pub struct WireSelectionOutline;

#[derive(Bundle)]
pub struct WireSelectionOutlineBundle {
    selection_outline: WireSelectionOutline,
    shape: Shape,
    transform: Transform,
}

impl WireSelectionOutlineBundle {
    pub fn new(render_settings: &CircuitBoardRenderingSettings, points: Vec<Vec2>) -> Self {
        Self {
            selection_outline: WireSelectionOutline,
            shape: ShapeBuilder::with(&shapes::Polygon {
                points,
                closed: false,
            })
            .stroke((
                render_settings.device_stroke_color_selected,
                render_settings.wire_line_width + 2.0,
            ))
            .build(),
            transform: Transform::from_translation(Vec3::new(0.0, 0.0, 0.1)),
        }
    }
}

#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
pub fn highlight_selected_devices(
    q_selected_entities: Query<
        &Viewable<DeviceViewKind>,
        (
            With<Selected>,
            Or<(Added<Selected>, Added<Viewable<DeviceViewKind>>)>,
        ),
    >,
    q_entities: Query<&Viewable<DeviceViewKind>>,
    mut q_deselected: RemovedComponents<Selected>,
    q_bounding_boxes: Query<&BoundingBox>,
    q_transforms: Query<&Transform>,
    q_selection_outlines: Query<(Entity, &ChildOf), With<DeviceSelectionOutline>>,
    mut commands: Commands,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    for viewable in q_selected_entities.iter() {
        let view_entity = viewable.view().entity();
        let bbox = q_bounding_boxes.get(view_entity).unwrap();
        let transform = q_transforms.get(view_entity).unwrap();
        commands.entity(view_entity).with_children(|cb| {
            let extents = match bbox.bounding_shape {
                BoundingShape::Aabb(aabb) => aabb.half_size() * Vec2::splat(2.0),
                _ => panic!("invalid bounding shape on device"),
            };

            cb.spawn(DeviceSelectionOutlineBundle::new(
                &render_settings,
                extents,
                *transform,
            ));
        });
    }

    for deselected_entity in q_deselected.read() {
        if let Ok(viewable) = q_entities.get(deselected_entity) {
            let view_entity = viewable.view().entity();
            let selection_outline_entity = q_selection_outlines
                .iter()
                .find(|so| so.1.parent() == view_entity)
                .unwrap()
                .0;

            commands.entity(selection_outline_entity).despawn();
        }
    }
}

//TODO: performance, and really bad implementation
#[allow(clippy::too_many_arguments)]
pub fn highlight_selected_wires(
    q_selected_wires: Query<(&WireNodes, &Viewable<WireModel>), With<Selected>>,
    q_wires: Query<&Viewable<WireModel>>,
    mut q_deselected: RemovedComponents<Selected>,
    mut q_selection_outlines: Query<(Entity, &ChildOf, &mut Shape), With<WireSelectionOutline>>,
    mut commands: Commands,
    render_settings: Res<CircuitBoardRenderingSettings>,
    q_pins: Query<(&GlobalTransform, &PinView)>,
    q_wire_joints: Query<(&ModelId, &Position), With<WireJointModel>>,
    q_parents: Query<&ChildOf>,
    q_wire_views: Query<&View<WireModel>>,
    q_children: Query<&Children>,
    model_registry: Res<ModelRegistry>,
) {
    // add outline if missing
    for (wire_nodes, viewable) in q_selected_wires.iter() {
        let view_entity = viewable.view().entity();
        let mut has_outline = false;
        find_descendant!(q_children, view_entity, q_selection_outlines, |_| {
            has_outline = true;
        });

        if !has_outline {
            let points = wire_points(wire_nodes, &q_wire_joints, &q_pins, &model_registry);
            commands.entity(view_entity).with_children(|cb| {
                cb.spawn(WireSelectionOutlineBundle::new(&render_settings, points));
            });
        }
    }

    // remove outline for deselected wires
    for deselected_entity in q_deselected.read() {
        if let Ok(viewable) = q_wires.get(deselected_entity) {
            let view_entity = viewable.view().entity();
            let selection_outline_entity = q_selection_outlines
                .iter()
                .find(|so| so.1.parent() == view_entity)
                .unwrap()
                .0;

            commands.entity(selection_outline_entity).despawn();
        }
    }

    for (selection_outline_entity, _, mut selection_outline_shape) in
        q_selection_outlines.iter_mut()
    {
        if let Some((wire_nodes, _)) = get_model!(
            q_parents,
            q_wire_views,
            q_selected_wires,
            selection_outline_entity
        ) {
            let points = wire_points(wire_nodes, &q_wire_joints, &q_pins, &model_registry);

            selection_outline_shape.path = build_path(&shapes::Polygon {
                points,
                closed: false,
            });
        }
    }
}
