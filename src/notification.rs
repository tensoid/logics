//! Messages for the user, shown by the UI for a few seconds
//! (see [`crate::ui::notifications`]).
//!
//! Any layer can write a [`Notification`], the message is registered by the model plugin
//! so it exists wherever the model does.

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationLevel {
    Info,
    Error,
}

/// A short message for the user. It is also logged.
#[derive(Message, Clone, Debug)]
pub struct Notification {
    pub text: String,
    pub level: NotificationLevel,
}

impl Notification {
    pub fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            level: NotificationLevel::Info,
        }
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            level: NotificationLevel::Error,
        }
    }
}

/// Logs the notification and shows it to the user.
pub fn notify(world: &mut World, notification: Notification) {
    match notification.level {
        NotificationLevel::Info => info!("{}", notification.text),
        NotificationLevel::Error => error!("{}", notification.text),
    }
    world.write_message(notification);
}
