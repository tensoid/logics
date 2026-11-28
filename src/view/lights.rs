//! Push button and LED views: a round button and a round light, colored by their signal.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    model::{
        devices::{
            action::DeviceAction,
            binary_io::{Led, PushButton},
            layout::{BUTTON_SIZE, LED_SIZE},
        },
        pin::{DevicePins, PinModel},
        position::Position,
        rotation::Rotation,
        signal::{Signal, SignalState},
    },
    view::{
        device::{device_body, device_view, DeviceButton, DeviceViewKind},
        pin::pin_view,
        render_settings::CircuitBoardRenderingSettings,
    },
};

/// The round part of a push button or LED, colored by the signal of the device.
#[derive(Component)]
pub struct Light;

fn light_color(
    render_settings: &CircuitBoardRenderingSettings,
    is_led: bool,
    signal: Signal,
) -> Color {
    match (is_led, signal) {
        (_, Signal::Conflict) => render_settings.signal_conflict_color,
        (true, Signal::High) => render_settings.led_on_color,
        (true, Signal::Low) => render_settings.led_off_color,
        (false, Signal::High) => render_settings.signal_high_color,
        (false, Signal::Low) => render_settings.button_color,
    }
}

fn light(color: Color, radius: f32, x: f32) -> impl Bundle {
    (
        Light,
        ShapeBuilder::with(&shapes::Circle {
            radius,
            ..default()
        })
        .fill(color)
        .stroke((Color::BLACK, 1.5))
        .build(),
        Transform::from_xyz(x, 0.0, 0.01),
    )
}

/// Builds the view of a [`PushButton`] once its [`Viewable`] is spawned.
pub fn build_push_button_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<
        (&Viewable<DeviceViewKind>, &Position, &Rotation, &DevicePins),
        With<PushButton>,
    >,
    q_pins: Query<(&PinModel, &SignalState)>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins)) = q_models.get(event.entity) else {
        return;
    };
    let Some((pin, (model, signal))) = device_pins
        .first()
        .and_then(|&pin| Some((pin, q_pins.get(pin).ok()?)))
    else {
        return;
    };
    let render_settings = render_settings.as_ref();
    let color = light_color(render_settings, false, signal.get_signal());

    commands.entity(viewable.view().entity()).insert((
        device_view(*position, *rotation, BUTTON_SIZE),
        children![
            device_body(
                render_settings,
                BUTTON_SIZE,
                render_settings.binary_io_color
            ),
            (
                light(color, 8.0, -6.0),
                DeviceButton(DeviceAction::Press),
                // sprites and shapes are only pointed at with an explicit `Pickable`
                Pickable::default(),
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

/// Builds the view of a [`Led`] once its [`Viewable`] is spawned.
pub fn build_led_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<(&Viewable<DeviceViewKind>, &Position, &Rotation, &DevicePins), With<Led>>,
    q_pins: Query<(&PinModel, &SignalState)>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, device_pins)) = q_models.get(event.entity) else {
        return;
    };
    let Some((pin, (model, signal))) = device_pins
        .first()
        .and_then(|&pin| Some((pin, q_pins.get(pin).ok()?)))
    else {
        return;
    };
    let render_settings = render_settings.as_ref();
    let color = light_color(render_settings, true, signal.get_signal());

    commands.entity(viewable.view().entity()).insert((
        device_view(*position, *rotation, LED_SIZE),
        children![
            device_body(render_settings, LED_SIZE, render_settings.led_body_color),
            light(color, 8.0, 0.0),
            pin_view(
                render_settings,
                pin,
                model,
                render_settings.device_io_pin_radius
            ),
        ],
    ));
}

/// Colors buttons and LEDs by their signal.
#[allow(clippy::type_complexity)]
pub fn update_lights(
    q_devices: Query<
        (&DevicePins, Ref<Viewable<DeviceViewKind>>, Has<Led>),
        Or<(With<Led>, With<PushButton>)>,
    >,
    q_signals: Query<Ref<SignalState>>,
    q_children: Query<&Children>,
    mut q_lights: Query<&mut Shape, With<Light>>,
    render_settings: Res<CircuitBoardRenderingSettings>,
) {
    for (pins, viewable, is_led) in q_devices.iter() {
        let Some(signal) = pins.first().and_then(|&pin| q_signals.get(pin).ok()) else {
            continue;
        };
        if !signal.is_changed() && !viewable.is_added() {
            continue;
        }
        let color = light_color(&render_settings, is_led, signal.get_signal());
        for entity in q_children.iter_descendants(viewable.view().entity()) {
            if let Ok(mut shape) = q_lights.get_mut(entity) {
                shape.fill = Some(Fill::color(color));
            }
        }
    }
}
