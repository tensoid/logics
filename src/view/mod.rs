//! The view layer: visuals for models, built and kept in sync with moonshine_view.
//!
//! Depends on the model layer. Must not depend on interaction or UI.

pub mod binary_io;
pub mod bounding_box;
pub mod bus;
pub mod clock;
pub mod device;
pub mod generic_chip;
pub mod grid;
pub mod hex;
pub mod lights;
pub mod matrix;
pub mod memory;
pub mod pin;
pub mod render_settings;
pub mod selection;
pub mod shape_path;
pub mod wire;

use bevy::prelude::*;
use moonshine_view::prelude::*;

use crate::sets::DesignerSet;
use binary_io::{build_binary_display_view, build_binary_switch_view, update_binary_value_labels};
use bounding_box::update_device_bounding_boxes;
use clock::build_clock_view;
use device::{
    rebuild_updated_chip_view, render_board_text_at_screen_size, update_device_name_labels,
    update_device_positions, update_device_rotation, DeviceViewKind,
};
use generic_chip::build_generic_chip_view;
use grid::GridPlugin;
use hex::{build_hex_display_view, build_hex_input_view, update_hex_views};
use render_settings::init_render_settings;
use selection::{update_segment_selection_outlines, update_selection_outlines};
use wire::{
    build_node_view, build_segment_view, update_node_views, update_segment_views,
    update_wire_signal_colors, NodeViewKind, SegmentViewKind,
};

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        init_render_settings(app);
        app.add_plugins(GridPlugin);
        shape_path::add_shape_systems(app);

        // building views
        app.register_viewable::<DeviceViewKind>()
            .register_viewable::<SegmentViewKind>()
            .register_viewable::<NodeViewKind>()
            .add_observer(build_binary_switch_view)
            .add_observer(build_binary_display_view)
            .add_observer(build_generic_chip_view)
            .add_observer(build_clock_view)
            .add_observer(build_hex_input_view)
            .add_observer(build_hex_display_view)
            .add_observer(lights::build_push_button_view)
            .add_observer(lights::build_led_view)
            .add_observer(bus::build_bus_input_view)
            .add_observer(bus::build_bus_output_view)
            .add_observer(bus::build_splitter_view)
            .add_observer(memory::build_memory_view)
            .add_observer(matrix::build_matrix_view)
            .add_observer(rebuild_updated_chip_view)
            .add_observer(build_segment_view)
            .add_observer(build_node_view);

        // syncing views
        app.add_systems(
            Update,
            (
                update_device_positions,
                update_device_rotation,
                update_binary_value_labels,
                update_hex_views,
                lights::update_lights,
                bus::update_bus_values,
                matrix::update_matrix_pixels,
                render_board_text_at_screen_size,
                update_device_name_labels,
                update_wire_signal_colors,
            )
                .in_set(DesignerSet::SyncView),
        )
        .add_systems(
            PostUpdate,
            (
                update_device_bounding_boxes,
                update_segment_views,
                update_node_views,
                update_selection_outlines,
                update_segment_selection_outlines,
            )
                .in_set(DesignerSet::SyncViewPostTransform),
        );
    }
}
