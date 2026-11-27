//! The interaction layer: tools and commands that turn user input into model changes.
//!
//! Depends on the model and view layers.

pub mod copy_paste;
pub mod cursor;
pub mod devices;
pub mod selection;
pub mod wire;

use bevy::prelude::*;

use crate::sets::DesignerSet;
use copy_paste::CopyPastePlugin;
use cursor::{
    check_cursor_captured, highlight_hovered_pin, spawn_cursor, update_cursor, IsCursorCaptured,
};
use devices::{spawn_devices, toggle_binary_switch, SpawnDevice};
use selection::{
    delete_selected, release_drag, rotate_selected_devices, select_all, select_single,
    spawn_selection_box, start_drag, update_dragged_entities_position, update_selection_box,
    DeleteSelected, RotateSelected, SelectAll,
};
use wire::{
    cancel_wire_placement, create_wire, create_wire_joint, finish_wire_placement, on_create_wire,
    update_wire_drag_point,
};

/// Order of the tools that react to the same mouse click inside [`DesignerSet::Edit`].
///
/// The wire tool runs first, so clicking a pin starts or finishes a wire
/// instead of starting a selection.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum ToolSet {
    Wire,
    Select,
}

pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SpawnDevice>()
            .add_message::<SelectAll>()
            .add_message::<DeleteSelected>()
            .add_message::<RotateSelected>()
            .insert_resource(IsCursorCaptured(false))
            .add_plugins(CopyPastePlugin)
            .configure_sets(
                Update,
                (ToolSet::Wire, ToolSet::Select)
                    .chain()
                    .in_set(DesignerSet::Edit)
                    .run_if(resource_equals(IsCursorCaptured(false))),
            );

        // cursor
        app.add_systems(Startup, spawn_cursor)
            .add_systems(
                Update,
                (update_cursor, check_cursor_captured).in_set(DesignerSet::Input),
            )
            .add_systems(Update, highlight_hovered_pin.in_set(DesignerSet::SyncView));

        // wire tool
        app.add_observer(on_create_wire)
            .add_systems(
                Update,
                (
                    finish_wire_placement,
                    create_wire_joint,
                    update_wire_drag_point,
                    create_wire,
                )
                    .chain()
                    .in_set(ToolSet::Wire),
            )
            .add_systems(Update, cancel_wire_placement.in_set(DesignerSet::Edit));

        // selection tool
        app.add_systems(
            Update,
            (spawn_selection_box, (select_single, start_drag).chain()).in_set(ToolSet::Select),
        )
        .add_systems(
            Update,
            (
                release_drag,
                update_selection_box,
                update_dragged_entities_position,
                select_all.run_if(on_message::<SelectAll>),
                delete_selected.run_if(on_message::<DeleteSelected>),
                rotate_selected_devices.run_if(on_message::<RotateSelected>),
            )
                .in_set(DesignerSet::Edit),
        );

        // devices
        app.add_systems(
            Update,
            (
                spawn_devices.run_if(on_message::<SpawnDevice>),
                toggle_binary_switch,
            )
                .in_set(DesignerSet::Edit),
        );
    }
}
