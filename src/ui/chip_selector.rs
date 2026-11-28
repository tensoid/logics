//! The chip selector: a panel with a card per device, grouped by category.
//! Pressing a card spawns the device and starts dragging it onto the board.

use std::time::Duration;

use bevy::{
    color::Mix,
    picking::hover::Hovered,
    prelude::*,
    text::FontSmoothing,
    ui::Pressed,
    ui_widgets::{Activate, ActivateOnPress, Button},
};

use crate::{
    assets::{common_assets::CommonAssets, designer_assets::DesignerAssets},
    interaction::{
        devices::SpawnDevice,
        pointer::{PointerHits, PointerTarget},
    },
    model::{
        devices::device::{DeviceCategory, DeviceInfo, DeviceRegistry, DeviceSymbol},
        position::Position,
    },
    ui::theme::UiTheme,
};

const PANEL_WIDTH: f32 = 220.0;
const PREVIEW_BODY_WIDTH: f32 = 30.0;
const PREVIEW_PIN_GAP: f32 = 8.0;

#[derive(Component)]
pub struct ChipSelector;

/// A card in the chip selector, storing the id of the device it spawns.
#[derive(Component)]
pub struct ChipButton(pub String);

/// The colors a card fades towards, depending on its state.
#[derive(Component)]
pub struct CardTarget {
    background: Color,
    border: Color,
}

/// Shown on top of the panel while dropping the dragged selection would delete it.
#[derive(Component)]
pub struct DeleteHint;

pub fn spawn_chip_selector(
    mut commands: Commands,
    common_assets: Res<CommonAssets>,
    designer_assets: Res<DesignerAssets>,
    device_registry: Res<DeviceRegistry>,
    theme: Res<UiTheme>,
) {
    let font = &common_assets.font;

    // all previews get the height of the largest one, so the names of all cards line up
    let preview_height = device_registry
        .devices()
        .map(preview_body_height)
        .fold(0.0, f32::max);

    let panel = commands
        .spawn((
            Name::new("Chip Selector"),
            ChipSelector,
            Node {
                width: Val::Px(PANEL_WIDTH),
                height: Val::Percent(100.0),
                justify_self: JustifySelf::End,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                row_gap: Val::Px(6.0),
                border: UiRect::left(Val::Px(2.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(theme.panel_background),
            BorderColor::all(theme.panel_border),
        ))
        .id();

    for category in DeviceCategory::ALL {
        let devices: Vec<&DeviceInfo> = device_registry
            .devices()
            .filter(|device| device.category == category)
            .collect();
        if devices.is_empty() {
            continue;
        }

        commands.spawn((header(&theme, font, category.label()), ChildOf(panel)));

        let grid = commands
            .spawn((
                Name::new(category.label()),
                Node {
                    display: Display::Grid,
                    grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(8.0),
                    margin: UiRect::bottom(Val::Px(8.0)),
                    ..default()
                },
                ChildOf(panel),
            ))
            .id();

        for device in devices {
            commands
                .spawn((card(&theme, device), ChildOf(grid)))
                .observe(on_chip_button_activate)
                .with_children(|card| {
                    preview(card, &theme, font, &designer_assets, device, preview_height);
                    card.spawn(text(font, device.id, theme.font_size, theme.text));
                });
        }
    }

    // last child, so it is drawn on top of everything else in the panel
    commands.spawn((
        Name::new("Delete Hint"),
        DeleteHint,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            // cover the whole panel, including its padding
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(theme.panel_delete_background),
        children![text(font, "Drop to delete", theme.font_size, theme.text)],
        ChildOf(panel),
    ));
}

fn text(font: &Handle<Font>, text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            font_smoothing: FontSmoothing::None,
            ..default()
        },
        TextColor(color),
        // text must not swallow the hover and press of the card it is on
        Pickable::IGNORE,
    )
}

fn header(theme: &UiTheme, font: &Handle<Font>, label: &str) -> impl Bundle {
    (
        Name::new("Header"),
        text(
            font,
            label.to_uppercase(),
            theme.header_font_size,
            theme.header_text,
        ),
        Node {
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        },
    )
}

fn card(theme: &UiTheme, device: &DeviceInfo) -> impl Bundle {
    (
        Name::new(format!("Card {}", device.id)),
        ChipButton(device.id.to_string()),
        Button,
        // spawn the device on press (not click) so it can be dragged out right away
        ActivateOnPress,
        Hovered::default(),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(4.0), Val::Px(8.0)),
            row_gap: Val::Px(6.0),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme.card_radius)),
            ..default()
        },
        BackgroundColor(theme.card_background),
        BorderColor::all(theme.card_border),
        CardTarget {
            background: theme.card_background,
            border: theme.card_border,
        },
    )
}

