use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_view::prelude::*;
use uuid::Uuid;

use crate::{
    assets::common_assets::CommonAssets,
    designer::{
        pin::{PinLabelBundle, PinModelCollection, PinViewBundle, PinViewCollectionBundle},
        position::Position,
        render_settings::CircuitBoardRenderingSettings,
        rotation::Rotation,
    },
};

use super::device::{DeviceModelBundle, DeviceViewBundle, DeviceViewKind};

#[derive(Component, Clone, Reflect)]
#[reflect(Component)]
pub struct GenericChip {
    pub name: String,
}

#[derive(Bundle, Clone)]
pub struct GenericChipBundle {
    chip: GenericChip,
    pin_model_collection: PinModelCollection,
    model_bundle: DeviceModelBundle,
}

impl GenericChipBundle {
    pub fn new(position: Position, pin_model_collection: PinModelCollection, name: String) -> Self {
        Self {
            chip: GenericChip { name },
            pin_model_collection,
            model_bundle: DeviceModelBundle::new(position),
        }
    }
}

#[derive(Component)]
pub struct GenericChipLabel;

#[derive(Bundle)]
pub struct GenericChipLabelBundle {
    chip_label: GenericChipLabel,
    text_2d: Text2d,
    text_font: TextFont,
    text_color: TextColor,
    text_layout: TextLayout,
    transform: Transform,
}

impl GenericChipLabelBundle {
    fn new(
        label: String,
        render_settings: &CircuitBoardRenderingSettings,
        common_assets: &CommonAssets,
    ) -> Self {
        Self {
            chip_label: GenericChipLabel,
            text_2d: Text2d::new(label),
            text_font: TextFont {
                font: common_assets.font.clone().into(),
                font_size: FontSize::Px(render_settings.chip_label_font_size),
                ..default()
            },
            text_color: TextColor(Color::BLACK),
            text_layout: TextLayout::justify(Justify::Center),
            transform: Transform::from_xyz(0.0, 0.0, 0.01),
        }
    }
}

#[derive(Component)]
pub struct GenericChipBody;

#[derive(Bundle)]
pub struct GenericChipBodyBundle {
    chip_body: GenericChipBody,
    shape: Shape,
}

impl GenericChipBodyBundle {
    fn new(
        render_settings: &CircuitBoardRenderingSettings,
        pin_model_collection: &PinModelCollection,
    ) -> Self {
        let chip_extents = calculate_chip_extents(
            render_settings,
            pin_model_collection.num_inputs(),
            pin_model_collection.num_outputs(),
        );

        Self {
            chip_body: GenericChipBody,
            shape: ShapeBuilder::with(&shapes::Rectangle {
                extents: chip_extents,
                radii: Some(BorderRadii::single(render_settings.device_border_radius)),
                ..default()
            })
            .fill(render_settings.chip_color)
            .stroke((
                render_settings.device_stroke_color,
                render_settings.device_stroke_width,
            ))
            .build(),
        }
    }
}

//TODO: somehow merge these, they are too similar
#[derive(Component)]
pub struct GenericChipInputPin;

#[derive(Bundle)]
pub struct GenericChipInputPinBundle {
    chip_input_pin: GenericChipInputPin,
    pin_view_bundle: PinViewBundle,
}

impl GenericChipInputPinBundle {
    fn new(render_settings: &CircuitBoardRenderingSettings, uuid: Uuid, translation: Vec3) -> Self {
        Self {
            chip_input_pin: GenericChipInputPin,
            pin_view_bundle: PinViewBundle::new(
                render_settings,
                uuid,
                render_settings.chip_pin_radius,
                translation,
            ),
        }
    }
}

#[derive(Component)]
pub struct GenericChipOutputPin;

#[derive(Bundle)]
pub struct GenericChipOutputPinBundle {
    chip_output_pin: GenericChipOutputPin,
    pin_view_bundle: PinViewBundle,
}

impl GenericChipOutputPinBundle {
    fn new(render_settings: &CircuitBoardRenderingSettings, uuid: Uuid, translation: Vec3) -> Self {
        Self {
            chip_output_pin: GenericChipOutputPin,
            pin_view_bundle: PinViewBundle::new(
                render_settings,
                uuid,
                render_settings.chip_pin_radius,
                translation,
            ),
        }
    }
}

