//! Clock view.

use bevy::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    assets::common_assets::CommonAssets,
    model::{
        devices::{clock::Clock, layout::CLOCK_SIZE},
        pin::{DevicePins, PinModel},
        position::Position,
        rotation::Rotation,
    },
    view::{
        device::{device_body, device_label, device_view, DeviceViewKind},
        pin::pin_view,
        render_settings::CircuitBoardRenderingSettings,
    },
};

/// Builds the view of a [`Clock`] once its [`Viewable`] is spawned.
pub fn build_clock_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<(&Viewable<DeviceViewKind>, &Position, &Rotation, &DevicePins), With<Clock>>,
    q_pins: Query<&PinModel>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins)) = q_models.get(event.entity) else {
        return;
    };

    let Some((pin, pin_model)) = device_pins.with_models(&q_pins).first().copied() else {
        return;
    };
    let render_settings = render_settings.as_ref();
    let extents = CLOCK_SIZE;

    commands.entity(viewable.view().entity()).insert((
        device_view(*position, *rotation, extents),
        children![
            device_body(render_settings, extents, render_settings.clock_color),
            device_label(
                "C",
                &common_assets.font,
                render_settings.clock_label_font_size,
                Vec3::new(0.0, 0.0, 0.01),
            ),
            pin_view(
                render_settings,
                pin,
                pin_model,
                render_settings.clock_pin_radius
            ),
        ],
    ));
}
