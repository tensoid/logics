use bevy::{asset::AssetMetaCheck, prelude::*};
use bevy_pancam::PanCamPlugin;
use bevy_prototype_lyon::prelude::*;

use logics::{
    assets::AssetsPlugin,
    camera::CameraPlugin,
    debug::DebugPlugin,
    history::HistoryPlugin,
    input::InputPlugin,
    interaction::InteractionPlugin,
    io::{chips::ChipLibraryPlugin, IoPlugin},
    model::ModelPlugin,
    sets::SetsPlugin,
    simulation::SimulationPlugin,
    ui::UIPlugin,
    view::ViewPlugin,
};

fn main() {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    canvas: Some("#logics-canvas".into()),
                    ..default()
                }),
                // closing asks about unsaved changes first, see `io::unsaved`
                close_when_requested: false,
                ..default()
            })
            .set(AssetPlugin {
                meta_check: AssetMetaCheck::Never,
                ..default()
            }),
    );

    #[cfg(debug_assertions)]
    app.add_plugins(DebugPlugin);

    app.add_plugins((PanCamPlugin, ShapePlugin))
        .add_plugins((SetsPlugin, AssetsPlugin, CameraPlugin))
        .add_plugins((
            ModelPlugin,
            SimulationPlugin,
            ViewPlugin,
            InteractionPlugin,
            IoPlugin,
            ChipLibraryPlugin,
            InputPlugin,
            UIPlugin,
            HistoryPlugin,
        ));

    app.run();
}
