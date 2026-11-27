use bevy::prelude::*;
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

/// Removes meshes without vertices that lyon generated for degenerate shapes
/// (e.g. zero length wires or a zero sized selection box)
/// and resets the [`Mesh2d`] to its default empty handle.
/// Prevents bevy from warning about uploading meshes that contain no vertices.
pub fn remove_empty_shape_meshes(
    mut meshes: ResMut<Assets<Mesh>>,
    mut q_shapes: Query<&mut Mesh2d, (With<Shape>, Changed<Mesh2d>)>,
) {
    for mut mesh_2d in q_shapes.iter_mut() {
        let is_empty = meshes
            .get(&mesh_2d.0)
            .is_some_and(|mesh| mesh.count_vertices() == 0);

        if is_empty {
            meshes.remove(&mesh_2d.0);
            *mesh_2d = Mesh2d::default();
        }
    }
}

pub fn add_shape_systems(app: &mut App) {
    app.add_systems(
        PostUpdate,
        remove_empty_shape_meshes
            .after(BuildShapes)
            .before(bevy::asset::AssetEventSystems),
    );
}
