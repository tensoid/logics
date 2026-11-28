//! Spawning devices and interacting with them.

use bevy::prelude::*;

use crate::{
    interaction::tool::ToolState,
    model::{
        devices::{binary_io::BinarySwitch, device::DeviceRegistry},
        editor::{Dragged, EditCommitted, Selected},
        grid::snap_to_grid,
        pin::DevicePins,
        position::Position,
        signal::{SignalState, TrackedSignal},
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
                },
            ));
            next_tool.set(ToolState::Dragging);
        }
    }
}

/// Toggles the output of a binary switch device model.
#[derive(EntityEvent, Clone, Copy)]
pub struct ToggleSwitch {
    pub entity: Entity,
}

pub fn toggle_switch(
    event: On<ToggleSwitch>,
    q_switches: Query<&DevicePins, With<BinarySwitch>>,
    mut q_signals: Query<&mut SignalState>,
    mut edits: MessageWriter<EditCommitted>,
) {
    let Some(output) = q_switches
        .get(event.entity)
        .ok()
        .and_then(|pins| pins.first().copied())
    else {
        return;
    };

    if let Ok(mut state) = q_signals.get_mut(output) {
        let current_signal = state.get_signal();
        state.set_signal_tracked(current_signal.negate());
        edits.write(EditCommitted);
    }
}
