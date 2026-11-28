//! Global system ordering of the app.
//!
//! Modules put their systems into these sets instead of ordering against
//! concrete systems of other modules. That keeps the frame order in one place
//! and avoids dependencies between modules that only exist for ordering.

use bevy::{prelude::*, transform::TransformSystems};
use bevy_prototype_lyon::plugin::BuildShapes;

use crate::assets::AppState;

/// Stages of a designer frame.
///
/// In [`Update`] the stages run in this order:
/// [`Input`](DesignerSet::Input) → [`Edit`](DesignerSet::Edit) → [`SyncView`](DesignerSet::SyncView).
///
/// The simulation runs in [`FixedUpdate`], before [`Update`] (see [`crate::simulation`]).
///
/// [`SyncViewPostTransform`](DesignerSet::SyncViewPostTransform) runs in [`PostUpdate`].
///
/// All stages only run once the assets are loaded ([`AppState::Ready`]).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum DesignerSet {
    /// Read raw input: cursor position, keybindings, whether the cursor is over the UI.
    Input,
    /// Tools and commands that change the model (placing, selecting, dragging, deleting, ...).
    Edit,
    /// Update views from the model.
    SyncView,
    /// Update views that depend on the [`GlobalTransform`] of other views (e.g. wires attached to pins).
    /// Runs after transform propagation and before lyon builds the shape meshes.
    SyncViewPostTransform,
}

pub struct SetsPlugin;

impl Plugin for SetsPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (DesignerSet::Input, DesignerSet::Edit, DesignerSet::SyncView)
                .chain()
                .run_if(in_state(AppState::Ready)),
        )
        .configure_sets(
            PostUpdate,
            DesignerSet::SyncViewPostTransform
                .after(TransformSystems::Propagate)
                .before(BuildShapes)
                .run_if(in_state(AppState::Ready)),
        );
    }
}