#[derive(Component)]
struct GenericChipPinCollection;

#[derive(Bundle)]
struct GenericChipPinCollectionBundle {
    chip_pin_collection: GenericChipPinCollection,
    pin_collection_bundle: PinViewCollectionBundle,
}

impl GenericChipPinCollectionBundle {
    fn new() -> Self {
        Self {
            chip_pin_collection: GenericChipPinCollection,
            pin_collection_bundle: PinViewCollectionBundle::new(),
        }
    }

    fn spawn_pins(
        pin_collection: &mut ChildSpawnerCommands,
        render_settings: &CircuitBoardRenderingSettings,
        common_assets: &CommonAssets,
        chip_extents: Vec2,
        pin_model_collection: &PinModelCollection,
    ) {
        //Input pins
        for (i, pin_model) in pin_model_collection.iter_inputs().enumerate() {
            pin_collection
                .spawn(GenericChipInputPinBundle::new(
                    render_settings,
                    pin_model.uuid,
                    Vec3::new(
                        -(chip_extents.x / 2.0),
                        ((i as f32 + 0.75) * render_settings.chip_pin_gap) - (chip_extents.y / 2.0),
                        0.01,
                    ),
                ))
                .with_children(|pc| {
                    pc.spawn(PinLabelBundle::new(
                        pin_model.label.clone(),
                        TextColor(Color::BLACK),
                        TextFont {
                            font: common_assets.font.clone().into(),
                            font_size: FontSize::Px(render_settings.chip_pin_label_font_size),
                            ..default()
                        },
                        Vec3::new(12.0, 0.0, 0.2),
                    ));
                });
        }

        // Output pins
        let output_pin_model = pin_model_collection.iter_outputs().next().unwrap(); //TODO: only works with one output chips
        pin_collection
            .spawn(GenericChipOutputPinBundle::new(
                render_settings,
                output_pin_model.uuid,
                Vec3::new(chip_extents.x / 2.0, 0.0, 0.01),
            ))
            .with_children(|pc| {
                pc.spawn(PinLabelBundle::new(
                    output_pin_model.label.clone(),
                    TextColor(Color::BLACK),
                    TextFont {
                        font: common_assets.font.clone().into(),
                        font_size: FontSize::Px(render_settings.chip_pin_label_font_size),
                        ..default()
                    },
                    Vec3::new(-12.0, 0.0, 0.2),
                ));
            });
    }
}

/// Builds the view of a [`GenericChip`] once its [`Viewable`] is spawned.
#[allow(clippy::type_complexity)]
pub fn build_generic_chip_view(
    event: On<Add<Viewable<DeviceViewKind>>>,
    q_models: Query<(
        &Viewable<DeviceViewKind>,
        &Position,
        &Rotation,
        &PinModelCollection,
        &GenericChip,
    )>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let Ok((viewable, position, rotation, pin_model_collection, generic_chip)) =
        q_models.get(event.entity)
    else {
        return;
    };

    let render_settings = render_settings.as_ref();
    let common_assets = common_assets.as_ref();

    let chip_extents = calculate_chip_extents(
        render_settings,
        pin_model_collection.num_inputs(),
        pin_model_collection.num_outputs(),
    );

    commands
        .entity(viewable.view().entity())
        .insert(DeviceViewBundle::new(*position, *rotation, chip_extents))
        .with_children(|device| {
            device.spawn(GenericChipLabelBundle::new(
                generic_chip.name.clone(),
                render_settings,
                common_assets,
            ));
            device.spawn(GenericChipBodyBundle::new(
                render_settings,
                pin_model_collection,
            ));

            device
                .spawn(GenericChipPinCollectionBundle::new())
                .with_children(|pc| {
                    GenericChipPinCollectionBundle::spawn_pins(
                        pc,
                        render_settings,
                        common_assets,
                        chip_extents,
                        pin_model_collection,
                    );
                });
        });
}

/// Calculates the chip extents based on the amount of input/output pins.
fn calculate_chip_extents(
    render_settings: &CircuitBoardRenderingSettings,
    num_inputs: usize,
    num_outputs: usize,
) -> Vec2 {
    let max = num_inputs.max(num_outputs);

    Vec2::new(
        render_settings.chip_pin_gap * (max as f32 + 1.5),
        render_settings.chip_pin_gap * (max as f32 + 0.5),
    )
}
