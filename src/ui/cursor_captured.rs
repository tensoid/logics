use bevy::{prelude::*, window::PrimaryWindow};

#[derive(Resource, PartialEq, Eq)]
pub struct IsCursorCaptured(pub bool);

// #[derive(Component)]
// pub struct NoCursorCapture;

pub fn check_cursor_captured(
    q_window: Query<&Window, With<PrimaryWindow>>,
    mut is_cursor_captured: ResMut<IsCursorCaptured>,
    node_query: Query<
        (&ComputedNode, &UiGlobalTransform, &InheritedVisibility), /* , Without<NoCursorCapture>*/
    >,
) {
    let Ok(window) = q_window.single() else {
        return;
    };

    // UI node sizes and transforms are in physical pixels
    is_cursor_captured.0 = window
        .physical_cursor_position()
        .map(|cursor_position| {
            node_query
                .iter()
                .filter(|(_, _, visibility)| visibility.get())
                .any(|(node, transform, _)| node.contains_point(*transform, cursor_position))
        })
        .unwrap_or(false);
}
