//! Bounding shapes of device and wire views, used for box selection.
//!
//! Hit testing of single points (clicks, hovering) is done by bevy's picking instead.

use bevy::{
    prelude::*,
    shape::{Aabb2d, IntersectsVolume},
};

use crate::view::device::DeviceView;

#[derive(Clone)]
pub enum BoundingShape {
    /// A rectangle, e.g. around the body of a device, see [`update_device_bounding_boxes`].
    Aabb(Aabb2d),
    /// The points of a wire, in world space.
    Wire(Vec<Vec2>),
}

#[derive(Component, Clone)]
pub struct BoundingBox {
    pub bounding_shape: BoundingShape,
}

impl BoundingBox {
    pub fn rect(half_size: Vec2) -> Self {
        Self {
            bounding_shape: BoundingShape::Aabb(Aabb2d::new(Vec2::ZERO, half_size)),
        }
    }

    pub fn wire() -> Self {
        Self {
            bounding_shape: BoundingShape::Wire(Vec::new()),
        }
    }

    /// Whether the shape intersects the given rectangle.
    pub fn intersects(&self, rect: &Aabb2d) -> bool {
        match &self.bounding_shape {
            BoundingShape::Aabb(aabb) => aabb.intersects(rect),
            BoundingShape::Wire(points) => points
                .windows(2)
                .any(|segment| line_intersects_rect(segment[0], segment[1], rect.min, rect.max)),
        }
    }
}

/// Fits the bounding boxes of device views around their (rotated) body.
pub fn update_device_bounding_boxes(
    mut q_device_views: Query<(&GlobalTransform, &DeviceView, &mut BoundingBox)>,
) {
    for (transform, device_view, mut bbox) in q_device_views.iter_mut() {
        let (_, rotation, translation) = transform.to_scale_rotation_translation();
        let half_size = device_view.extents / 2.0;

        // half size of the axis aligned box around the rotated rectangle
        let x_axis = (rotation * Vec3::X).truncate().abs();
        let y_axis = (rotation * Vec3::Y).truncate().abs();
        let rotated_half_size = x_axis * half_size.x + y_axis * half_size.y;

        bbox.bounding_shape =
            BoundingShape::Aabb(Aabb2d::new(translation.truncate(), rotated_half_size));
    }
}

fn line_intersects_rect(line_start: Vec2, line_end: Vec2, rect_min: Vec2, rect_max: Vec2) -> bool {
    // Define the rectangle edges as line segments
    let rect_edges = [
        (rect_min, Vec2::new(rect_max.x, rect_min.y)), // Bottom edge
        (Vec2::new(rect_max.x, rect_min.y), rect_max), // Right edge
        (rect_max, Vec2::new(rect_min.x, rect_max.y)), // Top edge
        (Vec2::new(rect_min.x, rect_max.y), rect_min), // Left edge
    ];

    // Check if the line intersects any of the rectangle's edges
    for &(edge_start, edge_end) in &rect_edges {
        if line_segment_intersection(line_start, line_end, edge_start, edge_end) {
            return true;
        }
    }

    // Check if the line segment is completely inside the rectangle
    is_point_in_rect(line_start, rect_min, rect_max)
        || is_point_in_rect(line_end, rect_min, rect_max)
}

fn line_segment_intersection(p1: Vec2, p2: Vec2, q1: Vec2, q2: Vec2) -> bool {
    fn cross(v1: Vec2, v2: Vec2) -> f32 {
        v1.x * v2.y - v1.y * v2.x
    }

    let r = p2 - p1;
    let s = q2 - q1;
    let r_cross_s = cross(r, s);
    let q_minus_p = q1 - p1;
    let t = cross(q_minus_p, s) / r_cross_s;
    let u = cross(q_minus_p, r) / r_cross_s;

    // Check if r × s is not zero (lines are not parallel or collinear)
    // and t and u are between 0 and 1 (intersects within the segments)
    r_cross_s != 0.0 && (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)
}

fn is_point_in_rect(point: Vec2, rect_min: Vec2, rect_max: Vec2) -> bool {
    point.x >= rect_min.x && point.x <= rect_max.x && point.y >= rect_min.y && point.y <= rect_max.y
}
