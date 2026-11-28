//! What the mouse pointer is pointing at.
//!
//! Hit testing is done by bevy's picking backends (mesh, sprite and UI picking).
//! [`PointerHits`] translates the hovered view entity into the model it belongs to.

use bevy::{
    ecs::system::SystemParam,
    picking::{
        events::{PointerOut, PointerOver},
        hover::HoverMap,
        pointer::PointerId,
    },
    prelude::*,
    window::PrimaryWindow,
};
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    model::{
        devices::action::DeviceAction,
        wire::{WireNode, WireSegment},
    },
    view::{
        device::{DeviceButton, DeviceViewKind},
        pin::PinView,
        render_settings::CircuitBoardRenderingSettings,
    },
};

/// The position of the mouse cursor in world space.
/// Keeps the last position when the cursor leaves the window.
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct CursorWorldPosition(pub Vec2);

pub fn update_cursor_world_position(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut cursor_position: ResMut<CursorWorldPosition>,
) {
    let (camera, camera_transform) = *camera;

    if let Some(position) = window
        .cursor_position()
        .and_then(|position| camera.viewport_to_world_2d(camera_transform, position).ok())
    {
        cursor_position.0 = position;
    }
}

/// Marks a UI element (e.g. the chip selector) as zone where dragged models
/// are deleted when they are dropped onto it.
#[derive(Component, Default)]
pub struct DeleteDropZone;

/// The model the pointer is pointing at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerTarget {
    /// Nothing, only the empty board.
    Nothing,
    /// A UI element, the board is covered.
    Ui,
    /// A UI element inside a [`DeleteDropZone`], dropping dragged models here deletes them.
    DeleteZone,
    /// A pin model.
    Pin(Entity),
    /// A button on a device model, see [`DeviceButton`].
    DeviceButton(Entity, DeviceAction),
    /// A device model.
    Device(Entity),
    /// A wire segment.
    Segment(Entity),
    /// A wire node (bend, junction or loose end).
    Node(Entity),
}

/// Finds the [`PointerTarget`] of the mouse pointer.
#[derive(SystemParam)]
pub struct PointerHits<'w, 's> {
    hover_map: Res<'w, HoverMap>,
    parents: Query<'w, 's, &'static ChildOf>,
    ui_nodes: Query<'w, 's, (), With<Node>>,
    delete_zones: Query<'w, 's, (), With<DeleteDropZone>>,
    pin_views: Query<'w, 's, &'static PinView>,
    device_buttons: Query<'w, 's, &'static DeviceButton>,
    device_views: Query<'w, 's, &'static View<DeviceViewKind>>,
    segment_views: Query<'w, 's, &'static View<WireSegment>>,
    node_views: Query<'w, 's, &'static View<WireNode>>,
}

impl PointerHits<'_, '_> {
    pub fn target(&self) -> PointerTarget {
        // the hovered entity closest to the camera
        let Some(hovered) = self.hover_map.get(&PointerId::Mouse).and_then(|hits| {
            hits.iter()
                .min_by(|(_, a), (_, b)| a.depth.total_cmp(&b.depth))
                .map(|(entity, _)| *entity)
        }) else {
            return PointerTarget::Nothing;
        };

        // the hovered entity is usually a part of a view (e.g. the body of a chip),
        // so walk up the hierarchy until something is found
        let mut button = None;
        for entity in std::iter::once(hovered).chain(self.parents.iter_ancestors(hovered)) {
            if self.ui_nodes.contains(entity) {
                let in_delete_zone = std::iter::once(entity)
                    .chain(self.parents.iter_ancestors(entity))
                    .any(|ancestor| self.delete_zones.contains(ancestor));
                return match in_delete_zone {
                    true => PointerTarget::DeleteZone,
                    false => PointerTarget::Ui,
                };
            }
            if let Ok(pin_view) = self.pin_views.get(entity) {
                return PointerTarget::Pin(pin_view.0);
            }
            if let Ok(device_button) = self.device_buttons.get(entity) {
                button = button.or(Some(device_button.0));
            }
            if let Ok(view) = self.device_views.get(entity) {
                let device = view.viewable().entity();
                return match button {
                    Some(action) => PointerTarget::DeviceButton(device, action),
                    None => PointerTarget::Device(device),
                };
            }
            if let Ok(view) = self.node_views.get(entity) {
                return PointerTarget::Node(view.viewable().entity());
            }
            if let Ok(view) = self.segment_views.get(entity) {
                return PointerTarget::Segment(view.viewable().entity());
            }
        }

        PointerTarget::Nothing
    }
}

/// Highlights a pin while the pointer is over it.
pub fn highlight_hovered_pin(
    event: On<PointerOver>,
    mut q_pins: Query<&mut Shape, With<PinView>>,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    if let Ok(mut shape) = q_pins.get_mut(event.entity) {
        shape.fill = Some(Fill::color(render_settings.hovered_pin_color));
    }
}

/// Removes the highlight of a pin when the pointer leaves it.
pub fn unhighlight_hovered_pin(
    event: On<PointerOut>,
    mut q_pins: Query<&mut Shape, With<PinView>>,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    if let Ok(mut shape) = q_pins.get_mut(event.entity) {
        shape.fill = Some(Fill::color(render_settings.pin_color));
    }
}
