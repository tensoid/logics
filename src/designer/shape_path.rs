use bevy_prototype_lyon::prelude::{tess, Geometry};

/// Builds a tessellation path from any lyon geometry (rectangle, circle, polygon, ...).
///
/// Useful for updating only the `path` of an existing [`bevy_prototype_lyon::prelude::Shape`]
/// while keeping its fill and stroke.
pub fn build_path(geometry: &impl Geometry<tess::path::path::Builder>) -> tess::path::Path {
    let mut builder = tess::path::Path::builder();
    geometry.add_geometry(&mut builder);
    builder.build()
}
