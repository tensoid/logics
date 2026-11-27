use std::collections::HashMap;

use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    prelude::*,
};
use moonshine_save::save::Save;
use uuid::Uuid;

use super::{position::Position, rotation::Rotation};

/// Unique id of a model. Keeps the [`ModelRegistry`] in sync via component hooks.
///
/// Requires [`Save`] because moonshine_save does not serialize the `Save` marker itself,
/// so it has to be re-inserted when models are loaded.
#[derive(Component, Clone, Reflect)]
#[type_path = "logics"]
#[reflect(Component)]
#[require(Save)]
#[component(on_add = ModelId::on_add, on_remove = ModelId::on_remove)]
pub struct ModelId(pub Uuid);

impl ModelId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for ModelId {
    fn default() -> Self {
        Self::new()
    }
}

// common stuff for all models
#[derive(Bundle, Clone, Default)]
pub struct Model {
    //TODO: naming? is technically a bundle
    pub position: Position, //TODO: leave out? e.g. wires dont use position
    pub rotation: Rotation,
    pub save: Save,
    pub id: ModelId,
}

impl Model {
    pub fn new() -> Self {
        Self { ..default() }
    }

    pub fn from_position(position: Position) -> Self {
        Self {
            position,
            ..default()
        }
    }
}

impl ModelId {
    fn on_add(mut world: DeferredWorld, ctx: HookContext) {
        let uuid = world.get::<ModelId>(ctx.entity).unwrap().0;
        let mut model_registry = world.resource_mut::<ModelRegistry>();
        model_registry.add_mapping(uuid, ctx.entity);
    }

    fn on_remove(mut world: DeferredWorld, ctx: HookContext) {
        let mut model_registry = world.resource_mut::<ModelRegistry>();
        model_registry.remove_by_entity(&ctx.entity);
    }
}

#[derive(Resource, Default, Reflect)]
#[type_path = "logics"]
#[reflect(Resource)]
pub struct ModelRegistry {
    uuid_to_entity: HashMap<Uuid, Entity>,
    entity_to_uuid: HashMap<Entity, Uuid>,
}

//UNSURE: unwrap here and dont return option because registry should always be valid
#[allow(unused)]
impl ModelRegistry {
    pub fn get_model_entity(&self, uuid: &Uuid) -> Entity {
        *self
            .uuid_to_entity
            .get(uuid)
            .unwrap_or_else(|| panic!("Invalid Registry. Entity not found for uuid: {}", uuid))
    }

    pub fn try_get_model_entity(&self, uuid: &Uuid) -> Option<Entity> {
        self.uuid_to_entity.get(uuid).cloned()
    }

    pub fn get_model_uuid(&self, entity: &Entity) -> Uuid {
        *self
            .entity_to_uuid
            .get(entity)
            .unwrap_or_else(|| panic!("Invalid Registry. Uuid not found for entity: {}", entity))
    }

    pub fn try_get_model_uuid(&self, entity: &Entity) -> Option<Uuid> {
        self.entity_to_uuid.get(entity).cloned()
    }

    pub fn remove_by_uuid(&mut self, uuid: &Uuid) {
        let entity = self.get_model_entity(uuid);
        self.entity_to_uuid.remove(&entity);
        self.uuid_to_entity.remove(uuid);
    }

    pub fn remove_by_entity(&mut self, entity: &Entity) {
        let uuid = self.get_model_uuid(entity);
        self.entity_to_uuid.remove(entity);
        self.uuid_to_entity.remove(&uuid);
    }

    pub fn add_mapping(&mut self, uuid: Uuid, entity: Entity) {
        self.uuid_to_entity.insert(uuid, entity);
        self.entity_to_uuid.insert(entity, uuid);
    }

    pub fn clear(&mut self) {
        self.entity_to_uuid.clear();
        self.uuid_to_entity.clear();
    }
}
