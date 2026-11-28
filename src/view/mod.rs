//! The view layer: visuals for models, built and kept in sync with moonshine_view.
//!
//! Depends on the model layer. Must not depend on interaction or UI.

pub mod binary_io;
pub mod bounding_box;
pub mod clock;
pub mod device;
pub mod generic_chip;
pub mod grid;
pub mod pin;
pub mod render_settings;
pub mod selection;
pub mod shape_path;
pub mod wire;

use bevy::prelude::*;
use moonshine_view::prelude::*;

use crate::{model::wire::WireModel, sets::DesignerSet};
use binary_io::{build_binary_display_view, build_binary_switch_view, update_binary_value_labels};
use bounding_box::update_device_bounding_boxes;
use clock::build_clock_view;
use device::{update_device_positions, update_device_rotation, DeviceViewKind};
use generic_chip::build_generic_chip_view;
use grid::GridPlugin;
use render_settings::init_render_settings;
use selection::{update_selection_outlines, update_wire_selection_outlines};
use wire::{build_wire_view, update_wire_bbox, update_wire_view_signal_colors, update_wire_views};

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        init_render_settings(app);
        app.add_plugins(GridPlugin);
        shape_path::add_shape_systems(app);

        // building views
        app.register_viewable::<DeviceViewKind>()
            .register_viewable::<WireModel>()
            .add_observer(build_binary_switch_view)
            .add_observer(build_binary_display_view)
            .add_observer(build_generic_chip_view)
            .add_observer(build_clock_view)
            .add_observer(build_wire_view);

        // syncing views
        app.add_systems(
            Update,
            (
                update_device_positions,
                update_device_rotation,
                update_binary_value_labels,
                update_wire_view_signal_colors,
            )
                .in_set(DesignerSet::SyncView),
        )
        .add_systems(
            PostUpdate,
            (
                update_device_bounding_boxes,
                update_wire_views,
                update_wire_bbox,
                update_selection_outlines,
                update_wire_selection_outlines,
            )
                .in_set(DesignerSet::SyncViewPostTransform),
        );
    }
}
