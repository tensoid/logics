//! The UI: panels on top of the board.

use bevy::prelude::*;

use crate::{assets::AppState, interaction::tool::ToolState, sets::DesignerSet};

use self::{
    button::{fade_button_colors, update_button_states},
    chip_selector::{
        disable_board_zoom_over_ui, hide_delete_hint, rebuild_chip_selector_on_change,
        show_delete_hint, spawn_chip_selector, DragLeftPanel,
    },
    simulation_controls::{spawn_simulation_controls, update_simulation_controls},
    theme::UiTheme,
};

pub mod button;
pub mod chip_selector;
pub mod notifications;
pub mod rename;
pub mod simulation_controls;
pub mod theme;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiTheme>()
            .init_resource::<notifications::PendingNotifications>()
            .add_systems(Update, notifications::collect_notifications)
            .init_resource::<DragLeftPanel>()
            .add_systems(
                OnEnter(AppState::Ready),
                (
                    spawn_chip_selector,
                    spawn_simulation_controls,
                    notifications::spawn_notification_stack,
                ),
            )
            .add_systems(
                Update,
                (
                    (update_button_states, fade_button_colors).chain(),
                    update_simulation_controls,
                    rebuild_chip_selector_on_change,
                    (
                        notifications::show_notifications,
                        notifications::expire_notifications,
                    )
                        .chain(),
                    show_delete_hint.run_if(in_state(ToolState::Dragging)),
                )
                    .in_set(DesignerSet::SyncView),
            )
            .add_systems(OnExit(ToolState::Dragging), hide_delete_hint)
            .add_message::<rename::RenameSelected>()
            .add_systems(
                Update,
                (
                    rename::open_rename_field.run_if(on_message::<rename::RenameSelected>),
                    rename::handle_rename_keys,
                )
                    .in_set(DesignerSet::Edit),
            )
            .add_systems(
                Update,
                disable_board_zoom_over_ui
                    .before(bevy_pancam::PanCamSystems)
                    .in_set(DesignerSet::Input),
            );
    }
}
