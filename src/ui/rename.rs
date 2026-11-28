//! Renaming a device: a text field at the top of the screen.
//!
//! The names of switches and displays are the pin names of a custom chip made from the circuit.
//! Enter applies the name (an empty name removes it), Escape closes the field.

use bevy::{
    input_focus::{FocusCause, InputFocus},
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui_widgets::TextInput,
};

use crate::{
    assets::common_assets::CommonAssets,
    model::{
        devices::{custom_chip::DeviceName, device::DeviceModel},
        editor::{EditCommitted, Selected},
    },
    notification::Notification,
    ui::{button::text, theme::UiTheme},
};

/// Opens the rename field for the selected device, if exactly one device is selected.
#[derive(Message, Clone)]
pub struct RenameSelected;

/// The rename field, renaming `device`.
#[derive(Component)]
pub struct RenameField {
    device: Entity,
}

/// The box around the rename field.
#[derive(Component)]
pub struct RenameBox;

#[allow(clippy::type_complexity)]
pub fn open_rename_field(
    q_selected: Query<(Entity, Option<&DeviceName>), (With<Selected>, With<DeviceModel>)>,
    q_open: Query<(), With<RenameBox>>,
    common_assets: Res<CommonAssets>,
    theme: Res<UiTheme>,
    mut focus: ResMut<InputFocus>,
    mut notifications: MessageWriter<Notification>,
    mut commands: Commands,
) {
    let mut selected = q_selected.iter();
    let (Some((device, name)), None) = (selected.next(), selected.next()) else {
        notifications.write(Notification::error("Select one device to rename it"));
        return;
    };
    if !q_open.is_empty() {
        return;
    }

    let font = &common_assets.font;
    let mut field = Entity::PLACEHOLDER;
    commands
        .spawn((
            Name::new("Rename"),
            RenameBox,
            // centered at the top of the board
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-140.0)),
                width: Val::Px(280.0),
                padding: UiRect::all(Val::Px(8.0)),
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme.card_radius)),
                ..default()
            },
            BackgroundColor(theme.panel_background),
            BorderColor::all(theme.accent),
        ))
        .with_children(|rename| {
            rename.spawn(text(font, "NAME", theme.font_size, theme.header_text));
            field = rename
                .spawn((
                    RenameField { device },
                    TextInput,
                    EditableText {
                        allow_newlines: false,
                        ..EditableText::new(name.map_or("", |name| name.0.as_str()))
                    },
                    TextLayout::no_wrap(),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(theme.font_size + 2.0),
                        ..default()
                    },
                    TextColor(theme.text),
                    TextCursorStyle::default(),
                    Node {
                        flex_grow: 1.0,
                        padding: UiRect::axes(Val::Px(4.0), Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(theme.card_background),
                ))
                .id();
        });
    focus.set(field, FocusCause::Navigated);
}

/// Applies the name with Enter, closes the field with Escape.
pub fn handle_rename_keys(
    keys: Res<ButtonInput<KeyCode>>,
    q_field: Query<(&RenameField, &EditableText)>,
    q_box: Query<Entity, With<RenameBox>>,
    mut focus: ResMut<InputFocus>,
    mut edits: MessageWriter<EditCommitted>,
    mut commands: Commands,
) {
    let (apply, close) = (
        keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter),
        keys.just_pressed(KeyCode::Escape),
    );
    if !apply && !close {
        return;
    }

    if apply {
        for (field, editable) in q_field.iter() {
            let name = editable.value().to_string().trim().to_string();
            let Ok(mut device) = commands.get_entity(field.device) else {
                continue;
            };
            match name.is_empty() {
                true => device.remove::<DeviceName>(),
                false => device.insert(DeviceName(name)),
            };
            edits.write(EditCommitted);
        }
    }

    for rename_box in q_box.iter() {
        commands.entity(rename_box).despawn();
    }
    focus.clear();
}
