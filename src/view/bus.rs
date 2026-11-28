//! Bus input, bus output and splitter views.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    assets::common_assets::CommonAssets,
    model::{
        devices::{
            action::DeviceAction,
            bus::{splitter_size, BusInput, BusOutput, Splitter, BUS_IO_SIZE},
        },
        pin::{DevicePins, PinModel},
        position::Position,
        rotation::Rotation,
        signal::{SignalState, Value},
    },
    view::{
        device::{colored_label, device_body, device_label, device_view, DeviceViewKind},
        hex::step_button_at,
        pin::pin_view,
        render_settings::CircuitBoardRenderingSettings,
    },
};

/// The value shown on a bus input or output.
#[derive(Component)]
pub struct BusValueLabel;

/// A value as hexadecimal number with as many digits as `width` bits need,
/// `X` digits where a bit is in conflict.
pub fn hex_text(value: Value, width: u8) -> String {
    let digits = (width as usize).div_ceil(4).max(1);
    (0..digits)
        .rev()
        .map(|digit| {
            let mask = 0xF << (digit * 4);
            match value.conflict & mask {
                0 => format!("{:X}", (value.bits & mask) >> (digit * 4)),
                _ => "X".to_string(),
            }
        })
        .collect()
}

/// The pin of a single pin bus device, with its width.
fn single_pin<'a>(
    device_pins: &DevicePins,
    q_pins: &'a Query<(&PinModel, &SignalState)>,
) -> Option<(Entity, &'a PinModel, &'a SignalState)> {
    let &pin = device_pins.first()?;
    let (model, state) = q_pins.get(pin).ok()?;
    Some((pin, model, state))
}

/// Builds the view of a [`BusInput`] once its [`Viewable`] is spawned:
/// its value with buttons to count up and down.
pub fn build_bus_input_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<(&Viewable<DeviceViewKind>, &Position, &Rotation, &DevicePins), With<BusInput>>,
    q_pins: Query<(&PinModel, &SignalState)>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins)) = q_models.get(event.entity) else {
        return;
    };
    let Some((pin, model, state)) = single_pin(device_pins, &q_pins) else {
        return;
    };
    let render_settings = render_settings.as_ref();

    commands.entity(viewable.view().entity()).insert((
        device_view(*position, *rotation, BUS_IO_SIZE),
        children![
            device_body(
                render_settings,
                BUS_IO_SIZE,
                render_settings.binary_io_color
            ),
            (
                BusValueLabel,
                device_label(
                    hex_text(state.get_value(), model.width),
                    &common_assets.font,
                    render_settings.bus_value_font_size,
                    Vec3::new(-8.0, 0.0, 0.01),
                ),
            ),
            step_button_at(
                render_settings,
                DeviceAction::Increment,
                Vec2::new(22.0, 8.0),
                0.6
            ),
            step_button_at(
                render_settings,
                DeviceAction::Decrement,
                Vec2::new(22.0, -8.0),
                0.6
            ),
            pin_view(
                render_settings,
                pin,
                model,
                render_settings.device_io_pin_radius
            ),
        ],
    ));
}

/// Builds the view of a [`BusOutput`] once its [`Viewable`] is spawned: its value on a screen.
pub fn build_bus_output_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<
        (&Viewable<DeviceViewKind>, &Position, &Rotation, &DevicePins),
        With<BusOutput>,
    >,
    q_pins: Query<(&PinModel, &SignalState)>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins)) = q_models.get(event.entity) else {
        return;
    };
    let Some((pin, model, state)) = single_pin(device_pins, &q_pins) else {
        return;
    };
    let render_settings = render_settings.as_ref();

    commands.entity(viewable.view().entity()).insert((
        device_view(*position, *rotation, BUS_IO_SIZE),
        children![
            device_body(
                render_settings,
                BUS_IO_SIZE,
                render_settings.binary_io_color
            ),
            (
                ShapeBuilder::with(&shapes::Rectangle {
                    extents: BUS_IO_SIZE - Vec2::new(24.0, 10.0),
                    radii: Some(BorderRadii::single(3.0)),
                    ..default()
                })
                .fill(render_settings.hex_display_background)
                .build(),
                Transform::from_xyz(6.0, 0.0, 0.01),
            ),
            (
                BusValueLabel,
                colored_label(
                    hex_text(state.get_value(), model.width),
                    &common_assets.font,
                    render_settings.bus_value_font_size,
                    Vec3::new(6.0, 0.0, 0.02),
                    render_settings.hex_segment_on_color,
                ),
            ),
            pin_view(
                render_settings,
                pin,
                model,
                render_settings.device_io_pin_radius
            ),
        ],
    ));
}

/// Builds the view of a [`Splitter`] once its [`Viewable`] is spawned:
/// a narrow bar with the bus on the left and the numbered bits on the right.
pub fn build_splitter_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<(&Viewable<DeviceViewKind>, &Position, &Rotation, &DevicePins), With<Splitter>>,
    q_pins: Query<&PinModel>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins)) = q_models.get(event.entity) else {
        return;
    };
    let pins = device_pins.with_models(&q_pins);
    let bits = pins.iter().filter(|(_, model)| model.width == 1).count();
    let size = splitter_size(bits as u8);
    let render_settings = render_settings.as_ref();

    commands
        .entity(viewable.view().entity())
        .insert((
            device_view(*position, *rotation, size),
            children![device_body(
                render_settings,
                size,
                render_settings.led_body_color
            )],
        ))
        .with_children(|device| {
            for (pin, model) in pins.iter() {
                let mut pin_view = device.spawn(pin_view(
                    render_settings,
                    *pin,
                    model,
                    render_settings.chip_pin_radius * 0.8,
                ));
                if model.width == 1 {
                    pin_view.with_child(colored_label(
                        model.label.clone(),
                        &common_assets.font,
                        render_settings.chip_pin_label_font_size,
                        Vec3::new(-10.0, 0.0, 0.2),
                        Color::WHITE,
                    ));
                }
            }
        });
}

/// Shows the values of bus inputs and outputs when they change.
#[allow(clippy::type_complexity)]
pub fn update_bus_values(
    q_devices: Query<
        (&DevicePins, Ref<Viewable<DeviceViewKind>>),
        Or<(With<BusInput>, With<BusOutput>)>,
    >,
    q_pins: Query<(&PinModel, Ref<SignalState>)>,
    q_children: Query<&Children>,
    mut q_labels: Query<&mut Text2d, With<BusValueLabel>>,
) {
    for (device_pins, viewable) in q_devices.iter() {
        let Some((model, state)) = device_pins.first().and_then(|&pin| q_pins.get(pin).ok()) else {
            continue;
        };
        if !state.is_changed() && !viewable.is_added() {
            continue;
        }
        let text = hex_text(state.get_value(), model.width);
        for entity in q_children.iter_descendants(viewable.view().entity()) {
            if let Ok(mut label) = q_labels.get_mut(entity) {
                if label.0 != text {
                    label.0 = text.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::signal::Signal;

    #[test]
    fn values_as_hex() {
        let value = Value {
            bits: 0x3F,
            conflict: 0,
        };
        assert_eq!(hex_text(value, 8), "3F");
        assert_eq!(hex_text(value, 12), "03F");
        assert_eq!(hex_text(value, 1), "F");
        let conflict = value.with_bit(5, Signal::Conflict);
        assert_eq!(hex_text(conflict, 8), "XF");
    }
}
