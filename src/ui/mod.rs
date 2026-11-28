use bevy::prelude::*;

use crate::assets::AppState;

use self::chip_selector::{chip_selector_button_hover, spawn_chip_selector};

pub mod chip_selector;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Ready), spawn_chip_selector)
            .add_systems(Update, chip_selector_button_hover);
    }
}
