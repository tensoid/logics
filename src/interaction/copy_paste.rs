//! Copying and pasting models.
//!
//! Copying extracts the selected models into a [`DynamicWorld`], the same representation
//! that is used for saving. Pasting writes it back into the world with a new entity mapping,
//! so all relationships between the copied models (pins, wires, joints) point to the pasted copies.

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
        wire::{
            EndOfWires, StartOfWires, WireEnd, WireJointModel, WireJoints, WireModel, WireStart,
        },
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

/// Copies the selected devices with their pins, the selected wires whose pins are both copied
/// and the joints of those wires into the [`Clipboard`].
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

    // wires can only be pasted together with both of their pins
    let wires: Vec<Entity> = world
        .query_filtered::<(Entity, &WireStart, &WireEnd), (With<Selected>, With<WireModel>)>()
        .iter(world)
        .filter(|(_, start, end)| pins.contains(&start.0) && pins.contains(&end.0))
        .map(|(wire, ..)| wire)
        .collect();

    let joints: Vec<Entity> = wires
        .iter()
        .filter_map(|&wire| world.get::<WireJoints>(wire))
        .flat_map(|joints| joints.iter())
        .collect();

    let type_registry = world.resource::<AppTypeRegistry>().read();
    let dynamic_world = DynamicWorldBuilder::from_world(world, &type_registry)
        .deny_all_resources()
        // these can reference wires that are not copied, they are rebuilt when pasting
        .deny_component::<StartOfWires>()
        .deny_component::<EndOfWires>()
        // observers are recreated for the pasted wires
        .deny_component::<ObservedBy>()
        .extract_entities(
            devices
                .iter()
                .chain(&pins)
                .chain(&wires)
                .chain(&joints)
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
        let is_joint = entity_mut.contains::<WireJointModel>();
        let is_wire = entity_mut.contains::<WireModel>();

        if is_device || is_joint {
            if let Some(mut position) = entity_mut.get_mut::<Position>() {
                position.0 += PASTE_OFFSET;
            }
        }

        if is_wire {
            // The pins' lists of wires are not copied (see `copy_selection`)
            // and relationship hooks do not run while pasting,
            // so the wire ends are reinserted to add the wire to its pins.
            reinsert_relationship(&mut entity_mut, WireStart);
            reinsert_relationship(&mut entity_mut, WireEnd);
        }

        if is_device || is_wire {
            // joints are selected together with their wire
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
