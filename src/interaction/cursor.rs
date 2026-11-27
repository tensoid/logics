use bevy::{prelude::*, window::PrimaryWindow};
use bevy_prototype_lyon::prelude::*;

use crate::{
    get_cursor, get_cursor_mut,
    model::devices::generic_chip::GenericChip,
    view::{
        binary_io::{BinaryDisplayPin, BinarySwitchPin},
        bounding_box::BoundingBox,
        generic_chip::{GenericChipInputPin, GenericChipOutputPin},
        render_settings::CircuitBoardRenderingSettings,
    },
};

#[derive(PartialEq, Default)]
pub enum CursorState {
    #[default]
    Idle,
    Dragging,
    /// The wire entity that is being placed, see [`WireDragPoint`](crate::model::editor::WireDragPoint).
    DraggingWire(Entity),
    Selecting,
}

#[derive(Component, Default)]
pub struct Cursor {
    pub state: CursorState,
    pub just_finished_wire: bool,
}

#[derive(Bundle, Default)]
pub struct CursorBundle {
    cursor: Cursor,
    transform: Transform,
    visibility: Visibility,
}

pub fn screen_to_world_space(
    camera: &Camera,
    camera_transform: &GlobalTransform,
    position: Vec2,
) -> Vec2 {
    camera
        .viewport_to_world(camera_transform, position)
        .map(|ray| ray.origin.truncate())
        .unwrap()
}

pub fn spawn_cursor(mut commands: Commands) {
    commands.spawn(CursorBundle::default());
}

pub fn update_cursor(
    q_window: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<(&Camera, &GlobalTransform), Without<GenericChip>>,
    mut q_cursor: Query<(&mut Transform, &mut Cursor)>,
) {
    let (mut cursor_transform, mut cursor) = get_cursor_mut!(q_cursor);

    // update cursor transform
    if let Ok(window) = q_window.single() {
        if q_camera.iter().count() > 1 {
            panic!("More than one camera in the scene.");
        }
        for (camera, camera_transform) in q_camera.iter() {
            if let Some(cursor_screen_pos) = window.cursor_position() {
                cursor_transform.translation =
                    screen_to_world_space(camera, camera_transform, cursor_screen_pos).extend(0.0);
            }
        }
    }

    // clear flags
    cursor.just_finished_wire = false;
}

#[allow(clippy::type_complexity)]
pub fn highlight_hovered_pin(
    q_cursor: Query<&Transform, With<Cursor>>,
    mut q_pins: Query<
        (&BoundingBox, &mut Shape),
        Or<(
            With<GenericChipInputPin>,
            With<GenericChipOutputPin>,
            With<BinarySwitchPin>,
            With<BinaryDisplayPin>,
        )>,
    >,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    let cursor_position = get_cursor!(q_cursor).translation.truncate();

    for (bbox, mut shape) in q_pins.iter_mut() {
        let color = if bbox.point_in_bbox(cursor_position) {
            render_settings.hovered_pin_color
        } else {
            render_settings.pin_color
        };

        // only touch the shape when the color actually changes to avoid re-tessellating every frame
        if shape.fill.map(|fill| fill.color) != Some(color) {
            shape.fill = Some(Fill::color(color));
        }
    }
}

#[derive(Resource, PartialEq, Eq)]
pub struct IsCursorCaptured(pub bool);

// #[derive(Component)]
// pub struct NoCursorCapture;

pub fn check_cursor_captured(
    q_window: Query<&Window, With<PrimaryWindow>>,
    mut is_cursor_captured: ResMut<IsCursorCaptured>,
    node_query: Query<
        (&ComputedNode, &UiGlobalTransform, &InheritedVisibility), /* , Without<NoCursorCapture>*/
    >,
) {
    let Ok(window) = q_window.single() else {
        return;
    };

    // UI node sizes and transforms are in physical pixels
    is_cursor_captured.0 = window
        .physical_cursor_position()
        .map(|cursor_position| {
            node_query
                .iter()
                .filter(|(_, _, visibility)| visibility.get())
                .any(|(node, transform, _)| node.contains_point(*transform, cursor_position))
        })
        .unwrap_or(false);
}
