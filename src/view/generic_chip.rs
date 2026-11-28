//! Generic chip view.

use bevy::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    assets::common_assets::CommonAssets,
    model::{
        chips::ChipLibrary,
        devices::{generic_chip::GenericChip, layout::chip_size},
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
/// a body with the chip name, input pins on the left and output pins on the right.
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
    chip_library: Res<ChipLibrary>,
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
    let inputs = pins.iter().filter(|(_, pin)| pin.is_input()).count();
    let outputs = pins.len() - inputs;
    let extents = chip_size(inputs, outputs);
    let show_pin_labels = chip_library
        .get(&generic_chip.name)
        .is_none_or(|chip| chip.show_pin_labels);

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
            for (pin, model) in pins.iter() {
                // labels are inside the body, next to the pin
                let label_offset = match model.is_input() {
                    true => Vec2::new(12.0, 0.0),
                    false => Vec2::new(-12.0, 0.0),
                };
                let mut pin_view = device.spawn(pin_view(
                    render_settings,
                    *pin,
                    model,
                    render_settings.chip_pin_radius,
                ));
                if show_pin_labels {
                    pin_view.with_child(pin_label(
                        render_settings,
                        model.label.clone(),
                        font,
                        label_offset,
                    ));
                }
            }
        });
}
