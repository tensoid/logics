use bevy::{diagnostic::FrameTimeDiagnosticsPlugin, prelude::*};

use crate::sets::DesignerSet;
use bevy_inspector_egui::{
    bevy_egui::EguiPlugin,
    quick::{ResourceInspectorPlugin, WorldInspectorPlugin},
};
use debug_mode_settings::DebugModeSettings;
use entity_ids::draw_entity_ids;

use self::{
    bounding_box_gizmos::{draw_bounding_boxes, BoundingBoxGizmos},
    debug_mode_state::{toggle_debug_mode, DebugModeState, ToggleDebugMode},
};

mod bounding_box_gizmos;
pub mod debug_mode_settings;
pub mod debug_mode_state;
mod entity_ids;

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .add_plugins(WorldInspectorPlugin::new().run_if(in_state(DebugModeState::On)))
            .add_plugins(
                ResourceInspectorPlugin::<DebugModeSettings>::new()
                    .run_if(in_state(DebugModeState::On)),
            )
            .add_plugins(FrameTimeDiagnosticsPlugin::default())
            .init_resource::<DebugModeSettings>()
            .register_type::<DebugModeSettings>()
            .add_message::<ToggleDebugMode>()
            .init_state::<DebugModeState>()
            .init_gizmo_group::<BoundingBoxGizmos>()
            .add_systems(
                Update,
                (
                    toggle_debug_mode,
                    draw_entity_ids.run_if(
                        resource_changed::<DebugModeSettings>
                            .or_else(state_changed::<DebugModeState>),
                    ),
                    draw_bounding_boxes.run_if(should_draw_bounding_boxes),
                )
                    // needs the loaded assets (font), like the rest of the designer
                    .in_set(DesignerSet::SyncView),
            );
    }
}

fn should_draw_bounding_boxes(
    debug_mode_state: Res<State<DebugModeState>>,
    debug_mode_settings: Res<DebugModeSettings>,
) -> bool {
    debug_mode_state.eq(&DebugModeState::On) && debug_mode_settings.draw_bounding_boxes
}
