use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;
use uuid::Uuid;

use crate::{
    assets::common_assets::CommonAssets,
    designer::{
        pin::{PinModel, PinModelCollection, PinViewBundle, PinViewCollectionBundle},
        position::Position,
        render_settings::CircuitBoardRenderingSettings,
        rotation::Rotation,
    },
};

use super::device::{Device, DeviceModelBundle, DeviceViewBundle, DeviceViewKind};

#[derive(Component, Reflect, Clone)]
#[reflect(Component)]
pub struct Clock {
    timer: Timer,
}

impl Device for Clock {
    fn create_bundle(position: Position) -> impl Bundle {
        ClockBundle::new(position, 0.2)
    }

    fn device_id() -> &'static str {
        "CLOCK"
    }
}

impl Clock {
    pub fn new(seconds: f32) -> Self {
        Self {
            timer: Timer::from_seconds(seconds, TimerMode::Repeating),
        }
    }
}

#[derive(Bundle, Clone)]
pub struct ClockBundle {
    clock: Clock,
    model_bundle: DeviceModelBundle,
    pin_model_collection: PinModelCollection,
}

impl ClockBundle {
    fn new(position: Position, timer_seconds: f32) -> Self {
        Self {
            clock: Clock::new(timer_seconds),
            model_bundle: DeviceModelBundle::new(position),
            pin_model_collection: PinModelCollection(vec![PinModel::new_output("Q".into())]),
        }
    }
}

#[derive(Component)]
pub struct ClockBody;

#[derive(Bundle)]
pub struct ClockBodyBundle {
    clock_body: ClockBody,
    shape: Shape,
}

impl ClockBodyBundle {
    fn new(render_settings: &CircuitBoardRenderingSettings) -> Self {
        Self {
            clock_body: ClockBody,
            shape: ShapeBuilder::with(&shapes::Rectangle {
                extents: render_settings.clock_extents,
                radii: Some(BorderRadii::single(render_settings.device_border_radius)),
                ..default()
            })
            .fill(render_settings.clock_color)
            .stroke((
                render_settings.device_stroke_color,
                render_settings.device_stroke_width,
            ))
            .build(),
        }
    }
}

#[derive(Component)]
pub struct ClockLabel;

#[derive(Bundle)]
pub struct ClockLabelBundle {
    clock_label: ClockLabel,
    text_2d: Text2d,
    text_font: TextFont,
    text_color: TextColor,
    text_layout: TextLayout,
    transform: Transform,
}

impl ClockLabelBundle {
    fn new(render_settings: &CircuitBoardRenderingSettings, common_assets: &CommonAssets) -> Self {
        Self {
            clock_label: ClockLabel,
            text_2d: Text2d::new("C"),
            text_color: TextColor(Color::BLACK),
            text_font: TextFont {
                font: common_assets.font.clone().into(),
                font_size: FontSize::Px(render_settings.clock_label_font_size),
                ..default()
            },
            text_layout: TextLayout::justify(Justify::Center),
            transform: Transform::from_xyz(0.0, 0.0, 0.01),
        }
    }
}

#[derive(Component)]
pub struct ClockPin;

#[derive(Bundle)]
pub struct ClockPinBundle {
    clock_pin: ClockPin,
    pin_view_bundle: PinViewBundle,
}

impl ClockPinBundle {
    fn new(render_settings: &CircuitBoardRenderingSettings, uuid: Uuid) -> Self {
        Self {
            clock_pin: ClockPin,
            pin_view_bundle: PinViewBundle::new(
                render_settings,
                uuid,
                render_settings.clock_pin_radius,
                Vec3::new(render_settings.clock_extents.x / 2.0, 0.0, 0.02),
            ),
        }
    }
}

#[derive(Component)]
struct ClockPinCollection;

#[derive(Bundle)]
struct ClockPinCollectionBundle {
    clock_pin_collection: ClockPinCollection,
    pin_collection_bundle: PinViewCollectionBundle,
}

impl ClockPinCollectionBundle {
    fn new() -> Self {
        Self {
            clock_pin_collection: ClockPinCollection,
            pin_collection_bundle: PinViewCollectionBundle::new(),
        }
    }
}

/// Builds the view of a [`Clock`] once its [`Viewable`] is spawned.
pub fn build_clock_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<
        (
            &Viewable<DeviceViewKind>,
            &Position,
            &Rotation,
            &PinModelCollection,
        ),
        With<Clock>,
    >,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, pin_model_collection)) = q_models.get(event.entity)
    else {
        return;
    };

    let render_settings = render_settings.as_ref();
    let common_assets = common_assets.as_ref();

    commands
        .entity(viewable.view().entity())
        .insert(DeviceViewBundle::new(
            *position,
            *rotation,
            render_settings.clock_extents,
        ))
        .with_children(|device| {
            device.spawn(ClockBodyBundle::new(render_settings));
            device.spawn(ClockLabelBundle::new(render_settings, common_assets));

            device
                .spawn(ClockPinCollectionBundle::new())
                .with_children(|pc| {
                    pc.spawn(ClockPinBundle::new(
                        render_settings,
                        pin_model_collection["Q"].uuid,
                    ));
                });
        });
}

pub fn tick_clocks(mut q_clocks: Query<(&mut Clock, &mut PinModelCollection)>, time: Res<Time>) {
    for (mut clock, mut pin_model_collection) in q_clocks.iter_mut() {
        clock.timer.tick(time.delta());

        if clock.timer.is_finished() {
            let current_signal = pin_model_collection["Q"].signal_state.get_signal().clone();
            pin_model_collection["Q"]
                .signal_state
                .set_signal(current_signal.negate());
        }
    }
}
