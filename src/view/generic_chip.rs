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
                let offset = input_pin_offset(render_settings, extents, i, inputs.len());
                device.spawn((
                    pin_view(render_settings, *pin, pin_radius, offset.extend(0.01)),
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
                        output_pin_offset(extents).extend(0.01),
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
///
/// The pins end up on grid points: the pins on the sides are at half of the width,
/// which is a whole pin gap, and the input pins are spaced one pin gap apart around the middle.
fn calculate_chip_extents(
    render_settings: &CircuitBoardRenderingSettings,
    num_inputs: usize,
    num_outputs: usize,
) -> Vec2 {
    let max = num_inputs.max(num_outputs);

    Vec2::new(
        render_settings.chip_pin_gap * (max as f32 + 1.0),
        render_settings.chip_pin_gap * (max as f32 + 0.5),
    )
}

/// The position of an input pin relative to the chip center: on the left side,
/// centered around the middle and one pin gap (two grid steps) apart,
/// so the pins are on grid points for any number of inputs.
fn input_pin_offset(
    render_settings: &CircuitBoardRenderingSettings,
    extents: Vec2,
    index: usize,
    count: usize,
) -> Vec2 {
    let first_y = -(count as f32 - 1.0) / 2.0 * render_settings.chip_pin_gap;
    Vec2::new(
        -extents.x / 2.0,
        first_y + index as f32 * render_settings.chip_pin_gap,
    )
}

/// The position of the output pin relative to the chip center: in the middle of the right side.
fn output_pin_offset(extents: Vec2) -> Vec2 {
    Vec2::new(extents.x / 2.0, 0.0)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use super::*;
    use crate::model::grid::{snap_to_grid, GRID_SIZE};

    fn assert_on_grid_in_every_rotation(offset: Vec2) {
        for quarter_turns in 0..4 {
            let rotated = Vec2::from_angle(quarter_turns as f32 * FRAC_PI_2).rotate(offset);
            assert!(
                rotated.distance(snap_to_grid(rotated)) < 1e-3,
                "pin offset {offset} is not on the grid after {quarter_turns} quarter turns",
            );
        }
    }

    #[test]
    fn chip_pins_are_on_the_grid() {
        let render_settings = CircuitBoardRenderingSettings::default();
        for inputs in 1..=8 {
            let extents = calculate_chip_extents(&render_settings, inputs, 1);
            for index in 0..inputs {
                assert_on_grid_in_every_rotation(input_pin_offset(
                    &render_settings,
                    extents,
                    index,
                    inputs,
                ));
            }
            assert_on_grid_in_every_rotation(output_pin_offset(extents));
        }
    }

    #[test]
    fn input_pins_are_one_pin_gap_apart() {
        let render_settings = CircuitBoardRenderingSettings::default();
        let extents = calculate_chip_extents(&render_settings, 3, 1);
        let offsets: Vec<_> = (0..3)
            .map(|i| input_pin_offset(&render_settings, extents, i, 3))
            .collect();
        assert_eq!(offsets[1].y, 0.0);
        assert_eq!(offsets[1].y - offsets[0].y, 2.0 * GRID_SIZE);
        assert_eq!(offsets[2].y - offsets[1].y, 2.0 * GRID_SIZE);
    }

    #[test]
    fn io_device_pins_are_on_the_grid() {
        let render_settings = CircuitBoardRenderingSettings::default();
        for extents in [
            render_settings.binary_switch_extents,
            render_settings.binary_display_extents,
            render_settings.clock_extents,
        ] {
            // the pins of these devices are in the middle of the left or right side
            assert_on_grid_in_every_rotation(Vec2::new(extents.x / 2.0, 0.0));
            assert_on_grid_in_every_rotation(Vec2::new(-extents.x / 2.0, 0.0));
        }
    }
}
