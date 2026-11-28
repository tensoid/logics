//! Selection highlighting of devices and wires.
//!
//! Every selected model gets an outline as child of its view, linked with [`SelectionOutlineOf`].

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    model::{editor::Selected, wire::WireModel},
    view::{
        device::{DeviceView, DeviceViewKind},
        render_settings::CircuitBoardRenderingSettings,
        shape_path::build_path,
        wire::WireGeometry,
    },
};

/// The view a selection outline belongs to.
#[derive(Component)]
#[relationship(relationship_target = SelectionOutline)]
pub struct SelectionOutlineOf(pub Entity);

/// The selection outline of a view.
#[derive(Component)]
#[relationship_target(relationship = SelectionOutlineOf, linked_spawn)]
pub struct SelectionOutline(Entity);

/// The outline of a selected wire, it follows the points of the wire.
#[derive(Component)]
pub struct WireSelectionOutline {
    wire: Entity,
}

fn device_outline(render_settings: &CircuitBoardRenderingSettings, extents: Vec2) -> impl Bundle {
    (
        Name::new("Selection Outline"),
        ShapeBuilder::with(&shapes::Rectangle {
            extents,
            ..default()
        })
        .stroke((
            render_settings.device_stroke_color_selected,
            render_settings.device_stroke_width,
        ))
        .build(),
        Transform::from_xyz(0.0, 0.0, 1.0),
        // drawn on top, but must not hide the pins from the pointer
        Pickable::IGNORE,
    )
}

fn wire_outline(
    render_settings: &CircuitBoardRenderingSettings,
    wire: Entity,
    points: Vec<Vec2>,
) -> impl Bundle {
    (
        Name::new("Selection Outline"),
        WireSelectionOutline { wire },
        ShapeBuilder::with(&shapes::Polygon {
            points,
            closed: false,
        })
        .stroke((
            render_settings.device_stroke_color_selected,
            render_settings.wire_line_width + 2.0,
        ))
        .build(),
        Transform::from_xyz(0.0, 0.0, 0.1),
        Pickable::IGNORE,
    )
}

/// Spawns outlines for selected models and despawns the outlines of deselected models.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_selection_outlines(
    q_devices: Query<(&Viewable<DeviceViewKind>, Has<Selected>)>,
    q_wires: Query<(Entity, &Viewable<WireModel>, Has<Selected>)>,
    q_device_views: Query<&DeviceView>,
    q_outlines: Query<&SelectionOutline>,
    wire_geometry: WireGeometry,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    for (viewable, selected) in q_devices.iter() {
        let view = viewable.view().entity();
        match (selected, q_outlines.get(view)) {
            (true, Err(_)) => {
                if let Ok(device_view) = q_device_views.get(view) {
                    commands.spawn((
                        device_outline(&render_settings, device_view.extents),
                        ChildOf(view),
                        SelectionOutlineOf(view),
                    ));
                }
            }
            (false, Ok(outline)) => commands.entity(outline.0).despawn(),
            _ => {}
        }
    }

    for (wire, viewable, selected) in q_wires.iter() {
        let view = viewable.view().entity();
        match (selected, q_outlines.get(view)) {
            (true, Err(_)) => {
                let points = wire_geometry.points(wire).unwrap_or_default();
                commands.spawn((
                    wire_outline(&render_settings, wire, points),
                    ChildOf(view),
                    SelectionOutlineOf(view),
                ));
            }
            (false, Ok(outline)) => commands.entity(outline.0).despawn(),
            _ => {}
        }
    }
}

/// Moves the outlines of selected wires with the wires.
pub fn update_wire_selection_outlines(
    mut q_outlines: Query<(&WireSelectionOutline, &mut Shape)>,
    wire_geometry: WireGeometry,
) {
    for (outline, mut shape) in q_outlines.iter_mut() {
        if let Some(points) = wire_geometry.points(outline.wire) {
            shape.path = build_path(&shapes::Polygon {
                points,
                closed: false,
            });
        }
    }
}
