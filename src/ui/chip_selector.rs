use bevy::{
    color::palettes::css::GRAY,
    picking::hover::Hovered,
    prelude::*,
    text::FontSmoothing,
    ui_widgets::{Activate, ActivateOnPress, Button},
};

use crate::{
    assets::common_assets::CommonAssets,
    interaction::devices::SpawnDevice,
    model::{devices::device::DeviceRegistry, position::Position},
};

#[derive(Component)]
pub struct ChipSelector;

/// A button in the chip selector, storing the device id it spawns.
#[derive(Component)]
pub struct ChipButton(pub String);

pub fn spawn_chip_selector(
    mut commands: Commands,
    common_assets: Res<CommonAssets>,
    device_registry: Res<DeviceRegistry>,
) {
    commands
        .spawn((
            ChipSelector,
            Node {
                width: Val::Vw(20.0),
                height: Val::Vh(100.0),
                justify_self: JustifySelf::End,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                border: UiRect::left(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(Color::BLACK),
        ))
        .with_children(|cs| {
            for device_id in device_registry.ids() {
                cs.spawn((
                    ChipButton(device_id.to_string()),
                    Button,
                    // spawn the device on press (not click) so it can be dragged out right away
                    ActivateOnPress,
                    Hovered::default(),
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::WHITE),
                ))
                .observe(on_chip_button_activate)
                .with_children(|b| {
                    b.spawn((
                        Text::new(device_id),
                        TextFont {
                            font: common_assets.font.clone().into(),
                            font_size: FontSize::Px(20.0),
                            font_smoothing: FontSmoothing::None,
                            ..default()
                        },
                        TextColor(Color::BLACK),
                    ));
                });
            }
        });
}

/// Spawns the device belonging to a chip button when it is pressed.
fn on_chip_button_activate(
    event: On<Activate>,
    q_buttons: Query<&ChipButton>,
    mut spawn_ev_writer: MessageWriter<SpawnDevice>,
) {
    let Ok(chip_button) = q_buttons.get(event.entity) else {
        return;
    };

    spawn_ev_writer.write(SpawnDevice {
        device_id: chip_button.0.clone(),
        position: Position::ZERO,
        init_drag: true,
    });
}

/// Highlights chip buttons while hovered.
#[allow(clippy::type_complexity)]
pub fn chip_selector_button_hover(
    mut q_buttons: Query<(&Hovered, &mut BackgroundColor), (Changed<Hovered>, With<ChipButton>)>,
) {
    for (hovered, mut background_color) in q_buttons.iter_mut() {
        background_color.0 = match hovered.get() {
            true => GRAY.into(),
            false => Color::WHITE,
        };
    }
}
