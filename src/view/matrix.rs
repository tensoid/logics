//! Matrix view: a dark panel with a square of pixels, lit by the words of the matrix memory.

use bevy::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    assets::common_assets::CommonAssets,
    model::{
        devices::{
            device::DeviceWidth,
            memory::{matrix_side, matrix_size, AddressWidth, Matrix, MemoryContents},
        },
        pin::{DevicePins, PinModel},
        position::Position,
        rotation::Rotation,
    },
    view::{
        device::{device_body, device_view, DeviceViewKind},
        pin::{pin_label, pin_view},
        render_settings::CircuitBoardRenderingSettings,
    },
};

/// The pixel with this address of a matrix.
#[derive(Component)]
pub struct MatrixPixel(usize);

/// The width and center of the square of pixels, right of the pin labels.
const PIXELS_WIDTH: f32 = 192.0;
const PIXELS_CENTER: Vec2 = Vec2::new(20.0, 0.0);

/// The color of a pixel with the value `word`, of a matrix with `data` bits.
fn pixel_color(render_settings: &CircuitBoardRenderingSettings, word: u64, data: u8) -> Color {
    let largest = ((1u64 << data.min(63)) - 1).max(1);
    // every pixel that is not off can be seen
    let brightness = match word.min(largest) {
        0 => 0.0,
        word => 0.25 + 0.75 * word as f32 / largest as f32,
    };
    render_settings
        .hex_segment_off_color
        .mix(&render_settings.hex_segment_on_color, brightness)
}

/// Builds the view of a [`Matrix`] once its [`Viewable`] is spawned.
#[allow(clippy::type_complexity)]
pub fn build_matrix_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<
        (
            &Viewable<DeviceViewKind>,
            &Position,
            &Rotation,
            &DevicePins,
            &AddressWidth,
            &DeviceWidth,
            &MemoryContents,
        ),
        With<Matrix>,
    >,
    q_pins: Query<&PinModel>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins, address, data, contents)) =
        q_models.get(event.entity)
    else {
        return;
    };
    let render_settings = render_settings.as_ref();
    let font = &common_assets.font;
    let size = matrix_size();
    let side = matrix_side(address.0);
    let pitch = PIXELS_WIDTH / side as f32;
    let pins = device_pins.with_models(&q_pins);

    commands
        .entity(viewable.view().entity())
        .insert((
            device_view(*position, *rotation, size),
            children![
                device_body(render_settings, size, render_settings.binary_io_color),
                (
                    Sprite {
                        color: Color::BLACK,
                        custom_size: Some(Vec2::splat(PIXELS_WIDTH + 4.0)),
                        ..default()
                    },
                    Transform::from_translation(PIXELS_CENTER.extend(0.01)),
                ),
            ],
        ))
        .with_children(|device| {
            let top_left = PIXELS_CENTER + Vec2::new(-PIXELS_WIDTH, PIXELS_WIDTH) / 2.0;
            for index in 0..side * side {
                let (x, y) = (index % side, index / side);
                let center = top_left + Vec2::new(x as f32 + 0.5, -(y as f32 + 0.5)) * pitch;
                let word = contents.0.get(index).copied().unwrap_or(0);
                device.spawn((
                    MatrixPixel(index),
                    Sprite {
                        color: pixel_color(render_settings, word, data.0),
                        custom_size: Some(Vec2::splat(pitch * 0.85)),
                        ..default()
                    },
                    Transform::from_translation(center.extend(0.02)),
                ));
            }
            for (pin, model) in pins.iter() {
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
                        Vec2::new(20.0, 0.0)
                    )],
                ));
            }
        });
}

/// Colors the pixels of every matrix whose memory changed.
#[allow(clippy::type_complexity)]
pub fn update_matrix_pixels(
    q_matrices: Query<
        (&Viewable<DeviceViewKind>, &MemoryContents, &DeviceWidth),
        (With<Matrix>, Changed<MemoryContents>),
    >,
    q_children: Query<&Children>,
    mut q_pixels: Query<(&MatrixPixel, &mut Sprite)>,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    for (viewable, contents, data) in q_matrices.iter() {
        let Ok(children) = q_children.get(viewable.view().entity()) else {
            continue;
        };
        for &child in children {
            if let Ok((pixel, mut sprite)) = q_pixels.get_mut(child) {
                let word = contents.0.get(pixel.0).copied().unwrap_or(0);
                sprite.color = pixel_color(&render_settings, word, data.0);
            }
        }
    }
}
