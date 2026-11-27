//! Binary switch and binary display views.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;
use uuid::Uuid;

use crate::{
    assets::{common_assets::CommonAssets, designer_assets::DesignerAssets},
    find_descendant,
    model::{
        devices::binary_io::{BinaryDisplay, BinarySwitch},
        pin::PinModelCollection,
        position::Position,
        rotation::Rotation,
        signal::Signal,
    },
    view::{
        bounding_box::BoundingBox,
        device::{DeviceViewBundle, DeviceViewKind},
        pin::{PinViewBundle, PinViewCollectionBundle},
        render_settings::CircuitBoardRenderingSettings,
    },
};

#[derive(Component)]
pub struct BinarySwitchButton;

#[derive(Bundle)]
pub struct BinarySwitchButtonBundle {
    binary_switch_switch: BinarySwitchButton,
    sprite: Sprite,
    bounding_box: BoundingBox,
    transform: Transform,
}

impl BinarySwitchButtonBundle {
    fn new(render_settings: &CircuitBoardRenderingSettings, texture: Handle<Image>) -> Self {
        Self {
            binary_switch_switch: BinarySwitchButton,
            sprite: Sprite {
                custom_size: Some(
                    render_settings.binary_switch_extents / Vec2::new(2.0, 1.0) * 0.8,
                ),
                image: texture,
                ..default()
            },
            transform: Transform::from_xyz(
                -render_settings.binary_switch_extents.x / 4.0,
                0.0,
                0.01,
            ),
            bounding_box: BoundingBox::rect_new(
                render_settings.binary_switch_extents / Vec2::new(4.0, 2.0),
                false,
            ),
        }
    }
}

#[derive(Component)]
pub struct BinarySwitchBody;

#[derive(Bundle)]
pub struct BinarySwitchBodyBundle {
    binary_switch_body: BinarySwitchBody,
    shape: Shape,
}

impl BinarySwitchBodyBundle {
    fn new(render_settings: &CircuitBoardRenderingSettings) -> Self {
        Self {
            binary_switch_body: BinarySwitchBody,
            shape: ShapeBuilder::with(&shapes::Rectangle {
                extents: render_settings.binary_switch_extents,
                radii: Some(BorderRadii::single(render_settings.device_border_radius)),
                ..default()
            })
            .fill(render_settings.binary_io_color)
            .stroke((
                render_settings.device_stroke_color,
                render_settings.device_stroke_width,
            ))
            .build(),
        }
    }
}

#[derive(Component)]
pub struct BinarySwitchPin;

#[derive(Bundle)]
pub struct BinarySwitchPinBundle {
    binary_switch_pin: BinarySwitchPin,
    pin_view_bundle: PinViewBundle,
}

impl BinarySwitchPinBundle {
    fn new(render_settings: &CircuitBoardRenderingSettings, uuid: Uuid) -> Self {
        Self {
            binary_switch_pin: BinarySwitchPin,
            pin_view_bundle: PinViewBundle::new(
                render_settings,
                uuid,
                render_settings.device_io_pin_radius,
                Vec3::new(render_settings.binary_switch_extents.x / 2.0, 0.0, 0.02),
            ),
        }
    }
}

#[derive(Component)]
struct BinarySwitchPinCollection;

#[derive(Bundle)]
struct BinarySwitchPinCollectionBundle {
    binary_switch_pin_collection: BinarySwitchPinCollection,
    pin_collection_bundle: PinViewCollectionBundle,
}

impl BinarySwitchPinCollectionBundle {
    fn new() -> Self {
        Self {
            binary_switch_pin_collection: BinarySwitchPinCollection,
            pin_collection_bundle: PinViewCollectionBundle::new(),
        }
    }
}

#[derive(Component)]
pub struct BinaryDisplayBody;

#[derive(Bundle)]
pub struct BinaryDisplayBodyBundle {
    binary_display_body: BinaryDisplayBody,
    shape: Shape,
}

impl BinaryDisplayBodyBundle {
    fn new(render_settings: &CircuitBoardRenderingSettings) -> Self {
        Self {
            binary_display_body: BinaryDisplayBody,
            shape: ShapeBuilder::with(&shapes::Rectangle {
                extents: render_settings.binary_display_extents,
                radii: Some(BorderRadii::single(render_settings.device_border_radius)),
                ..default()
            })
            .fill(render_settings.binary_io_color)
            .stroke((
                render_settings.device_stroke_color,
                render_settings.device_stroke_width,
            ))
            .build(),
        }
    }
}

#[derive(Component)]
pub struct BinaryDisplayPin;

#[derive(Bundle)]
pub struct BinaryDisplayPinBundle {
    binary_display_pin: BinaryDisplayPin,
    pin_view_bundle: PinViewBundle,
}

