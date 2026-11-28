//! Binary switch and binary display views.

use bevy::prelude::*;
use moonshine_view::prelude::*;

use crate::{
    assets::{common_assets::CommonAssets, designer_assets::DesignerAssets},
    model::{
        devices::{
            binary_io::{BinaryDisplay, BinarySwitch},
            layout::{DISPLAY_SIZE, SWITCH_SIZE},
        },
        pin::{DevicePins, PinModel},
        position::Position,
        rotation::Rotation,
        signal::{Signal, SignalState},
    },
    view::{
        device::{device_body, device_label, device_view, DeviceViewKind},
        pin::pin_view,
        render_settings::CircuitBoardRenderingSettings,
    },
};

/// The button of a binary switch, clicking it toggles the switch.
#[derive(Component)]
pub struct BinarySwitchButton;

/// The text showing the signal of a binary switch or display.
#[derive(Component)]
pub struct BinaryValueLabel;

fn switch_button(image: Handle<Image>) -> impl Bundle {
    let extents = SWITCH_SIZE;
    (
        Name::new("Button"),
        BinarySwitchButton,
        Sprite {
            custom_size: Some(Vec2::splat(extents.y * 0.85)),
            image,
            ..default()
        },
        Transform::from_xyz(-extents.x / 4.0, 0.0, 0.01),
        // sprites are only picked with an explicit `Pickable`
        Pickable::default(),
    )
}

fn value_label(
    render_settings: &CircuitBoardRenderingSettings,
    font: &Handle<Font>,
    x: f32,
) -> impl Bundle {
    (
        BinaryValueLabel,
        device_label(
            "0",
            font,
            render_settings.binary_display_font_size,
            Vec3::new(x, 0.0, 0.01),
        ),
    )
}

/// Builds the view of a [`BinarySwitch`] once its [`Viewable`] is spawned.
pub fn build_binary_switch_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<
        (&Viewable<DeviceViewKind>, &Position, &Rotation, &DevicePins),
        With<BinarySwitch>,
    >,
    q_pins: Query<&PinModel>,
    common_assets: Res<CommonAssets>,
    designer_assets: Res<DesignerAssets>,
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
    let extents = SWITCH_SIZE;

    commands.entity(viewable.view().entity()).insert((
        device_view(*position, *rotation, extents),
        children![
            switch_button(designer_assets.binary_switch_image.clone()),
            device_body(render_settings, extents, render_settings.binary_io_color),
            value_label(render_settings, &common_assets.font, extents.x / 4.0),
            pin_view(
                render_settings,
                pin,
                pin_model,
                render_settings.device_io_pin_radius,
            ),
        ],
    ));
}

/// Builds the view of a [`BinaryDisplay`] once its [`Viewable`] is spawned.
pub fn build_binary_display_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<
        (&Viewable<DeviceViewKind>, &Position, &Rotation, &DevicePins),
        With<BinaryDisplay>,
    >,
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
    let extents = DISPLAY_SIZE;

    commands.entity(viewable.view().entity()).insert((
        device_view(*position, *rotation, extents),
        children![
            device_body(render_settings, extents, render_settings.binary_io_color),
            value_label(render_settings, &common_assets.font, 0.0),
            pin_view(
                render_settings,
                pin,
                pin_model,
                render_settings.device_io_pin_radius,
            ),
        ],
    ));
}

/// Shows the signal of binary switches and displays as text.
#[allow(clippy::type_complexity)]
pub fn update_binary_value_labels(
    q_board_binary_io: Query<
        (&DevicePins, Ref<Viewable<DeviceViewKind>>),
        Or<(With<BinarySwitch>, With<BinaryDisplay>)>,
    >,
    q_signals: Query<Ref<SignalState>>,
    q_children: Query<&Children>,
    mut q_labels: Query<&mut Text2d, With<BinaryValueLabel>>,
) {
    for (device_pins, viewable) in q_board_binary_io.iter() {
        let Some(signal) = device_pins.first().and_then(|&pin| q_signals.get(pin).ok()) else {
            continue;
        };

        if !signal.is_changed() && !viewable.is_added() {
            continue;
        }

        let view = viewable.view().entity();
        let Some(label) = q_children
            .iter_descendants(view)
            .find(|&entity| q_labels.contains(entity))
        else {
            continue;
        };

        if let Ok(mut text) = q_labels.get_mut(label) {
            text.0 = match signal.get_signal() {
                Signal::High => "1".into(),
                Signal::Low => "0".into(),
                Signal::Conflict => "C".into(),
            };
        }
    }
}
