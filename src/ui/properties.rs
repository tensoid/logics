//! The properties of a device: its name and, for bus parts, its width.
//! F2 opens them at the top of the screen for the selected device.
//!
//! The names of switches and displays are the pin names of a custom chip made from the circuit.
//! Enter applies the properties (an empty name removes it), Escape closes them.

use bevy::{
    input_focus::{
        tab_navigation::{TabGroup, TabIndex},
        FocusCause, InputFocus,
    },
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui_widgets::{SelectAllOnFocus, TextInput},
};

use crate::{
    assets::common_assets::CommonAssets,
    model::{
        devices::{
            custom_chip::DeviceName,
            device::{DeviceModel, DeviceWidth},
            width::{has_width, set_device_width},
        },
        editor::{EditCommitted, Selected},
    },
    notification::{notify, Notification},
    ui::{button::text, theme::UiTheme},
};

/// Opens the properties of the selected device, if exactly one device is selected.
#[derive(Message, Clone)]
pub struct EditProperties;

/// What a field of the properties edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Property {
    Name,
    Width,
}

/// A field of the properties of `device`.
#[derive(Component)]
pub struct PropertyField {
    device: Entity,
    property: Property,
}

/// The box around the properties.
#[derive(Component)]
pub struct PropertiesBox;

/// A text field. Fields need a [`TabIndex`] to get the keyboard focus when they are clicked,
/// Tab moves between them.
fn field(
    theme: &UiTheme,
    font: &Handle<Font>,
    value: &str,
    grow: f32,
    tab_index: i32,
) -> impl Bundle {
    (
        TextInput,
        TabIndex(tab_index),
        // typing replaces the value
        SelectAllOnFocus,
        EditableText {
            allow_newlines: false,
            ..EditableText::new(value)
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
            flex_grow: grow,
            min_width: Val::Px(36.0),
            padding: UiRect::axes(Val::Px(4.0), Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(theme.card_background),
    )
}

pub fn open_properties(world: &mut World) {
    let selected: Vec<(Entity, Option<String>)> = world
        .query_filtered::<(Entity, Option<&DeviceName>), (With<Selected>, With<DeviceModel>)>()
        .iter(world)
        .map(|(device, name)| (device, name.map(|name| name.0.clone())))
        .collect();
    let [(device, name)] = selected.as_slice() else {
        notify(world, Notification::error("Select one device to edit it"));
        return;
    };
    let device = *device;
    if world
        .query_filtered::<(), With<PropertiesBox>>()
        .iter(world)
        .next()
        .is_some()
    {
        return;
    }
    let width = has_width(world, device).then(|| {
        world
            .get::<DeviceWidth>(device)
            .map_or(1, |width| width.0)
            .to_string()
    });

    let font = world.resource::<CommonAssets>().font.clone();
    let theme = world.resource::<UiTheme>();
    let (name_label, width_label) = (
        text(&font, "NAME", theme.font_size, theme.header_text),
        text(&font, "WIDTH", theme.font_size, theme.header_text),
    );
    let name_field = (
        PropertyField {
            device,
            property: Property::Name,
        },
        field(theme, &font, name.as_deref().unwrap_or(""), 1.0, 0),
    );
    let width_field = width.as_ref().map(|width| {
        (
            PropertyField {
                device,
                property: Property::Width,
            },
            field(theme, &font, width, 0.0, 1),
        )
    });
    let properties_box = (
        Name::new("Properties"),
        PropertiesBox,
        TabGroup::new(0),
        // centered at the top of the board
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-170.0)),
            width: Val::Px(340.0),
            padding: UiRect::all(Val::Px(8.0)),
            column_gap: Val::Px(8.0),
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme.card_radius)),
            ..default()
        },
        BackgroundColor(theme.panel_background),
        BorderColor::all(theme.accent),
    );

    let mut commands = world.commands();
    let mut name_entity = Entity::PLACEHOLDER;
    commands.spawn(properties_box).with_children(|properties| {
        properties.spawn(name_label);
        name_entity = properties.spawn(name_field).id();
        if let Some(width_field) = width_field {
            properties.spawn(width_label);
            properties.spawn(width_field);
        }
    });
    world.flush();
    world
        .resource_mut::<InputFocus>()
        .set(name_entity, FocusCause::Navigated);
}

/// Applies the properties with Enter, closes them with Escape.
pub fn handle_property_keys(world: &mut World) {
    let keys = world.resource::<ButtonInput<KeyCode>>();
    let (apply, close) = (
        keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter),
        keys.just_pressed(KeyCode::Escape),
    );
    if !apply && !close {
        return;
    }

    if apply {
        let fields: Vec<(Entity, Property, String)> = world
            .query::<(&PropertyField, &EditableText)>()
            .iter(world)
            .map(|(field, editable)| {
                (
                    field.device,
                    field.property,
                    editable.value().to_string().trim().to_string(),
                )
            })
            .collect();
        for (device, property, value) in fields {
            if world.get_entity(device).is_err() {
                continue;
            }
            match property {
                Property::Name => match value.is_empty() {
                    true => {
                        world.entity_mut(device).remove::<DeviceName>();
                    }
                    false => {
                        world.entity_mut(device).insert(DeviceName(value));
                    }
                },
                Property::Width => {
                    let result = value
                        .parse::<u8>()
                        .map_err(|_| format!("{value} is no width"))
                        .and_then(|width| set_device_width(world, device, width));
                    if let Err(error) = result {
                        notify(world, Notification::error(format!("Width: {error}")));
                    }
                }
            }
        }
        world.write_message(EditCommitted);
    }

    let boxes: Vec<Entity> = world
        .query_filtered::<Entity, With<PropertiesBox>>()
        .iter(world)
        .collect();
    for properties_box in boxes {
        world.entity_mut(properties_box).despawn();
    }
    world.resource_mut::<InputFocus>().clear();
}
