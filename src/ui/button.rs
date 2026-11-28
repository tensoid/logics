//! Buttons in the style of the [`UiTheme`]: lighter when hovered, darker and moved down a bit
//! while pressed, with colors that fade between the states.

use std::time::Duration;

use bevy::{
    color::Mix,
    picking::hover::Hovered,
    prelude::*,
    text::FontSmoothing,
    ui::Pressed,
    ui_widgets::{Activate, Button},
};

use crate::ui::theme::UiTheme;

/// A button styled by the [`UiTheme`], stores the colors it fades towards.
#[derive(Component)]
pub struct ThemedButton {
    background: Color,
    border: Color,
}

/// The components of a themed button. The layout (`Node`) is added by the caller,
/// it should have a border to show the hover and press state.
pub fn themed_button(theme: &UiTheme) -> impl Bundle {
    (
        ThemedButton {
            background: theme.card_background,
            border: theme.card_border,
        },
        Button,
        Hovered::default(),
        BackgroundColor(theme.card_background),
        BorderColor::all(theme.card_border),
    )
}

/// Spawns a small button with a text label, that writes `message` when clicked.
/// Returns the button and its label.
pub fn text_button<M: Message + Clone>(
    parent: &mut ChildSpawnerCommands,
    theme: &UiTheme,
    font: &Handle<Font>,
    label: impl Into<String>,
    message: M,
) -> (Entity, Entity) {
    let mut button = parent.spawn((
        themed_button(theme),
        Node {
            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(theme.card_radius)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
    ));
    button.observe(move |_: On<Activate>, mut messages: MessageWriter<M>| {
        messages.write(message.clone());
    });

    let mut label_entity = Entity::PLACEHOLDER;
    button.with_children(|button| {
        label_entity = button
            .spawn(text(font, label, theme.font_size, theme.text))
            .id();
    });
    (button.id(), label_entity)
}

/// A text in the UI font. Not pickable, so it does not take the hover and press of a button.
pub fn text(font: &Handle<Font>, text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            font_smoothing: FontSmoothing::None,
            ..default()
        },
        TextColor(color),
        Pickable::IGNORE,
    )
}

/// Picks the colors of every button depending on whether it is hovered or pressed,
/// pressed buttons are also moved down a bit.
pub fn update_button_states(
    mut q_buttons: Query<(&Hovered, Has<Pressed>, &mut ThemedButton, &mut UiTransform)>,
    mouse: Res<ButtonInput<MouseButton>>,
    theme: Res<UiTheme>,
) {
    // a button is only pressed while the mouse button is held, even if the release
    // happened somewhere else (e.g. after dragging a new device onto the board)
    let mouse_held = mouse.pressed(MouseButton::Left);

    for (hovered, pressed, mut button, mut transform) in q_buttons.iter_mut() {
        let pressed = pressed && mouse_held;
        let (background, border) = match (pressed, hovered.get()) {
            (true, _) => (theme.card_background_pressed, theme.accent),
            (false, true) => (theme.card_background_hovered, theme.accent),
            (false, false) => (theme.card_background, theme.card_border),
        };
        if button.background != background || button.border != border {
            button.background = background;
            button.border = border;
        }

        let translation = Val2::px(0.0, if pressed { 1.0 } else { 0.0 });
        if transform.translation != translation {
            transform.translation = translation;
        }
    }
}

/// Fades the button colors towards the colors of their state.
pub fn fade_button_colors(
    mut q_buttons: Query<(&ThemedButton, &mut BackgroundColor, &mut BorderColor)>,
    theme: Res<UiTheme>,
    time: Res<Time>,
) {
    let t = fade_factor(time.delta(), theme.card_fade_speed);

    for (button, mut background, mut border) in q_buttons.iter_mut() {
        if background.0 != button.background {
            background.0 = fade(background.0, button.background, t);
        }
        if border.top != button.border {
            *border = BorderColor::all(fade(border.top, button.border, t));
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
