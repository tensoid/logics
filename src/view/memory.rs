//! RAM and ROM views: a chip body with the kind of memory and its size, and labelled pins.

use bevy::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    assets::common_assets::CommonAssets,
    model::{
        devices::{
            device::DeviceWidth,
            memory::{ram_size, rom_size, AddressWidth, Ram, Rom},
        },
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

/// Builds the view of a [`Ram`] or [`Rom`] once its [`Viewable`] is spawned.
#[allow(clippy::type_complexity)]
pub fn build_memory_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<
        (
            &Viewable<DeviceViewKind>,
            &Position,
            &Rotation,
            &DevicePins,
            &AddressWidth,
            &DeviceWidth,
            Has<Ram>,
        ),
        Or<(With<Ram>, With<Rom>)>,
    >,
    q_pins: Query<&PinModel>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins, address, data, is_ram)) =
        q_models.get(event.entity)
    else {
        return;
    };
    let render_settings = render_settings.as_ref();
    let font = &common_assets.font;
    let (name, size) = match is_ram {
        true => ("RAM", ram_size()),
        false => ("ROM", rom_size()),
    };
    let pins = device_pins.with_models(&q_pins);

    commands
        .entity(viewable.view().entity())
        .insert((
            device_view(*position, *rotation, size),
            children![
                device_body(render_settings, size, render_settings.chip_color),
                device_label(
                    name,
                    font,
                    render_settings.chip_label_font_size,
                    Vec3::new(0.0, 6.0, 0.01),
                ),
                device_label(
                    format!("{}x{}", 1u32 << address.0, data.0),
                    font,
                    render_settings.chip_pin_label_font_size,
                    Vec3::new(0.0, -10.0, 0.01),
                ),
            ],
        ))
        .with_children(|device| {
            for (pin, model) in pins.iter() {
                let label_offset = match model.is_input() {
                    true => Vec2::new(12.0, 0.0),
                    false => Vec2::new(-12.0, 0.0),
                };
                device.spawn((
                    pin_view(
                        render_settings,
                        *pin,
                        model,
                        render_settings.chip_pin_radius,
                    ),
                    children![pin_label(
                        render_settings,
                        model.label.clone(),
                        font,
                        label_offset
                    )],
                ));
            }
        });
}
