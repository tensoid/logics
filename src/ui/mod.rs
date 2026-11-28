//! The UI: panels on top of the board.

use bevy::prelude::*;

use crate::{assets::AppState, interaction::tool::ToolState, sets::DesignerSet};

use self::{
    chip_selector::{
        fade_card_colors, hide_delete_hint, show_delete_hint, spawn_chip_selector,
        update_card_states, DragLeftPanel,
    },
    theme::UiTheme,
};

pub mod chip_selector;
pub mod theme;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiTheme>()
            .init_resource::<DragLeftPanel>()
            .add_systems(OnEnter(AppState::Ready), spawn_chip_selector)
            .add_systems(
                Update,
                (
                    (update_card_states, fade_card_colors).chain(),
                    show_delete_hint.run_if(in_state(ToolState::Dragging)),
                )
                    .in_set(DesignerSet::SyncView),
            )
            .add_systems(OnExit(ToolState::Dragging), hide_delete_hint);
    }
}
