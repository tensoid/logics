//! The dot grid behind the circuit board, see [`crate::model::grid`].
//!
//! The grid is drawn by a shader on a rectangle that always covers the visible area.

use bevy::{
    asset::embedded_asset,
    camera::Projection,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use crate::model::grid::GRID_SIZE;

/// Every this many grid points a bigger dot is drawn.
const MAJOR_EVERY: f32 = 4.0;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct GridMaterial {
    #[uniform(0)]
    minor_color: LinearRgba,
    #[uniform(0)]
    major_color: LinearRgba,
    #[uniform(0)]
    spacing: f32,
    #[uniform(0)]
    major_every: f32,
    #[uniform(0)]
    minor_radius: f32,
    #[uniform(0)]
    major_radius: f32,
}

impl Material2d for GridMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://logics/view/grid.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// The rectangle the grid is drawn on.
#[derive(Component)]
pub struct GridBackground;

pub struct GridPlugin;

impl Plugin for GridPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "grid.wgsl");
        app.add_plugins(Material2dPlugin::<GridMaterial>::default())
            .add_systems(Startup, spawn_grid)
            .add_systems(
                PostUpdate,
                cover_visible_area.before(TransformSystems::Propagate),
            );
    }
}

fn spawn_grid(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<GridMaterial>>,
) {
    commands.spawn((
        Name::new("Grid"),
        GridBackground,
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(materials.add(GridMaterial {
            minor_color: Color::srgba(0.0, 0.0, 0.0, 0.2).into(),
            major_color: Color::srgba(0.0, 0.0, 0.0, 0.3).into(),
            spacing: GRID_SIZE,
            major_every: MAJOR_EVERY,
            minor_radius: 1.0,
            major_radius: 1.5,
        })),
        // behind everything else
        Transform::from_xyz(0.0, 0.0, -10.0),
        Pickable::IGNORE,
    ));
}

/// Moves and scales the grid rectangle to the area the camera sees.
fn cover_visible_area(
    camera: Single<(&Camera, &Transform, &Projection), Without<GridBackground>>,
    mut grid: Single<&mut Transform, With<GridBackground>>,
) {
    let (camera, camera_transform, projection) = *camera;
    let (Some(viewport), Projection::Orthographic(orthographic)) =
        (camera.logical_viewport_size(), projection)
    else {
        return;
    };

    // a bit bigger, so the edges are never visible while panning
    let size = viewport * orthographic.scale * 1.1;
    let translation = camera_transform
        .translation
        .truncate()
        .extend(grid.translation.z);
    if grid.translation != translation || grid.scale.truncate() != size {
        grid.translation = translation;
        grid.scale = size.extend(1.0);
    }
}