/// Spawns a small drawing of the device: its body with the symbol and the pins on both sides.
fn preview(
    card: &mut ChildSpawnerCommands,
    theme: &UiTheme,
    font: &Handle<Font>,
    designer_assets: &DesignerAssets,
    device: &DeviceInfo,
    height: f32,
) {
    let body_height = preview_body_height(device);

    let not_pickable = Pickable::IGNORE;
    let pin_color = theme.preview_pin;

    let pins = |count: usize| {
        (
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceEvenly,
                width: Val::Px(6.0),
                height: Val::Px(body_height),
                ..default()
            },
            not_pickable,
            Children::spawn(SpawnIter((0..count).map(move |_| {
                (
                    Node {
                        width: Val::Px(6.0),
                        height: Val::Px(2.0),
                        ..default()
                    },
                    BackgroundColor(pin_color),
                    not_pickable,
                )
            }))),
        )
    };

    card.spawn((
        Name::new("Preview"),
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            height: Val::Px(height),
            ..default()
        },
        not_pickable,
    ))
    .with_children(|preview| {
        preview.spawn(pins(device.inputs));

        preview
            .spawn((
                Node {
                    width: Val::Px(PREVIEW_BODY_WIDTH),
                    height: Val::Px(body_height),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(theme.preview_body),
                BorderColor::all(theme.preview_outline),
                not_pickable,
            ))
            .with_children(|body| match device.symbol {
                DeviceSymbol::Text(symbol) => {
                    body.spawn(text(
                        font,
                        symbol,
                        theme.symbol_font_size,
                        theme.preview_outline,
                    ));
                }
                DeviceSymbol::Power => {
                    body.spawn((
                        ImageNode {
                            image: designer_assets.binary_switch_image.clone(),
                            ..default()
                        },
                        Node {
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            ..default()
                        },
                        not_pickable,
                    ));
                }
            });

        preview.spawn(pins(device.outputs));
    });
}

fn preview_body_height(device: &DeviceInfo) -> f32 {
    let rows = device.inputs.max(device.outputs).max(1);
    rows as f32 * PREVIEW_PIN_GAP + 10.0
}

/// Spawns the device belonging to a card when it is pressed.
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

/// Picks the colors of every card depending on whether it is hovered or pressed,
/// pressed cards are also moved down a bit.
#[allow(clippy::type_complexity)]
pub fn update_card_states(
    mut q_cards: Query<
        (&Hovered, Has<Pressed>, &mut CardTarget, &mut UiTransform),
        With<ChipButton>,
    >,
    mouse: Res<ButtonInput<MouseButton>>,
    theme: Res<UiTheme>,
) {
    // a card is only pressed while the mouse button is held, even if the release
    // happened somewhere else (e.g. after dragging the new device onto the board)
    let mouse_held = mouse.pressed(MouseButton::Left);

    for (hovered, pressed, mut target, mut transform) in q_cards.iter_mut() {
        let pressed = pressed && mouse_held;
        let (background, border) = match (pressed, hovered.get()) {
            (true, _) => (theme.card_background_pressed, theme.accent),
            (false, true) => (theme.card_background_hovered, theme.accent),
            (false, false) => (theme.card_background, theme.card_border),
        };
        if target.background != background || target.border != border {
            target.background = background;
            target.border = border;
        }

        let translation = Val2::px(0.0, if pressed { 1.0 } else { 0.0 });
        if transform.translation != translation {
            transform.translation = translation;
        }
    }
}

/// Fades the card colors towards their target colors.
pub fn fade_card_colors(
    mut q_cards: Query<(&CardTarget, &mut BackgroundColor, &mut BorderColor)>,
    theme: Res<UiTheme>,
    time: Res<Time>,
) {
    let t = fade_factor(time.delta(), theme.card_fade_speed);

    for (target, mut background, mut border) in q_cards.iter_mut() {
        if background.0 != target.background {
            background.0 = fade(background.0, target.background, t);
        }
        if border.top != target.border {
            *border = BorderColor::all(fade(border.top, target.border, t));
        }
    }
}

/// Exponential smoothing that is independent of the frame rate.
fn fade_factor(delta: Duration, speed: f32) -> f32 {
    1.0 - (-speed * delta.as_secs_f32()).exp()
}

/// Moves `from` towards `to`, snapping once the difference is not visible anymore.
fn fade(from: Color, to: Color, t: f32) -> Color {
    let (from, to_linear) = (from.to_linear(), to.to_linear());
    let mixed = from.mix(&to_linear, t);
    let difference = (Vec4::from_array(mixed.to_f32_array())
        - Vec4::from_array(to_linear.to_f32_array()))
    .abs()
    .max_element();

    match difference < 0.002 {
        true => to,
        false => mixed.into(),
    }
}

/// Whether the dragged selection has been over the board during the current drag.
///
/// A device that was just picked from the selector starts its drag over the panel,
/// dropping it there only cancels the pick, so no delete hint is shown for it.
#[derive(Resource, Default)]
pub struct DragLeftPanel(bool);

/// While dragging a selection over the panel, shows that dropping it deletes it.
pub fn show_delete_hint(
    pointer: PointerHits,
    mut drag_left_panel: ResMut<DragLeftPanel>,
    mut q_hint: Query<&mut Node, With<DeleteHint>>,
) {
    let over_panel = pointer.target() == PointerTarget::Ui;
    if !over_panel {
        drag_left_panel.0 = true;
    }

    let display = match over_panel && drag_left_panel.0 {
        true => Display::Flex,
        false => Display::None,
    };

    for mut node in q_hint.iter_mut() {
        if node.display != display {
            node.display = display;
        }
    }
}

pub fn hide_delete_hint(
    mut drag_left_panel: ResMut<DragLeftPanel>,
    mut q_hint: Query<&mut Node, With<DeleteHint>>,
) {
    drag_left_panel.0 = false;

    for mut node in q_hint.iter_mut() {
        node.display = Display::None;
    }
}
