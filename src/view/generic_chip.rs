//! Generic chip view.

use bevy::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    assets::common_assets::CommonAssets,
    model::{
        devices::generic_chip::GenericChip,
        pin::{DevicePins, PinModel},
        position::Position,
        rotation::Rotation,
    },
    view::{
        device::{device_body, device_label, device_view, DeviceViewKind},
        pin::{pin_label, pin_view},
        render_settings::CircuitBoardRenderingSettings,
    },
};

/// Builds the view of a [`GenericChip`] once its [`Viewable`] is spawned:
/// a body with the chip name, input pins on the left and the output pin on the right.
#[allow(clippy::type_complexity)]
pub fn build_generic_chip_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<(
        &Viewable<DeviceViewKind>,
        &Position,
        &Rotation,
        &DevicePins,
        &GenericChip,
    )>,
    q_pins: Query<&PinModel>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins, generic_chip)) = q_models.get(event.entity)
    else {
        return;
    };

    let render_settings = render_settings.as_ref();
    let font = &common_assets.font;

    let pins = device_pins.with_models(&q_pins);
    let inputs: Vec<_> = pins.iter().filter(|(_, pin)| pin.is_input()).collect();
    let outputs: Vec<_> = pins.iter().filter(|(_, pin)| pin.is_output()).collect();
    let extents = calculate_chip_extents(render_settings, inputs.len(), outputs.len());

    commands
        .entity(viewable.view().entity())
        .insert((
            device_view(*position, *rotation, extents),
            children![
                device_body(render_settings, extents, render_settings.chip_color),
                device_label(
                    generic_chip.name.clone(),
                    font,
                    render_settings.chip_label_font_size,
                    Vec3::new(0.0, 0.0, 0.01),
                ),
            ],
        ))
        .with_children(|device| {
            let pin_radius = render_settings.chip_pin_radius;

            for (i, (pin, model)) in inputs.iter().enumerate() {
                let y = (i as f32 + 0.75) * render_settings.chip_pin_gap - extents.y / 2.0;
                device.spawn((
                    pin_view(
                        render_settings,
                        *pin,
                        pin_radius,
                        Vec3::new(-extents.x / 2.0, y, 0.01),
                    ),
                    children![pin_label(
                        render_settings,
                        model.label.clone(),
                        font,
                        Vec2::new(12.0, 0.0)
                    )],
                ));
            }

            //TODO: only works with one output chips
            if let Some((pin, model)) = outputs.first() {
                device.spawn((
                    pin_view(
                        render_settings,
                        *pin,
                        pin_radius,
                        Vec3::new(extents.x / 2.0, 0.0, 0.01),
                    ),
                    children![pin_label(
                        render_settings,
                        model.label.clone(),
                        font,
                        Vec2::new(-12.0, 0.0)
                    )],
                ));
            }
        });
}

/// Calculates the chip extents based on the amount of input/output pins.
fn calculate_chip_extents(
    render_settings: &CircuitBoardRenderingSettings,
    num_inputs: usize,
    num_outputs: usize,
) -> Vec2 {
    let max = num_inputs.max(num_outputs);

    Vec2::new(
        render_settings.chip_pin_gap * (max as f32 + 1.5),
        render_settings.chip_pin_gap * (max as f32 + 0.5),
    )
}
