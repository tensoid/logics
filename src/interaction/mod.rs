//! The interaction layer: tools and commands that turn user input into model changes.
//!
//! Depends on the model and view layers.
//!
//! What is under the mouse pointer is decided by bevy's picking (see [`pointer`]).
//! Mouse interaction is split into tools, one [`ToolState`] each (see [`tool`]).

pub mod copy_paste;
pub mod devices;
pub mod drag;
pub mod pointer;
pub mod selection;
pub mod tool;
pub mod wire;

use bevy::{
    input::common_conditions::{input_just_pressed, input_just_released},
    picking::mesh_picking::MeshPickingPlugin,
    prelude::*,
};

use crate::sets::DesignerSet;
use copy_paste::CopyPastePlugin;
use devices::{release_held_buttons, spawn_devices, SpawnDevice};
use drag::{drag, end_drag, release_drag};
use pointer::{
    highlight_hovered_pin, unhighlight_hovered_pin, update_cursor_world_position,
    CursorWorldPosition,
};
use selection::{
    delete_selected, end_box_selection, release_box_selection, rotate_selected_devices, select_all,
    update_selection_box, DeleteSelected, RotateSelected, SelectAll,
};
use tool::{handle_idle_press, ToolState};
use wire::{
    cancel_wire_placement, end_wire_placement, finish_wire_here, handle_placing_wire_press,
    remove_last_bend, update_wire_placement,
};

pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((MeshPickingPlugin, CopyPastePlugin))
            // sprites (e.g. the switch button) are clickable on their whole rectangle,
            // not only on their opaque pixels
            .insert_resource(SpritePickingSettings {
                picking_mode: SpritePickingMode::BoundingBox,
                ..default()
            })
            .init_state::<ToolState>()
            .init_resource::<CursorWorldPosition>()
            .add_message::<SpawnDevice>()
            .add_message::<SelectAll>()
            .add_message::<DeleteSelected>()
            .add_message::<RotateSelected>();

        let left_click = input_just_pressed(MouseButton::Left);

        // pointer
        app.add_observer(highlight_hovered_pin)
            .add_observer(unhighlight_hovered_pin)
            .add_systems(
                Update,
                update_cursor_world_position.in_set(DesignerSet::Input),
            );

        // idle: a click decides which tool to use
        app.add_systems(
            Update,
            handle_idle_press
                .run_if(in_state(ToolState::Idle).and_then(left_click.clone()))
                .in_set(DesignerSet::Edit),
        );

        // wire tool
        app.add_systems(
            Update,
            (
                update_wire_placement,
                handle_placing_wire_press.run_if(left_click.clone()),
                finish_wire_here.run_if(input_just_pressed(MouseButton::Right)),
                remove_last_bend.run_if(input_just_pressed(KeyCode::Backspace)),
                cancel_wire_placement.run_if(input_just_pressed(KeyCode::Escape)),
            )
                .chain()
                .run_if(in_state(ToolState::PlacingWire))
                .in_set(DesignerSet::Edit),
        )
        .add_systems(OnExit(ToolState::PlacingWire), end_wire_placement);

        // drag tool
        app.add_systems(
            Update,
            (drag, release_drag)
                .chain()
                .run_if(in_state(ToolState::Dragging))
                .in_set(DesignerSet::Edit),
        )
        .add_systems(OnExit(ToolState::Dragging), end_drag);

        // box selection tool
        app.add_systems(
            Update,
            (update_selection_box, release_box_selection)
                .chain()
                .run_if(in_state(ToolState::BoxSelecting))
                .in_set(DesignerSet::Edit),
        )
        .add_systems(OnExit(ToolState::BoxSelecting), end_box_selection);

        // commands
        app.add_systems(
            Update,
            (
                spawn_devices.run_if(on_message::<SpawnDevice>),
                release_held_buttons.run_if(input_just_released(MouseButton::Left)),
                // only while no tool is active, an active tool works with the selection
                (
                    select_all.run_if(on_message::<SelectAll>),
                    delete_selected.run_if(on_message::<DeleteSelected>),
                    rotate_selected_devices.run_if(on_message::<RotateSelected>),
                )
                    .run_if(in_state(ToolState::Idle)),
            )
                .in_set(DesignerSet::Edit),
        );
    }
}
