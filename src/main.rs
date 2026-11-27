use bevy::{asset::AssetMetaCheck, prelude::*};
use bevy_pancam::PanCamPlugin;
use bevy_prototype_lyon::prelude::*;

mod assets;
mod camera;
mod debug;
mod input;
mod interaction;
mod io;
mod macros;
mod model;
mod sets;
mod simulation;
mod ui;
mod view;

// Layers, each one may only depend on the layers above it:
// model -> simulation -> view -> interaction -> ui / io / input / debug
use camera::CameraPlugin;
use debug::DebugPlugin;
use input::InputPlugin;
use interaction::InteractionPlugin;
use io::IoPlugin;
use model::ModelPlugin;
use sets::SetsPlugin;
use simulation::SimulationPlugin;
use ui::UIPlugin;
use view::ViewPlugin;

fn main() {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    canvas: Some("#logics-canvas".into()),
                    ..default()
                }),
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
        .add_plugins((SetsPlugin, assets::AssetPlugin, CameraPlugin))
        .add_plugins((
            ModelPlugin,
            SimulationPlugin,
            ViewPlugin,
            InteractionPlugin,
            IoPlugin,
            InputPlugin,
            UIPlugin,
        ));

    app.run();
}
