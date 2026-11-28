//! The chip selector: a panel with a card per device, grouped by category.
//! Pressing a card spawns the device and starts dragging it onto the board.
//! The cards scroll with the mouse wheel when they do not fit.

use bevy::{
    prelude::*,
    ui_widgets::{Activate, ActivateOnPress, ScrollArea},
};
use bevy_pancam::PanCam;

use crate::{
    assets::{common_assets::CommonAssets, designer_assets::DesignerAssets},
    interaction::{
        devices::SpawnDevice,
        pointer::{DeleteDropZone, PointerHits, PointerTarget},
    },
    model::{
        devices::device::{DeviceCategory, DeviceInfo, DeviceRegistry, DeviceSymbol},
        position::Position,
    },
    ui::{
        button::{text, themed_button},
        theme::UiTheme,
    },
};

const PANEL_WIDTH: f32 = 220.0;
const PREVIEW_BODY_WIDTH: f32 = 30.0;
const PREVIEW_PIN_GAP: f32 = 8.0;

#[derive(Component)]
pub struct ChipSelector;

/// A card in the chip selector, storing the id of the device it spawns.
#[derive(Component)]
pub struct ChipButton(pub String);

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

    let panel = commands
        .spawn((
            Name::new("Chip Selector"),
            ChipSelector,
            DeleteDropZone,
            Node {
                width: Val::Px(PANEL_WIDTH),
                // pinned to the right edge of the window, it is never taller than the window,
                // even if the cards are
                position_type: PositionType::Absolute,
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                border: UiRect::left(Val::Px(2.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(theme.panel_background),
            BorderColor::all(theme.panel_border),
        ))
        .id();

    // the cards scroll, the delete hint stays on top of the whole panel
    let content = commands
        .spawn((
            Name::new("Cards"),
            ScrollArea,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                // without this the area grows with the cards instead of scrolling them
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                row_gap: Val::Px(6.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ChildOf(panel),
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

        // the previews of a category get the height of its largest one,
        // so the names of the cards in a row line up
        let preview_height = devices
            .iter()
            .map(|device| preview_body_height(device))
            .fold(0.0, f32::max);

        commands.spawn((header(&theme, font, category.label()), ChildOf(content)));

        let grid = commands
            .spawn((
                Name::new(category.label()),
                Node {
                    display: Display::Grid,
                    grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(8.0),
                    margin: UiRect::bottom(Val::Px(8.0)),
                    // keep the cards at their size, the panel scrolls instead
                    flex_shrink: 0.0,
                    ..default()
                },
                ChildOf(content),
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
        themed_button(theme),
        // spawn the device on press (not click) so it can be dragged out right away
        ActivateOnPress,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(4.0), Val::Px(8.0)),
            row_gap: Val::Px(6.0),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme.card_radius)),
            ..default()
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
    let over_panel = pointer.target() == PointerTarget::DeleteZone;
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

/// Turns off zooming the board with the mouse wheel while the pointer is over the UI,
/// so scrolling the chip selector does not zoom as well. Panning keeps working.
pub fn disable_board_zoom_over_ui(
    pointer: PointerHits,
    mut q_cameras: Query<&mut PanCam>,
    // the sensitivity of the camera, while it is turned off
    mut board_sensitivity: Local<Option<f32>>,
) {
    let over_ui = matches!(
        pointer.target(),
        PointerTarget::Ui | PointerTarget::DeleteZone
    );
    for mut pan_cam in q_cameras.iter_mut() {
        match (over_ui, *board_sensitivity) {
            (true, None) => {
                *board_sensitivity = Some(pan_cam.mouse_wheel_sensitivity);
                pan_cam.mouse_wheel_sensitivity = 0.0;
            }
            (false, Some(sensitivity)) => {
                pan_cam.mouse_wheel_sensitivity = sensitivity;
                *board_sensitivity = None;
            }
            _ => {}
        }
    }
}

/// Rebuilds the chip selector when devices are added or replaced (e.g. a new custom chip).
pub fn rebuild_chip_selector_on_change(
    registry: Res<DeviceRegistry>,
    q_selector: Query<Entity, With<ChipSelector>>,
    mut first_run: Local<bool>,
    mut commands: Commands,
) {
    // the first run sees every resource as changed, the selector was just built
    if !std::mem::replace(&mut *first_run, true) {
        return;
    }
    if !registry.is_changed() || q_selector.is_empty() {
        return;
    }
    for selector in q_selector.iter() {
        commands.entity(selector).despawn();
    }
    commands.run_system_cached(spawn_chip_selector);
}
