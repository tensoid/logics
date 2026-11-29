//! The properties of a device: its name, for bus parts its width,
//! for memories the address width and the contents, for clocks the period.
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
        devices::clock::Clock,
        devices::{
            custom_chip::DeviceName,
            device::{DeviceModel, DeviceWidth},
            memory::{
                format_contents, set_address_width, set_contents, AddressWidth, MemoryContents,
            },
            width::{has_width, set_device_width},
        },
        editor::{EditCommitted, Selected},
    },
    notification::{notify, Notification},
    simulation::clock::{clock_period, set_clock_period},
    ui::{button::text, theme::UiTheme},
};

/// Opens the properties of the selected device, if exactly one device is selected.
#[derive(Message, Clone)]
pub struct EditProperties;

/// What a field of the properties edits, in the order they are applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Property {
    Name,
    Width,
    /// The address width of a memory.
    Address,
    /// The words of a memory, as hexadecimal numbers.
    Contents,
    /// The period of a clock in ticks.
    Period,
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
    // the fields of the device: (property, label, value, grows), in rows
    let mut first_row = vec![(
        Property::Name,
        "NAME",
        name.clone().unwrap_or_default(),
        true,
    )];
    if has_width(world, device) {
        let width = world.get::<DeviceWidth>(device).map_or(1, |width| width.0);
        first_row.push((Property::Width, "WIDTH", width.to_string(), false));
    }
    if let Some(clock) = world.get::<Clock>(device) {
        first_row.push((
            Property::Period,
            "PERIOD",
            clock_period(clock).to_string(),
            false,
        ));
    }
    let mut second_row = Vec::new();
    if let (Some(address), Some(contents)) = (
        world.get::<AddressWidth>(device),
        world.get::<MemoryContents>(device),
    ) {
        let data = world.get::<DeviceWidth>(device).map_or(1, |width| width.0);
        first_row.push((Property::Address, "ADDR", address.0.to_string(), false));
        second_row.push((
            Property::Contents,
            "CONTENTS",
            format_contents(&contents.0, data),
            true,
        ));
    }
    let wide = !second_row.is_empty();

    let font = world.resource::<CommonAssets>().font.clone();
    let theme = world.resource::<UiTheme>().clone();
    let box_width = if wide { 560.0 } else { 340.0 };
    let properties_box = (
        Name::new("Properties"),
        PropertiesBox,
        TabGroup::new(0),
        // centered at the top of the board, below the simulation controls
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(64.0),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-box_width / 2.0)),
            width: Val::Px(box_width),
            padding: UiRect::all(Val::Px(8.0)),
            row_gap: Val::Px(6.0),
            flex_direction: FlexDirection::Column,
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme.card_radius)),
            ..default()
        },
        BackgroundColor(theme.panel_background),
        BorderColor::all(theme.accent),
    );

    let mut commands = world.commands();
    let mut first_field = Entity::PLACEHOLDER;
    let mut tab_index = 0;
    commands.spawn(properties_box).with_children(|properties| {
        for row in [first_row, second_row]
            .into_iter()
            .filter(|row| !row.is_empty())
        {
            properties
                .spawn(Node {
                    column_gap: Val::Px(8.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row_node| {
                    for (property, label, value, grows) in row {
                        row_node.spawn(text(&font, label, theme.font_size, theme.header_text));
                        let field = row_node
                            .spawn((
                                PropertyField { device, property },
                                field(
                                    &theme,
                                    &font,
                                    &value,
                                    if grows { 1.0 } else { 0.0 },
                                    tab_index,
                                ),
                            ))
                            .id();
                        if tab_index == 0 {
                            first_field = field;
                        }
                        tab_index += 1;
                    }
                });
        }
    });
    world.flush();
    world
        .resource_mut::<InputFocus>()
        .set(first_field, FocusCause::Navigated);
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
        // the widths first, the contents depend on them
        let mut fields = fields;
        fields.sort_by_key(|(_, property, _)| *property);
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
                Property::Address => {
                    let result = value
                        .parse::<u8>()
                        .map_err(|_| format!("{value} is no width"))
                        .and_then(|address| set_address_width(world, device, address));
                    if let Err(error) = result {
                        notify(world, Notification::error(format!("Address: {error}")));
                    }
                }
                Property::Contents => {
                    if let Err(error) = set_contents(world, device, &value) {
                        notify(world, Notification::error(format!("Contents: {error}")));
                    }
                }
                Property::Period => {
                    let result = value
                        .parse::<u32>()
                        .map_err(|_| format!("{value} is no number of ticks"))
                        .and_then(|period| set_clock_period(world, device, period));
                    if let Err(error) = result {
                        notify(world, Notification::error(format!("Period: {error}")));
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
