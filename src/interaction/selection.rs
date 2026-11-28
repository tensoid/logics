//! Selecting, rotating and deleting models (dragging is in [`crate::interaction::drag`]).

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;
use std::f32::consts::FRAC_PI_2;

use crate::{
    interaction::{pointer::CursorWorldPosition, tool::ToolState},
    model::{
        devices::{custom_chip::InsideChip, device::DeviceModel},
        editor::{EditCommitted, Selected},
        rotation::Rotation,
        wire::WireSegment,
    },
    view::{
        bounding_box::BoundingBox,
        device::{DeviceView, DeviceViewKind},
        render_settings::CircuitBoardRenderingSettings,
        shape_path::build_path,
        wire::{SegmentView, SegmentViewKind},
    },
};

/// The rectangle drawn while box selecting, starting at `start`.
#[derive(Component)]
pub struct SelectionBox {
    start: Vec2,
}

#[allow(clippy::type_complexity)]
pub fn select_all(
    mut commands: Commands,
    q_entities: Query<
        Entity,
        (
            Or<(With<DeviceModel>, With<WireSegment>)>,
            Without<InsideChip>,
        ),
    >,
) {
    for device in q_entities.iter() {
        commands.entity(device).insert(Selected);
    }
}

/// Selects a clicked model. With `toggle` (ctrl) the selection of the model is toggled,
/// otherwise only the clicked model stays selected, unless it was already selected.
///
/// Returns the selected models after the click.
pub fn click_select(
    commands: &mut Commands,
    q_selected: &Query<Entity, With<Selected>>,
    clicked: Entity,
    toggle: bool,
) -> Vec<Entity> {
    let mut selected: Vec<Entity> = q_selected.iter().collect();
    let is_selected = selected.contains(&clicked);

    if toggle && is_selected {
        commands.entity(clicked).remove::<Selected>();
        selected.retain(|&entity| entity != clicked);
    } else if toggle {
        commands.entity(clicked).insert(Selected);
        selected.push(clicked);
    } else if !is_selected {
        for &entity in selected.iter() {
            commands.entity(entity).remove::<Selected>();
        }
        commands.entity(clicked).insert(Selected);
        selected = vec![clicked];
    }

    selected
}

/// Spawns the selection box at the cursor.
pub fn start_box_selection(
    commands: &mut Commands,
    render_settings: &CircuitBoardRenderingSettings,
    cursor: Vec2,
) {
    commands.spawn((
        SelectionBox { start: cursor },
        ShapeBuilder::with(&shapes::Rectangle {
            extents: Vec2::ZERO,
            origin: RectangleOrigin::BottomLeft,
            ..default()
        })
        .fill(render_settings.selection_box_fill_color)
        .stroke((
            render_settings.selection_box_stroke_color,
            render_settings.selection_box_stroke_width,
        ))
        .build(),
        Transform::from_translation(cursor.extend(2.0)),
        Pickable::IGNORE,
    ));
}

/// Resizes the selection box to the cursor and selects everything inside of it.
#[allow(clippy::type_complexity)]
pub fn update_selection_box(
    cursor: Res<CursorWorldPosition>,
    mut q_selection_box: Query<(&mut Shape, &SelectionBox)>,
    q_device_views: Query<(&View<DeviceViewKind>, &BoundingBox), With<DeviceView>>,
    q_segment_views: Query<(&View<SegmentViewKind>, &BoundingBox), With<SegmentView>>,
    q_selected: Query<(), With<Selected>>,
    mut commands: Commands,
) {
    let Ok((mut shape, selection_box)) = q_selection_box.single_mut() else {
        return;
    };

    let start = selection_box.start;
    let end = cursor.0;

    let selection_rect = Aabb2d::new((start + end) / 2.0, ((end - start) / 2.0).abs());

    let models = q_device_views
        .iter()
        .map(|(view, bbox)| (view.viewable().entity(), bbox))
        .chain(
            q_segment_views
                .iter()
                .map(|(view, bbox)| (view.viewable().entity(), bbox)),
        );

    for (model, bbox) in models {
        let intersects = bbox.intersects(&selection_rect);
        let is_selected = q_selected.contains(model);

        if intersects && !is_selected {
            commands.entity(model).insert(Selected);
        } else if !intersects && is_selected {
            commands.entity(model).remove::<Selected>();
        }
    }

    shape.path = build_path(&shapes::Rectangle {
        extents: end - start,
        origin: RectangleOrigin::BottomLeft,
        ..default()
    });
}

/// Stops box selecting when the mouse button is released.
pub fn release_box_selection(
    mouse: Res<ButtonInput<MouseButton>>,
    mut next_tool: ResMut<NextState<ToolState>>,
) {
    if !mouse.pressed(MouseButton::Left) {
        next_tool.set(ToolState::Idle);
    }
}

/// Despawns the selection box when box selecting ends.
pub fn end_box_selection(
    q_selection_box: Query<Entity, With<SelectionBox>>,
    mut commands: Commands,
) {
    for entity in q_selection_box.iter() {
        commands.entity(entity).despawn();
    }
}

pub fn delete_selected(
    mut commands: Commands,
    q_selected_entities: Query<Entity, With<Selected>>,
    mut edits: MessageWriter<EditCommitted>,
) {
    if !q_selected_entities.is_empty() {
        edits.write(EditCommitted);
    }

    for selected_entity in q_selected_entities.iter() {
        // try, because pins and segments are also despawned together with their device or endpoint
        commands.entity(selected_entity).try_despawn();
    }
}

/// Rotates the selected devices by 90° clockwise.
pub fn rotate_selected_devices(
    mut q_selected_devices: Query<&mut Rotation, With<Selected>>,
    mut edits: MessageWriter<EditCommitted>,
) {
    if !q_selected_devices.is_empty() {
        edits.write(EditCommitted);
    }

    for mut rotation in q_selected_devices.iter_mut() {
        rotation.0 -= FRAC_PI_2;
        if rotation.0 < -0.01 {
            // account for floating point error
            rotation.0 = FRAC_PI_2 * 3.0;
        }
    }
}

/// Selects all devices and wires.
#[derive(Message, Clone)]
pub struct SelectAll;

/// Deletes all selected models.
#[derive(Message, Clone)]
pub struct DeleteSelected;

/// Rotates all selected devices by 90° clockwise.
#[derive(Message, Clone)]
pub struct RotateSelected;
