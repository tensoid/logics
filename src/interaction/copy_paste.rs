//! Copying and pasting models.
//!
//! Copying extracts the selected models into a [`DynamicWorld`], the same representation
//! that is used for saving. Pasting writes it back into the world with a new entity mapping,
//! so all relationships between the copied models (pins, segments, nodes) point to the pasted copies.
//!
//! Pasting stamps ([`ToolState::Pasting`]): the pasted copy is [`Floating`] at the cursor,
//! snapped to the grid, until a click places it. Shift + click places it and continues with
//! a new copy, Escape or a right click cancels. A floating copy is not connected to anything,
//! it only connects to what it touches once it is placed (see [`crate::model::wire::cleanup`]).

use bevy::{
    ecs::{entity::EntityHashSet, observer::ObservedBy},
    input::common_conditions::input_just_pressed,
    prelude::*,
    world_serialization::{DynamicWorld, DynamicWorldBuilder},
};

use crate::{
    interaction::{
        drag::drag,
        pointer::{CursorWorldPosition, PointerHits, PointerTarget},
        tool::ToolState,
    },
    model::{
        devices::{
            custom_chip::{ChipInterface, ChipInternals},
            device::DeviceModel,
        },
        editor::{DragAxis, Dragged, EditCommitted, Selected},
        grid::snap_to_grid,
        pin::DevicePins,
        position::Position,
        wire::{EndOfSegments, SegmentEnd, SegmentStart, StartOfSegments, WireNode, WireSegment},
    },
    sets::DesignerSet,
};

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
                    start_pasting
                        .run_if(on_message::<PasteClipboard>.and_then(in_state(ToolState::Idle))),
                )
                    .chain()
                    .in_set(DesignerSet::Edit),
            )
            .add_systems(
                Update,
                (
                    // spawns the first copy, and a new copy after a shift + click
                    spawn_floating_copy.run_if(no_floating_copy),
                    drag,
                    place_floating_copy.run_if(input_just_pressed(MouseButton::Left)),
                    cancel_pasting.run_if(
                        input_just_pressed(KeyCode::Escape)
                            .or_else(input_just_pressed(MouseButton::Right)),
                    ),
                )
                    .chain()
                    .run_if(in_state(ToolState::Pasting))
                    .in_set(DesignerSet::Edit),
            )
            .add_systems(OnExit(ToolState::Pasting), end_pasting);
    }
}

/// Copies the selected models into the clipboard.
#[derive(Message, Clone)]
pub struct CopySelection;

/// Starts stamping the clipboard, see [`ToolState::Pasting`].
#[derive(Message, Clone)]
pub struct PasteClipboard;

/// The copied models.
#[derive(Resource, Default)]
pub struct Clipboard {
    models: Option<DynamicWorld>,
    /// The grid point in the middle of the copied models, pasted copies are placed
    /// relative to it.
    anchor: Vec2,
}

impl Clipboard {
    pub fn is_empty(&self) -> bool {
        self.models.is_none()
    }
}

/// A pasted model that follows the cursor and is not placed yet.
#[derive(Component)]
pub struct Floating;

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
        // pasted custom chips get a new circuit inside, see `expand_custom_chips`
        .deny_component::<ChipInterface>()
        .deny_component::<ChipInternals>()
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

    // the middle of everything that has a position, on the grid
    let positions: Vec<Vec2> = devices
        .iter()
        .chain(&nodes)
        .filter_map(|&model| world.get::<Position>(model).map(|position| position.0))
        .collect();
    let Some(min) = positions.iter().copied().reduce(Vec2::min) else {
        return;
    };
    let max = positions.iter().copied().reduce(Vec2::max).unwrap_or(min);

    *world.resource_mut::<Clipboard>() = Clipboard {
        models: Some(dynamic_world),
        anchor: snap_to_grid((min + max) / 2.0),
    };
}

