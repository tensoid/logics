//! Hex input and hex display views.
//!
//! The hex input shows its digit as text, with a button above it to count up and one below
//! to count down. The hex display shows its digit on seven segments.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    assets::common_assets::CommonAssets,
    model::{
        devices::{
            action::DeviceAction,
            hex::{hex_value, HexDisplay, HexInput},
            layout::HEX_SIZE,
        },
        pin::{DevicePins, PinModel},
        position::Position,
        rotation::Rotation,
        signal::{Signal, SignalState},
    },
    view::{
        device::{device_body, device_label, device_view, DeviceButton, DeviceViewKind},
        pin::{pin_label, pin_view},
        render_settings::CircuitBoardRenderingSettings,
    },
};

/// The digit shown on a hex input.
#[derive(Component)]
pub struct HexValueLabel;

/// One of the seven segments of a hex display: `a` (top) is 0, going clockwise, `g` (middle) is 6.
#[derive(Component)]
pub struct SevenSegment(u8);

/// The lit segments (bit 0 is segment `a`) of the digits 0 to F.
const DIGIT_SEGMENTS: [u8; 16] = [
    0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F, 0x77, 0x7C, 0x39, 0x5E, 0x79, 0x71,
];
/// Only the middle segment, shown when an input is in conflict.
const CONFLICT_SEGMENTS: u8 = 0x40;

/// Size of the digit on the display and the thickness of its segments.
const DIGIT_SIZE: Vec2 = Vec2::new(28.0, 56.0);
const SEGMENT_THICKNESS: f32 = 5.0;
/// Space between segments.
const SEGMENT_GAP: f32 = 1.0;

/// The content of a hex device is next to its pins: on the left of an input, on the right of a display.
const CONTENT_X: f32 = 6.0;

/// The value of the pins of a hex device.
fn device_value(pins: &DevicePins, q_signals: &Query<Ref<SignalState>>) -> Option<u8> {
    hex_value(pins.iter().map(|pin| {
        q_signals
            .get(pin)
            .map_or(Signal::Low, |state| state.get_signal())
    }))
}

fn digit_text(value: Option<u8>) -> String {
    value.map_or("-".to_string(), |value| format!("{value:X}"))
}

/// A triangle pointing up or down, the button to count up or down.
fn step_button(
    render_settings: &CircuitBoardRenderingSettings,
    action: DeviceAction,
    y: f32,
) -> impl Bundle {
    step_button_at(render_settings, action, Vec2::new(-CONTENT_X, y), 1.0)
}

/// A step button at `at`, `scale` sizes the triangle and the area that can be clicked.
pub fn step_button_at(
    render_settings: &CircuitBoardRenderingSettings,
    action: DeviceAction,
    at: Vec2,
    scale: f32,
) -> impl Bundle {
    let direction = match action {
        DeviceAction::Decrement => -1.0,
        _ => 1.0,
    };
    let (width, height) = (20.0 * scale, 10.0 * scale);
    (
        Name::new("Step Button"),
        DeviceButton(action),
        // the whole area around the triangle can be clicked
        ShapeBuilder::with(&shapes::Rectangle {
            extents: Vec2::new(30.0, 22.0) * scale,
            ..default()
        })
        .fill(Color::NONE)
        .build(),
        Transform::from_translation(at.extend(0.01)),
        children![(
            ShapeBuilder::with(&shapes::Polygon {
                points: vec![
                    Vec2::new(-width / 2.0, -direction * height / 2.0),
                    Vec2::new(width / 2.0, -direction * height / 2.0),
                    Vec2::new(0.0, direction * height / 2.0),
                ],
                closed: true,
            })
            .fill(render_settings.hex_button_color)
            .build(),
            Pickable::IGNORE,
        )],
    )
}

/// Spawns the pins of a hex device with their labels, inside the body next to the pin.
fn spawn_pins(
    device: &mut ChildSpawnerCommands,
    render_settings: &CircuitBoardRenderingSettings,
    font: &Handle<Font>,
    pins: &[(Entity, &PinModel)],
) {
    for (pin, model) in pins {
        let label_x = match model.is_input() {
            true => 12.0,
            false => -12.0,
        };
        device.spawn((
            pin_view(
                render_settings,
                *pin,
                model,
                render_settings.device_io_pin_radius,
            ),
            children![pin_label(
                render_settings,
                model.label.clone(),
                font,
                Vec2::new(label_x, 0.0)
            )],
        ));
    }
}

/// Builds the view of a [`HexInput`] once its [`Viewable`] is spawned.
pub fn build_hex_input_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<(&Viewable<DeviceViewKind>, &Position, &Rotation, &DevicePins), With<HexInput>>,
    q_pins: Query<&PinModel>,
    q_signals: Query<Ref<SignalState>>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins)) = q_models.get(event.entity) else {
        return;
    };
    let render_settings = render_settings.as_ref();
    let font = &common_assets.font;
    let value = device_value(device_pins, &q_signals);

    commands
        .entity(viewable.view().entity())
        .insert((
            device_view(*position, *rotation, HEX_SIZE),
            children![
                device_body(render_settings, HEX_SIZE, render_settings.binary_io_color),
                (
                    HexValueLabel,
                    device_label(
                        digit_text(value),
                        font,
                        render_settings.hex_digit_font_size,
                        Vec3::new(-CONTENT_X, 0.0, 0.01),
                    ),
                ),
                step_button(render_settings, DeviceAction::Increment, 34.0),
                step_button(render_settings, DeviceAction::Decrement, -34.0),
            ],
        ))
        .with_children(|device| {
            spawn_pins(
                device,
                render_settings,
                font,
                &device_pins.with_models(&q_pins),
            );
        });
}

