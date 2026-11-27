use bevy::{
    color::palettes::css::{LIME, RED},
    prelude::*,
    shape::BoundingVolume,
};

use crate::view::bounding_box::{BoundingBox, BoundingShape};

#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct BoundingBoxGizmos;

/// Highlights all bounding boxes: devices in red, wires in green.
pub fn draw_bounding_boxes(
    mut bbox_gizmos: Gizmos<BoundingBoxGizmos>,
    q_bboxes: Query<&BoundingBox>,
) {
    for bbox in q_bboxes.iter() {
        match &bbox.bounding_shape {
            BoundingShape::Aabb(aabb) => {
                bbox_gizmos.rect_2d(
                    Isometry2d::from_translation(aabb.center()),
                    aabb.half_size() * 2.0,
                    RED,
                );
            }
            BoundingShape::Wire(points) => {
                bbox_gizmos.linestrip_2d(points.iter().copied(), LIME);
            }
        }
    }
}
