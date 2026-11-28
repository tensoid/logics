//! The active tool, decided by what is pressed while no other tool is active.
//!
//! Each tool is a [`ToolState`]. Tools only react to input while their state is active,
//! and clean up after themselves when their state is exited,
//! so no tool needs to know about the others.

use bevy::prelude::*;

use crate::{
    interaction::{
        pointer::{CursorWorldPosition, PointerHits, PointerTarget},
        selection::{click_select, start_box_selection, start_drag},
        wire::start_wire,
    },
    model::{
        devices::action::PerformDeviceAction, editor::Selected, grid::snap_to_grid,
        position::Position, wire::WireGraph,
    },
    view::render_settings::CircuitBoardRenderingSettings,
};

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ToolState {
    /// No tool is active, a left click decides which tool to use.
    #[default]
    Idle,
    /// A wire is being placed, see [`crate::interaction::wire`].
    PlacingWire,
    /// The selected models are being dragged, see [`crate::interaction::selection`].
    Dragging,
    /// A selection box is being drawn, see [`crate::interaction::selection`].
    BoxSelecting,
    /// Copied models are stamped, see [`crate::interaction::copy_paste`].
    Pasting,
}

/// Starts a tool depending on what is under the pointer when the left mouse button is pressed.
#[allow(clippy::too_many_arguments)]
pub fn handle_idle_press(
    pointer: PointerHits,
    cursor: Res<CursorWorldPosition>,
    keys: Res<ButtonInput<KeyCode>>,
    q_selected: Query<Entity, With<Selected>>,
    q_positions: Query<&Position>,
    wire_graph: WireGraph,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut next_tool: ResMut<NextState<ToolState>>,
    mut commands: Commands,
) {
    let ctrl = keys.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);

    match pointer.target() {
        PointerTarget::Ui | PointerTarget::DeleteZone => {}
        // wires start at pins and nodes ...
        PointerTarget::Pin(endpoint) | PointerTarget::Node(endpoint) => {
            if let Some(start) = wire_graph.position(endpoint) {
                start_wire(&mut commands, &render_settings, start);
                next_tool.set(ToolState::PlacingWire);
            }
        }
        // ... or, with shift, anywhere on a segment, which makes a junction
        PointerTarget::Segment(_) if shift => {
            start_wire(&mut commands, &render_settings, snap_to_grid(cursor.0));
            next_tool.set(ToolState::PlacingWire);
        }
        PointerTarget::DeviceButton(device, action) => {
            commands.trigger(PerformDeviceAction {
                entity: device,
                action,
            });
        }
        PointerTarget::Device(device) => {
            let selected = click_select(&mut commands, &q_selected, device, ctrl);
            start_drag(
                &mut commands,
                &selected,
                &q_positions,
                &wire_graph,
                cursor.0,
            );
            next_tool.set(ToolState::Dragging);
        }
        PointerTarget::Segment(segment) => {
            let selected = click_select(&mut commands, &q_selected, segment, ctrl);
            start_drag(
                &mut commands,
                &selected,
                &q_positions,
                &wire_graph,
                cursor.0,
            );
            next_tool.set(ToolState::Dragging);
        }
        PointerTarget::Nothing => {
            start_box_selection(&mut commands, &render_settings, cursor.0);
            next_tool.set(ToolState::BoxSelecting);
        }
    }
}
