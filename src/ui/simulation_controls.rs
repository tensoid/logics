//! A bar to run, pause and step the simulation and to change its speed.

use bevy::prelude::*;

use crate::{
    assets::common_assets::CommonAssets,
    simulation::control::{
        ChangeSimulationSpeed, SimulationControl, StepSimulation, ToggleSimulation,
    },
    ui::{
        button::{text, text_button},
        theme::UiTheme,
    },
};

/// The label of the run / pause button.
#[derive(Component)]
pub struct RunLabel;

#[derive(Component)]
pub struct SpeedLabel;

#[derive(Component)]
pub struct TickLabel;

pub fn spawn_simulation_controls(
    mut commands: Commands,
    common_assets: Res<CommonAssets>,
    theme: Res<UiTheme>,
) {
    let font = &common_assets.font;

    commands
        .spawn((
            Name::new("Simulation Controls"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                top: Val::Px(12.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(theme.card_radius + 2.0)),
                ..default()
            },
            BackgroundColor(theme.panel_background),
            BorderColor::all(theme.panel_border),
        ))
        .with_children(|bar| {
            let (run_button, run_label) = text_button(bar, &theme, font, "", ToggleSimulation);
            bar.commands().entity(run_label).insert(RunLabel);
            // wide enough for "PAUSE" and "RUN", so the bar does not change its size
            bar.commands()
                .entity(run_button)
                .queue(|mut button: EntityWorldMut| {
                    if let Some(mut node) = button.get_mut::<Node>() {
                        node.min_width = Val::Px(64.0);
                    }
                });

            text_button(bar, &theme, font, "STEP", StepSimulation);
            text_button(
                bar,
                &theme,
                font,
                "-",
                ChangeSimulationSpeed { faster: false },
            );
            bar.spawn((
                SpeedLabel,
                text(font, "", theme.font_size, theme.text),
                Node {
                    min_width: Val::Px(48.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                TextLayout::justify(Justify::Center),
            ));
            text_button(
                bar,
                &theme,
                font,
                "+",
                ChangeSimulationSpeed { faster: true },
            );
            bar.spawn((
                TickLabel,
                text(font, "", theme.header_font_size, theme.header_text),
                Node {
                    min_width: Val::Px(96.0),
                    margin: UiRect::left(Val::Px(4.0)),
                    ..default()
                },
            ));
        });
}

/// Shows the state of the simulation on the control bar.
#[allow(clippy::type_complexity)]
pub fn update_simulation_controls(
    control: Res<SimulationControl>,
    theme: Res<UiTheme>,
    mut q_run: Query<(&mut Text, &mut TextColor), With<RunLabel>>,
    mut q_speed: Query<&mut Text, (With<SpeedLabel>, Without<RunLabel>)>,
    mut q_ticks: Query<&mut Text, (With<TickLabel>, Without<RunLabel>, Without<SpeedLabel>)>,
) {
    // a paused simulation invites to run it again
    let (run_text, run_color) = match control.paused {
        true => ("RUN", theme.accent),
        false => ("PAUSE", theme.text),
    };
    for (mut text, mut color) in q_run.iter_mut() {
        set_text(&mut text, run_text);
        if color.0 != run_color {
            color.0 = run_color;
        }
    }

    let speed = match control.speed().is_infinite() {
        true => "MAX".to_string(),
        false => format!("{}x", control.speed()),
    };
    for mut text in q_speed.iter_mut() {
        set_text(&mut text, &speed);
    }

    let ticks = format!("TICK {}", control.ticks);
    for mut text in q_ticks.iter_mut() {
        set_text(&mut text, &ticks);
    }
}

/// Only changes the text if it is different, to not relayout the text every frame.
fn set_text(text: &mut Mut<Text>, value: &str) {
    if text.0 != value {
        text.0 = value.to_string();
    }
}
