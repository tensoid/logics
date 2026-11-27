use bevy::{
    camera::primitives::{Aabb, MeshAabb},
    prelude::*,
};
use bevy_prototype_lyon::{
    plugin::BuildShapes,
    prelude::{tess, Geometry, Shape},
};

/// Builds a tessellation path from any lyon geometry (rectangle, circle, polygon, ...).
///
/// Useful for updating only the `path` of an existing [`Shape`]
/// while keeping its fill and stroke.
pub fn build_path(geometry: &impl Geometry<tess::path::path::Builder>) -> tess::path::Path {
    let mut builder = tess::path::Path::builder();
    geometry.add_geometry(&mut builder);
    builder.build()
}

/// Post-processes the meshes lyon generates for [`Shape`]s:
///
/// - Meshes without vertices (degenerate shapes, e.g. zero length wires or a zero sized
///   selection box) are removed and the [`Mesh2d`] is reset to its default empty handle.
///   Prevents bevy from warning about uploading meshes that contain no vertices.
/// - Every other shape gets an up to date [`Aabb`]. Bevy only computes bounds for 3d meshes,
///   but mesh picking needs them to hit test 2d meshes (and frustum culling uses them too).
#[allow(clippy::type_complexity)]
pub fn finish_shape_meshes(
    mut meshes: ResMut<Assets<Mesh>>,
    mut q_shapes: Query<(Entity, &mut Mesh2d), (With<Shape>, Changed<Mesh2d>)>,
    mut commands: Commands,
) {
    for (entity, mut mesh_2d) in q_shapes.iter_mut() {
        let Some(mesh) = meshes.get(&mesh_2d.0) else {
            continue;
        };

        match mesh.get_aabb() {
            Some(aabb) if mesh.count_vertices() > 0 => {
                commands.entity(entity).try_insert(aabb);
            }
            _ => {
                meshes.remove(&mesh_2d.0);
                *mesh_2d = Mesh2d::default();
                commands.entity(entity).try_remove::<Aabb>();
            }
        }
    }
}

pub fn add_shape_systems(app: &mut App) {
    app.add_systems(
        PostUpdate,
        finish_shape_meshes
            .after(BuildShapes)
            .before(bevy::asset::AssetEventSystems),
    );
}
