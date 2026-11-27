//! Spawning devices and interacting with them.

use bevy::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    get_cursor, get_cursor_mut, get_model,
    interaction::cursor::{Cursor, CursorState},
    model::{
        devices::{binary_io::BinarySwitch, device::DeviceRegistry},
        editor::{Dragged, Selected},
        pin::DevicePins,
        position::Position,
        signal::{SignalState, TrackedSignal},
    },
    view::{binary_io::BinarySwitchButton, bounding_box::BoundingBox, device::DeviceViewKind},
};

pub fn toggle_binary_switch(
    input: Res<ButtonInput<MouseButton>>,
    q_input_switches: Query<(Entity, &BoundingBox), With<BinarySwitchButton>>,
    q_cursor: Query<&Transform, With<Cursor>>,
    q_parents: Query<&ChildOf>,
    q_board_entities: Query<&View<DeviceViewKind>>,
    q_binary_switch_model: Query<&DevicePins, With<BinarySwitch>>,
    mut q_signals: Query<&mut SignalState>,
) {
    let cursor_transform = get_cursor!(q_cursor);

    if input.just_pressed(MouseButton::Left) {
        for (switch_entity, bbox) in q_input_switches.iter() {
            if !bbox.point_in_bbox(cursor_transform.translation.truncate()) {
                continue;
            }

            let Some(device_pins) = get_model!(
                q_parents,
                q_board_entities,
                q_binary_switch_model,
                switch_entity
            ) else {
                return;
            };

            if let Some(mut state) = device_pins
                .first()
                .and_then(|&pin| q_signals.get_mut(pin).ok())
            {
                let current_signal = state.get_signal();
                state.set_signal_tracked(current_signal.negate());
            }

            break;
        }
    }
}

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
    mut q_cursor: Query<&mut Cursor>,
) {
    for spawn_message in spawn_messages.read() {
        let Some(entity) = device_registry.spawn(
            &spawn_message.device_id,
            &mut commands,
            spawn_message.position,
        ) else {
            warn!("Tried to spawn unknown device: {}", spawn_message.device_id);
            continue;
        };

        if spawn_message.init_drag {
            let mut cursor = get_cursor_mut!(q_cursor);

            for selected_entity in q_selected_entities.iter() {
                commands.entity(selected_entity).remove::<Selected>();
            }

            cursor.state = CursorState::Dragging;
            commands.entity(entity).insert((
                Selected,
                Dragged {
                    cursor_offset: Position::ZERO,
                },
            ));
        }
    }
}
