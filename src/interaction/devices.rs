//! Spawning devices.

use bevy::prelude::*;

use crate::{
    interaction::tool::ToolState,
    model::{
        devices::action::{DeviceAction, PerformDeviceAction},
        devices::device::DeviceRegistry,
        editor::{DragAxis, Dragged, HeldDown, Selected},
        grid::snap_to_grid,
        position::Position,
    },
};

/// Spawns a device by its id, see [`DeviceRegistry`].
#[derive(Message, Clone)]
pub struct SpawnDevice {
    pub device_id: String,
    pub position: Position,
    /// Selects the spawned device and starts dragging it.
    pub init_drag: bool,
}

pub fn spawn_devices(
    mut commands: Commands,
    mut spawn_messages: MessageReader<SpawnDevice>,
    device_registry: Res<DeviceRegistry>,
    q_selected_entities: Query<Entity, With<Selected>>,
    mut next_tool: ResMut<NextState<ToolState>>,
) {
    for spawn_message in spawn_messages.read() {
        let Some(entity) = device_registry.spawn(
            &spawn_message.device_id,
            &mut commands,
            Position(snap_to_grid(spawn_message.position.0)),
        ) else {
            warn!("Tried to spawn unknown device: {}", spawn_message.device_id);
            continue;
        };

        if spawn_message.init_drag {
            for selected_entity in q_selected_entities.iter() {
                commands.entity(selected_entity).remove::<Selected>();
            }

            commands.entity(entity).insert((
                Selected,
                Dragged {
                    cursor_offset: Position::ZERO,
                    start: None,
                    axis: DragAxis::Both,
                },
            ));
            next_tool.set(ToolState::Dragging);
        }
    }
}

/// Lets go of the push buttons held down with the mouse, wherever the mouse is released.
pub fn release_held_buttons(q_held: Query<Entity, With<HeldDown>>, mut commands: Commands) {
    for button in q_held.iter() {
        commands.trigger(PerformDeviceAction {
            entity: button,
            action: DeviceAction::Release,
        });
    }
}
