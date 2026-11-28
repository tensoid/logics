//! Copying and pasting models.
//!
//! Copying extracts the selected models into a [`DynamicWorld`], the same representation
//! that is used for saving. Pasting writes it back into the world with a new entity mapping,
//! so all relationships between the copied models (pins, segments, nodes) point to the pasted copies.

use bevy::{
    ecs::{entity::EntityHashSet, observer::ObservedBy},
    prelude::*,
    world_serialization::{DynamicWorld, DynamicWorldBuilder},
};

use crate::{
    model::{
        devices::device::DeviceModel,
        editor::{EditCommitted, Selected},
        pin::DevicePins,
        position::Position,
        wire::{EndOfSegments, SegmentEnd, SegmentStart, StartOfSegments, WireNode, WireSegment},
    },
    sets::DesignerSet,
};

/// Offset of pasted models relative to the copied ones.
//TODO: spawn relative to cursor
const PASTE_OFFSET: Vec2 = Vec2::new(50.0, -50.0);

pub struct CopyPastePlugin;

impl Plugin for CopyPastePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Clipboard>()
            .add_message::<CopySelection>()
            .add_message::<PasteClipboard>()
            .add_systems(
                Update,
                (
                    copy_selection.run_if(on_message::<CopySelection>),
                    paste_clipboard.run_if(on_message::<PasteClipboard>),
                )
                    .chain()
                    .in_set(DesignerSet::Edit),
            );
    }
}

/// Copies the selected models into the clipboard.
#[derive(Message, Clone)]
pub struct CopySelection;

/// Pastes the clipboard and selects the pasted models.
#[derive(Message, Clone)]
pub struct PasteClipboard;

/// The copied models.
#[derive(Resource, Default)]
pub struct Clipboard(Option<DynamicWorld>);

/// Copies the selected devices with their pins and the selected segments into the [`Clipboard`].
/// Segments are only copied if both ends are copied as well: pins of copied devices,
/// or wire nodes, which are copied together with their segments.
pub fn copy_selection(world: &mut World) {
    let devices: Vec<Entity> = world
        .query_filtered::<Entity, (With<Selected>, With<DeviceModel>)>()
        .iter(world)
        .collect();

    let pins: EntityHashSet = devices
        .iter()
        .filter_map(|&device| world.get::<DevicePins>(device))
        .flat_map(|pins| pins.iter())
        .collect();

    let mut nodes = EntityHashSet::default();
    let mut segments: Vec<Entity> = Vec::new();
    let mut q_segments = world
        .query_filtered::<(Entity, &SegmentStart, &SegmentEnd), (With<Selected>, With<WireSegment>)>();
    for (segment, start, end) in q_segments.iter(world) {
        let ends = [start.0, end.0];
        let copied = ends
            .iter()
            .all(|end| pins.contains(end) || world.get::<WireNode>(*end).is_some());
        if copied {
            segments.push(segment);
            nodes.extend(ends.into_iter().filter(|end| !pins.contains(end)));
        }
    }

    let type_registry = world.resource::<AppTypeRegistry>().read();
    let dynamic_world = DynamicWorldBuilder::from_world(world, &type_registry)
        .deny_all_resources()
        // these can reference segments that are not copied, they are rebuilt when pasting
        .deny_component::<StartOfSegments>()
        .deny_component::<EndOfSegments>()
        .deny_component::<ObservedBy>()
        .extract_entities(
            devices
                .iter()
                .chain(&pins)
                .chain(&segments)
                .chain(&nodes)
                .copied(),
        )
        .build();
    drop(type_registry);

    world.resource_mut::<Clipboard>().0 = Some(dynamic_world);
}

/// Spawns the models stored in the [`Clipboard`]
/// and selects them while deselecting all other currently selected models.
pub fn paste_clipboard(world: &mut World) {
    let selected: Vec<Entity> = world
        .query_filtered::<Entity, With<Selected>>()
        .iter(world)
        .collect();
    for entity in selected {
        world.entity_mut(entity).remove::<Selected>();
    }

    let mut entity_map = default();
    let result = world.resource_scope(|world, clipboard: Mut<Clipboard>| {
        clipboard
            .0
            .as_ref()
            .map(|dynamic_world| dynamic_world.write_to_world(world, &mut entity_map))
    });
    match result {
        None => return,
        Some(Err(error)) => {
            error!("Failed to paste: {error}");
            return;
        }
        Some(Ok(())) => {}
    }

    world.write_message(EditCommitted);

    for &entity in entity_map.values() {
        let mut entity_mut = world.entity_mut(entity);

        let is_device = entity_mut.contains::<DeviceModel>();
        let is_node = entity_mut.contains::<WireNode>();
        let is_segment = entity_mut.contains::<WireSegment>();

        if is_device || is_node {
            if let Some(mut position) = entity_mut.get_mut::<Position>() {
                position.0 += PASTE_OFFSET;
            }
        }

        if is_segment {
            // The endpoints' lists of segments are not copied (see `copy_selection`)
            // and relationship hooks do not run while pasting,
            // so the segment ends are reinserted to add the segment to its endpoints.
            reinsert_relationship(&mut entity_mut, SegmentStart);
            reinsert_relationship(&mut entity_mut, SegmentEnd);
        }

        if is_device || is_segment {
            entity_mut.insert(Selected);
        }
    }
}

/// Removes and reinserts a relationship so its hooks update the relationship target.
fn reinsert_relationship<R: Component + bevy::ecs::relationship::Relationship>(
    entity_mut: &mut EntityWorldMut,
    create: impl FnOnce(Entity) -> R,
) {
    if let Some(target) = entity_mut.get::<R>().map(|r| r.get()) {
        entity_mut.remove::<R>().insert(create(target));
    }
}