/// Builds the view of a [`HexDisplay`] once its [`Viewable`] is spawned.
pub fn build_hex_display_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<
        (&Viewable<DeviceViewKind>, &Position, &Rotation, &DevicePins),
        With<HexDisplay>,
    >,
    q_pins: Query<&PinModel>,
    q_signals: Query<Ref<SignalState>>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins)) = q_models.get(event.entity) else {
        return;
    };
    let render_settings = render_settings.as_ref();
    let lit = lit_segments(device_value(device_pins, &q_signals));
    let segments: Vec<_> = (0..7)
        .map(|segment| {
            (
                SevenSegment(segment),
                ShapeBuilder::with(&segment_shape(segment))
                    .fill(segment_color(render_settings, lit, segment))
                    .build(),
                Transform::from_translation(segment_position(segment).extend(0.01)),
            )
        })
        .collect();

    commands
        .entity(viewable.view().entity())
        .insert((
            device_view(*position, *rotation, HEX_SIZE),
            children![
                device_body(render_settings, HEX_SIZE, render_settings.binary_io_color),
                (
                    Name::new("Digit"),
                    ShapeBuilder::with(&shapes::Rectangle {
                        extents: DIGIT_SIZE + 16.0,
                        radii: Some(BorderRadii::single(3.0)),
                        ..default()
                    })
                    .fill(render_settings.hex_display_background)
                    .build(),
                    Transform::from_xyz(CONTENT_X, 0.0, 0.01),
                    Children::spawn(SpawnIter(segments.into_iter())),
                ),
            ],
        ))
        .with_children(|device| {
            spawn_pins(
                device,
                render_settings,
                &common_assets.font,
                &device_pins.with_models(&q_pins),
            );
        });
}

/// The lit segments for a value, `None` is a conflict.
fn lit_segments(value: Option<u8>) -> Option<u8> {
    value.map(|value| DIGIT_SEGMENTS[value as usize & 0xF])
}

fn segment_color(
    render_settings: &CircuitBoardRenderingSettings,
    lit: Option<u8>,
    segment: u8,
) -> Color {
    let (lit, on_color) = match lit {
        Some(lit) => (lit, render_settings.hex_segment_on_color),
        None => (CONFLICT_SEGMENTS, render_settings.signal_conflict_color),
    };
    match lit >> segment & 1 {
        1 => on_color,
        _ => render_settings.hex_segment_off_color,
    }
}

fn is_horizontal(segment: u8) -> bool {
    matches!(segment, 0 | 3 | 6)
}

fn segment_shape(segment: u8) -> shapes::Rectangle {
    let (w, h, t) = (DIGIT_SIZE.x, DIGIT_SIZE.y, SEGMENT_THICKNESS);
    let extents = match is_horizontal(segment) {
        true => Vec2::new(w - 2.0 * t - 2.0 * SEGMENT_GAP, t),
        false => Vec2::new(t, h / 2.0 - t - 2.0 * SEGMENT_GAP),
    };
    shapes::Rectangle {
        extents,
        radii: Some(BorderRadii::single(t / 2.0)),
        ..default()
    }
}

/// The center of a segment relative to the center of the digit.
fn segment_position(segment: u8) -> Vec2 {
    let (x, y) = (
        (DIGIT_SIZE.x - SEGMENT_THICKNESS) / 2.0,
        (DIGIT_SIZE.y - SEGMENT_THICKNESS) / 2.0,
    );
    match segment {
        0 => Vec2::new(0.0, y),
        1 => Vec2::new(x, y / 2.0),
        2 => Vec2::new(x, -y / 2.0),
        3 => Vec2::new(0.0, -y),
        4 => Vec2::new(-x, -y / 2.0),
        5 => Vec2::new(-x, y / 2.0),
        _ => Vec2::ZERO,
    }
}

/// Shows the value of hex inputs and displays when their pins change.
#[allow(clippy::type_complexity)]
pub fn update_hex_views(
    q_devices: Query<
        (&DevicePins, Ref<Viewable<DeviceViewKind>>, Has<HexDisplay>),
        Or<(With<HexInput>, With<HexDisplay>)>,
    >,
    q_signals: Query<Ref<SignalState>>,
    q_children: Query<&Children>,
    mut q_labels: Query<&mut Text2d, With<HexValueLabel>>,
    mut q_segments: Query<(&SevenSegment, &mut Shape)>,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    for (pins, viewable, is_display) in q_devices.iter() {
        let changed = pins
            .iter()
            .any(|pin| q_signals.get(pin).is_ok_and(|state| state.is_changed()));
        if !changed && !viewable.is_added() {
            continue;
        }

        let value = device_value(pins, &q_signals);
        let lit = lit_segments(value);
        for entity in q_children.iter_descendants(viewable.view().entity()) {
            if let Ok(mut label) = q_labels.get_mut(entity) {
                label.0 = digit_text(value);
            }
            if let (true, Ok((segment, mut shape))) = (is_display, q_segments.get_mut(entity)) {
                shape.fill = Some(Fill::color(segment_color(&render_settings, lit, segment.0)));
            }
        }
    }
}