/// Spawns a copy of the [`Clipboard`] with its anchor at `position` and selects it,
/// while deselecting all other models.
///
/// Returns the models that have a position (devices and wire nodes),
/// or nothing if the clipboard is empty.
pub fn spawn_clipboard(world: &mut World, position: Vec2) -> Option<Vec<Entity>> {
    let selected: Vec<Entity> = world
        .query_filtered::<Entity, With<Selected>>()
        .iter(world)
        .collect();
    for entity in selected {
        world.entity_mut(entity).remove::<Selected>();
    }

    let mut entity_map = default();
    let result = world.resource_scope(|world, clipboard: Mut<Clipboard>| {
        let models = clipboard.models.as_ref()?;
        let offset = snap_to_grid(position) - clipboard.anchor;
        Some(
            models
                .write_to_world(world, &mut entity_map)
                .map(|()| offset),
        )
    });
    let offset = match result? {
        Ok(offset) => offset,
        Err(error) => {
            error!("Failed to paste: {error}");
            return None;
        }
    };

    let mut moved = Vec::new();
    for &entity in entity_map.values() {
        let mut entity_mut = world.entity_mut(entity);

        let is_device = entity_mut.contains::<DeviceModel>();
        let is_node = entity_mut.contains::<WireNode>();
        let is_segment = entity_mut.contains::<WireSegment>();

        if is_device || is_node {
            if let Some(mut position) = entity_mut.get_mut::<Position>() {
                position.0 += offset;
                moved.push(entity);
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
    Some(moved)
}

/// Pastes the clipboard with its middle at `position` right away, without stamping.
pub fn paste_at(world: &mut World, position: Vec2) {
    if spawn_clipboard(world, position).is_some() {
        world.write_message(EditCommitted);
    }
}

fn start_pasting(clipboard: Res<Clipboard>, mut next_tool: ResMut<NextState<ToolState>>) {
    if !clipboard.is_empty() {
        next_tool.set(ToolState::Pasting);
    }
}

fn no_floating_copy(q_floating: Query<(), With<Floating>>) -> bool {
    q_floating.is_empty()
}

/// Spawns a floating copy of the clipboard at the cursor, it follows the cursor until placed.
fn spawn_floating_copy(world: &mut World) {
    let cursor = world.resource::<CursorWorldPosition>().0;
    let Some(moved) = spawn_clipboard(world, cursor) else {
        world
            .resource_mut::<NextState<ToolState>>()
            .set(ToolState::Idle);
        return;
    };

    for model in moved {
        let mut model = world.entity_mut(model);
        let position = *model.get::<Position>().unwrap();
        model.insert((
            Floating,
            Dragged {
                cursor_offset: Position(position.0 - cursor),
                start: None,
                axis: DragAxis::Both,
            },
        ));
    }
}

/// Places the floating copy where it is, shift keeps stamping with a new copy.
fn place_floating_copy(
    pointer: PointerHits,
    keys: Res<ButtonInput<KeyCode>>,
    q_floating: Query<Entity, With<Floating>>,
    mut next_tool: ResMut<NextState<ToolState>>,
    mut edits: MessageWriter<EditCommitted>,
    mut commands: Commands,
) {
    if matches!(
        pointer.target(),
        PointerTarget::Ui | PointerTarget::DeleteZone
    ) {
        return;
    }

    for model in q_floating.iter() {
        commands.entity(model).remove::<(Floating, Dragged)>();
    }
    edits.write(EditCommitted);

    // the next copy is spawned in the next frame, after this one was cleaned up and recorded
    if !keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        next_tool.set(ToolState::Idle);
    }
}

fn cancel_pasting(mut next_tool: ResMut<NextState<ToolState>>) {
    next_tool.set(ToolState::Idle);
}

/// Removes the floating copy that was not placed.
fn end_pasting(q_floating: Query<Entity, With<Floating>>, mut commands: Commands) {
    for model in q_floating.iter() {
        // pins and segments are despawned together with their device or node
        commands.entity(model).try_despawn();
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
