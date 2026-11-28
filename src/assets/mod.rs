//! Asset loading. The designer starts once all assets are loaded, see [`AppState`].

use bevy::prelude::*;
use bevy_asset_loader::loading_state::{
    config::ConfigureLoadingState, LoadingState, LoadingStateAppExt,
};
use common_assets::CommonAssets;
use designer_assets::DesignerAssets;

pub mod common_assets;
pub mod designer_assets;

/// Whether the app is still loading its assets.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    /// Loading all asset collections.
    #[default]
    Loading,
    /// All assets are loaded, the designer is running.
    Ready,
}

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>().add_loading_state(
            LoadingState::new(AppState::Loading)
                .continue_to_state(AppState::Ready)
                .load_collection::<CommonAssets>()
                .load_collection::<DesignerAssets>(),
        );
    }
}
