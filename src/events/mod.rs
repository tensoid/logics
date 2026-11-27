use crate::designer::position::Position;
use bevy::prelude::*;

pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DeleteEvent>()
            .add_message::<SpawnDeviceEvent>()
            .add_message::<ToggleDebugModeEvent>()
            .add_message::<CopyEvent>()
            .add_message::<PasteEvent>()
            .add_message::<RotateEvent>()
            .add_message::<SelectAllEvent>()
            .add_message::<SaveRequestEvent>()
            .add_message::<LoadRequestEvent>()
            .add_message::<NewFileEvent>();
    }
}

#[derive(Message, Clone)]
pub struct SpawnDeviceEvent {
    pub device_id: String,
    pub position: Position,
    pub init_drag: bool,
}

//TODO: prefix designer events

#[derive(Message, Clone)]
pub struct ToggleDebugModeEvent;

#[derive(Message, Clone)]
pub struct DeleteEvent;

#[derive(Message, Clone)]
pub struct RotateEvent;

#[derive(Message, Clone)]
pub struct CopyEvent;

#[derive(Message, Clone)]
pub struct PasteEvent;

#[derive(Message, Clone)]
pub struct SelectAllEvent;

#[derive(Message, Clone)]
pub struct SaveRequestEvent;

#[derive(Message, Clone)]
pub struct LoadRequestEvent;

#[derive(Message, Clone)]
pub struct NewFileEvent;
