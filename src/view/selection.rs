//! Selection highlighting of devices and wire segments.
//!
//! Every selected model gets an outline as child of its view, linked with [`SelectionOutlineOf`].

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    model::{
        editor::Selected,
        wire::{WireGraph, WireSegment},
    },
    view::{
        device::{DeviceView, DeviceViewKind},
        render_settings::CircuitBoardRenderingSettings,
        shape_path::build_path,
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

/// The outline of a selected segment, it follows the endpoints of the segment.
#[derive(Component)]
pub struct SegmentSelectionOutline {
    segment: Entity,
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

fn segment_outline(
    render_settings: &CircuitBoardRenderingSettings,
    segment: Entity,
    points: [Vec2; 2],
) -> impl Bundle {
    (
        Name::new("Selection Outline"),
        SegmentSelectionOutline { segment },
        ShapeBuilder::with(&shapes::Line(points[0], points[1]))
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
    q_segments: Query<(Entity, &Viewable<WireSegment>, Has<Selected>)>,
    q_device_views: Query<&DeviceView>,
    q_outlines: Query<&SelectionOutline>,
    wire_graph: WireGraph,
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

    for (segment, viewable, selected) in q_segments.iter() {
        let view = viewable.view().entity();
        match (selected, q_outlines.get(view)) {
            (true, Err(_)) => {
                let points = wire_graph.points(segment).unwrap_or_default();
                commands.spawn((
                    segment_outline(&render_settings, segment, points),
                    ChildOf(view),
                    SelectionOutlineOf(view),
                ));
            }
            (false, Ok(outline)) => commands.entity(outline.0).despawn(),
            _ => {}
        }
    }
}

/// Moves the outlines of selected segments with the segments.
pub fn update_segment_selection_outlines(
    mut q_outlines: Query<(&SegmentSelectionOutline, &mut Shape)>,
    wire_graph: WireGraph,
) {
    for (outline, mut shape) in q_outlines.iter_mut() {
        if let Some(points) = wire_graph.points(outline.segment) {
            shape.path = build_path(&shapes::Line(points[0], points[1]));
        }
    }
}
