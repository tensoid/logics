//! Common device view types and model -> view synchronization.

use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use moonshine_core::kind::Kind;
use moonshine_view::prelude::*;

use crate::{
    assets::common_assets::CommonAssets,
    model::{
        devices::{
            action::DeviceAction,
            custom_chip::{DeviceName, InsideChip},
            device::DeviceModel,
        },
        pin::PinsChanged,
        position::Position,
        rotation::Rotation,
    },
    view::{bounding_box::BoundingBox, render_settings::CircuitBoardRenderingSettings},
};

/// The root entity of a device view, all parts of the view are its children.
#[derive(Component)]
#[require(Transform, Visibility)]
pub struct DeviceView {
    /// Size of the device body, before rotation.
    pub extents: Vec2,
}

/// The root of a device view, placed like its model.
pub fn device_view(position: Position, rotation: Rotation, extents: Vec2) -> impl Bundle {
    (
        DeviceView { extents },
        BoundingBox::rect(extents / 2.0),
        Transform {
            translation: position.to_translation(0.0),
            rotation: Quat::from_rotation_z(rotation.0),
            ..default()
        },
    )
}

/// The body of a device: a rounded rectangle with an outline.
pub fn device_body(
    render_settings: &CircuitBoardRenderingSettings,
    extents: Vec2,
    color: Color,
) -> impl Bundle {
    (
        Name::new("Body"),
        ShapeBuilder::with(&shapes::Rectangle {
            extents,
            radii: Some(BorderRadii::single(render_settings.device_border_radius)),
            ..default()
        })
        .fill(color)
        .stroke((
            render_settings.device_stroke_color,
            render_settings.device_stroke_width,
        ))
        .build(),
    )
}

/// A centered text on a device, e.g. the name of a chip.
/// Not pickable, so it does not hide what is below it from the pointer.
pub fn device_label(
    text: impl Into<String>,
    font: &Handle<Font>,
    font_size: f32,
    translation: Vec3,
) -> impl Bundle {
    colored_label(text, font, font_size, translation, Color::BLACK)
}

/// A centered text on a device in `color`, see [`device_label`].
pub fn colored_label(
    text: impl Into<String>,
    font: &Handle<Font>,
    font_size: f32,
    translation: Vec3,
    color: Color,
) -> impl Bundle {
    (
        Name::new("Label"),
        Text2d::new(text),
        BoardText { size: font_size },
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(font_size),
            ..default()
        },
        TextColor(color),
        TextLayout::justify(Justify::Center),
        Transform::from_translation(translation),
        Pickable::IGNORE,
    )
}

pub struct DeviceViewKind;

/// Text on the board, with its font size in world units.
///
/// Text is drawn from glyphs rendered at its font size. Scaling these glyphs with the zoom
/// makes small text blurry, so board text is rendered at the size it has on the screen instead,
/// see [`render_board_text_at_screen_size`].
#[derive(Component, Clone, Copy)]
pub struct BoardText {
    pub size: f32,
}

/// Renders the glyphs of board text at the size the text has on the screen,
/// and scales the text so it keeps its size on the board.
///
/// The screen size is rounded to whole pixels, so zooming does not render the glyphs
/// of every font size in between.
pub fn render_board_text_at_screen_size(
    camera: Single<Ref<Projection>, With<Camera>>,
    mut q_text: Query<(Ref<BoardText>, &mut TextFont, &mut Transform)>,
) {
    let Projection::Orthographic(projection) = camera.as_ref() else {
        return;
    };
    let zoom_changed = camera.is_changed();

    for (text, mut font, mut transform) in q_text.iter_mut() {
        if !zoom_changed && !text.is_added() {
            continue;
        }

        let screen_size = (text.size / projection.scale).round().max(1.0);
        let font_size = FontSize::Px(screen_size);
        if font.font_size != font_size {
            font.font_size = font_size;
            transform.scale = Vec3::splat(text.size / screen_size);
        }
    }
}

/// The name of a device, shown above it, see [`DeviceName`].
#[derive(Component)]
pub struct DeviceNameLabel;

/// Shows the name of every named device above it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_device_name_labels(
    q_devices: Query<(
        Entity,
        Ref<Viewable<DeviceViewKind>>,
        Option<Ref<DeviceName>>,
    )>,
    mut removed: RemovedComponents<DeviceName>,
    q_views: Query<(&DeviceView, Option<&Children>)>,
    mut q_labels: Query<&mut Text2d, With<DeviceNameLabel>>,
    common_assets: Res<CommonAssets>,
    render_settings: Res<CircuitBoardRenderingSettings>,
    mut commands: Commands,
) {
    let removed: Vec<Entity> = removed.read().collect();

    for (device, viewable, name) in q_devices.iter() {
        let renamed = name.as_ref().is_some_and(|name| name.is_changed());
        if !renamed && !viewable.is_added() && !removed.contains(&device) {
            continue;
        }

        let view = viewable.view().entity();
        let Ok((device_view, children)) = q_views.get(view) else {
            continue;
        };
        let label = children
            .into_iter()
            .flatten()
            .copied()
            .find(|&child| q_labels.contains(child));

        match (name, label) {
            (Some(name), Some(label)) => {
                if let Ok(mut text) = q_labels.get_mut(label) {
                    text.0 = name.0.clone();
                }
            }
            (Some(name), None) => {
                commands.entity(view).with_child((
                    DeviceNameLabel,
                    device_label(
                        name.0.clone(),
                        &common_assets.font,
                        render_settings.device_name_font_size,
                        Vec3::new(0.0, device_view.extents.y / 2.0 + 9.0, 0.02),
                    ),
                ));
            }
            (None, Some(label)) => commands.entity(label).despawn(),
            (None, None) => {}
        }
    }
}

/// A part of a device view that performs an action when clicked, e.g. the switch button.
/// Has to be pickable.
#[derive(Component, Clone, Copy)]
pub struct DeviceButton(pub DeviceAction);

impl Kind for DeviceViewKind {
    /// Devices on the board, not the ones inside custom chips.
    type Filter = (With<DeviceModel>, Without<InsideChip>);
}

impl ViewableKind for DeviceViewKind {}

pub fn update_device_positions(
    devices: Query<(&Viewable<DeviceViewKind>, &Position), Changed<Position>>,
    mut transform: Query<&mut Transform>,
) {
    for (viewable, position) in devices.iter() {
        let Ok(mut transform) = transform.get_mut(viewable.view().entity()) else {
            continue;
        };
        transform.translation = position.to_translation(transform.translation.z);
    }
}

pub fn update_device_rotation(
    devices: Query<(&Viewable<DeviceViewKind>, &Rotation), Changed<Rotation>>,
    mut transform: Query<&mut Transform>,
) {
    for (viewable, rotation) in devices.iter() {
        let Ok(mut transform) = transform.get_mut(viewable.view().entity()) else {
            continue;
        };
        transform.rotation = Quat::from_rotation_z(rotation.0);
    }
}

/// Rebuilds the view of a device whose pins changed (an updated custom chip, a new width).
/// The view is despawned, a new one is built for the chip in the next frame.
pub fn rebuild_updated_chip_view(
    event: On<PinsChanged>,
    q_devices: Query<&Viewable<DeviceViewKind>>,
    mut commands: Commands,
) {
    if let Ok(viewable) = q_devices.get(event.entity) {
        commands.entity(viewable.view().entity()).despawn();
    }
}
