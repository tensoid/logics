//! The active tool, decided by what is pressed while no other tool is active.
//!
//! Each tool is a [`ToolState`]. Tools only react to input while their state is active,
//! and clean up after themselves when their state is exited,
//! so no tool needs to know about the others.

use bevy::prelude::*;

use crate::{
    interaction::{
        devices::ToggleSwitch,
        pointer::{CursorWorldPosition, PointerHits, PointerTarget},
        selection::{click_select, start_box_selection, start_drag},
        wire::start_wire,
    },
    model::{editor::Selected, position::Position},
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
}

/// Starts a tool depending on what is under the pointer when the left mouse button is pressed.
#[allow(clippy::too_many_arguments)]
pub fn handle_idle_press(
    pointer: PointerHits,
    cursor: Res<CursorWorldPosition>,
    keys: Res<ButtonInput<KeyCode>>,
    q_selected: Query<Entity, With<Selected>>,
    q_positions: Query<&Position>,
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

    match pointer.target() {
        PointerTarget::Ui | PointerTarget::DeleteZone => {}
        PointerTarget::Pin(pin) => {
            start_wire(&mut commands, pin, cursor.0);
            next_tool.set(ToolState::PlacingWire);
        }
        PointerTarget::SwitchButton(device) => {
            commands.trigger(ToggleSwitch { entity: device });
        }
        PointerTarget::Device(device) => {
            let selected = click_select(&mut commands, &q_selected, device, ctrl);
            start_drag(&mut commands, &selected, &q_positions, cursor.0);
            next_tool.set(ToolState::Dragging);
        }
        PointerTarget::Wire(wire) => {
            click_select(&mut commands, &q_selected, wire, ctrl);
        }
        PointerTarget::Nothing => {
            start_box_selection(&mut commands, &render_settings, cursor.0);
            next_tool.set(ToolState::BoxSelecting);
        }
    }
}