impl BinaryDisplayPinBundle {
    fn new(render_settings: &CircuitBoardRenderingSettings, uuid: Uuid) -> Self {
        Self {
            binary_display_pin: BinaryDisplayPin,
            pin_view_bundle: PinViewBundle::new(
                render_settings,
                uuid,
                render_settings.device_io_pin_radius,
                Vec3::new(-render_settings.binary_display_extents.x / 2.0, 0.0, 0.02),
            ),
        }
    }
}

#[derive(Component)]
struct BinaryDisplayPinCollection;

#[derive(Bundle)]
struct BinaryDisplayPinCollectionBundle {
    binary_display_pin_collection: BinaryDisplayPinCollection,
    pin_collection_bundle: PinViewCollectionBundle,
}

impl BinaryDisplayPinCollectionBundle {
    fn new() -> Self {
        Self {
            binary_display_pin_collection: BinaryDisplayPinCollection,
            pin_collection_bundle: PinViewCollectionBundle::new(),
        }
    }
}

#[derive(Component)]
pub struct BoardBinaryDisplay;

#[derive(Bundle)]
pub struct BoardBinaryDisplayBundle {
    board_binary_display: BoardBinaryDisplay,
    text_2d: Text2d,
    text_color: TextColor,
    text_font: TextFont,
    text_layout: TextLayout,
    transform: Transform,
}

impl BoardBinaryDisplayBundle {
    fn new(
        render_settings: &CircuitBoardRenderingSettings,
        common_assets: &CommonAssets,
        is_input: bool,
    ) -> Self {
        let x_offset = match is_input {
            true => render_settings.binary_switch_extents.x / 4.0,
            false => 0.0,
        };

        Self {
            board_binary_display: BoardBinaryDisplay,
            text_2d: Text2d::new("0"),
            text_color: TextColor(Color::BLACK),
            text_font: TextFont {
                font_size: FontSize::Px(render_settings.binary_display_font_size),
                font: common_assets.font.clone().into(),
                ..default()
            },
            text_layout: TextLayout::justify(Justify::Center),
            transform: Transform::from_xyz(x_offset, 0.0, 0.01),
        }
    }
}

/// Builds the view of a [`BinarySwitch`] once its [`Viewable`] is spawned.
pub fn build_binary_switch_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<
        (
            &Viewable<DeviceViewKind>,
            &Position,
            &Rotation,
            &PinModelCollection,
        ),
        With<BinarySwitch>,
    >,
    common_assets: Res<CommonAssets>,
    designer_assets: Res<DesignerAssets>,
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
            render_settings.binary_switch_extents,
        ))
        .with_children(|device| {
            device.spawn(BinarySwitchButtonBundle::new(
                render_settings,
                designer_assets.binary_switch_image.clone(),
            ));
            device.spawn(BinarySwitchBodyBundle::new(render_settings));
            device.spawn(BoardBinaryDisplayBundle::new(
                render_settings,
                common_assets,
                true,
            ));

            device
                .spawn(BinarySwitchPinCollectionBundle::new())
                .with_children(|pc| {
                    pc.spawn(BinarySwitchPinBundle::new(
                        render_settings,
                        pin_model_collection["Q"].uuid,
                    ));
                });
        });
}

/// Builds the view of a [`BinaryDisplay`] once its [`Viewable`] is spawned.
pub fn build_binary_display_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<
        (
            &Viewable<DeviceViewKind>,
            &Position,
            &Rotation,
            &PinModelCollection,
        ),
        With<BinaryDisplay>,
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
            render_settings.binary_display_extents,
        ))
        .with_children(|device| {
            device.spawn(BinaryDisplayBodyBundle::new(render_settings));
            device.spawn(BoardBinaryDisplayBundle::new(
                render_settings,
                common_assets,
                false,
            ));
            device
                .spawn(BinaryDisplayPinCollectionBundle::new())
                .with_children(|pc| {
                    pc.spawn(BinaryDisplayPinBundle::new(
                        render_settings,
                        pin_model_collection["Q"].uuid,
                    ));
                });
        });
}

#[allow(clippy::type_complexity)]
pub fn update_board_binary_displays(
    q_board_binary_io: Query<
        (&PinModelCollection, &Viewable<DeviceViewKind>),
        (
            Or<(With<BinarySwitch>, With<BinaryDisplay>)>,
            Changed<PinModelCollection>,
        ),
    >,
    q_children: Query<&Children>,
    mut q_displays: Query<&mut Text2d, With<BoardBinaryDisplay>>,
) {
    for (pin_model_collection, viewable) in q_board_binary_io.iter() {
        let view_entity = viewable.view().entity();

        find_descendant!(
            q_children,
            view_entity,
            q_displays,
            |target: &mut Text2d| {
                target.0 = match pin_model_collection["Q"].signal_state.get_signal() {
                    Signal::High => "1".into(),
                    Signal::Low => "0".into(),
                    Signal::Conflict => "C".into(),
                };
            }
        );
    }
}
