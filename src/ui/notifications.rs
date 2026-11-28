//! Shows [`Notification`]s in the bottom left corner for a few seconds, newest at the bottom.

use bevy::prelude::*;

use crate::{
    assets::common_assets::CommonAssets,
    notification::{Notification, NotificationLevel},
    ui::{button::text, theme::UiTheme},
};

/// How long a notification is shown, in seconds.
const INFO_SECONDS: f32 = 4.0;
const ERROR_SECONDS: f32 = 8.0;
/// At most this many notifications are shown, older ones are removed.
const MAX_SHOWN: usize = 4;

/// The column the notifications are shown in.
#[derive(Component)]
pub struct NotificationStack;

/// A shown notification, removed when its time is up.
#[derive(Component)]
pub struct Toast {
    remaining: f32,
}

pub fn spawn_notification_stack(mut commands: Commands) {
    commands.spawn((
        Name::new("Notifications"),
        NotificationStack,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.0),
            bottom: Val::Px(12.0),
            max_width: Val::Px(420.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        },
        Pickable::IGNORE,
    ));
}

/// Notifications that are not shown yet, e.g. written at startup before the UI exists.
#[derive(Resource, Default)]
pub struct PendingNotifications(Vec<Notification>);

/// Keeps notifications until they can be shown, runs before the UI is ready as well.
pub fn collect_notifications(
    mut notifications: MessageReader<Notification>,
    mut pending: ResMut<PendingNotifications>,
) {
    pending.0.extend(notifications.read().cloned());
}

pub fn show_notifications(
    mut pending: ResMut<PendingNotifications>,
    stack: Single<(Entity, Option<&Children>), With<NotificationStack>>,
    common_assets: Res<CommonAssets>,
    theme: Res<UiTheme>,
    mut commands: Commands,
) {
    let (stack, shown) = *stack;
    let mut shown: Vec<Entity> = shown.into_iter().flatten().copied().collect();

    for notification in pending.0.drain(..) {
        let (border, seconds) = match notification.level {
            NotificationLevel::Info => (theme.accent, INFO_SECONDS),
            NotificationLevel::Error => (theme.error, ERROR_SECONDS),
        };
        let toast = commands
            .spawn((
                Toast { remaining: seconds },
                Node {
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                    border: UiRect::left(Val::Px(3.0)),
                    border_radius: BorderRadius::all(Val::Px(theme.card_radius)),
                    ..default()
                },
                BackgroundColor(theme.panel_background),
                BorderColor::all(border),
                Pickable::IGNORE,
                children![text(
                    &common_assets.font,
                    notification.text.clone(),
                    theme.font_size,
                    theme.text,
                )],
                ChildOf(stack),
            ))
            .id();
        shown.push(toast);
    }

    // only the newest ones
    let too_many = shown.len().saturating_sub(MAX_SHOWN);
    for &old in &shown[..too_many] {
        commands.entity(old).despawn();
    }
}

/// Removes notifications whose time is up.
pub fn expire_notifications(
    mut q_toasts: Query<(Entity, &mut Toast)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (entity, mut toast) in q_toasts.iter_mut() {
        toast.remaining -= time.delta_secs();
        if toast.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
