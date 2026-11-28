use bevy::{picking::events::PointerClick, prelude::*};

use super::{circle_button, ButtonVariant};

const PAUSE_ICON: &str = "icons/pause.png";
const PLAY_ICON: &str = "icons/play.png";

pub(super) fn pause_button() -> impl Scene {
    bsn! {
        @circle_button(PAUSE_ICON, ButtonVariant::Primary)
        PauseButton
        on(toggle_pause)
    }
}

#[derive(Component, Clone, Default)]
pub struct PauseButton;

// Pausing virtual time stops everything driven by `Time` in `Update`: the tick and snapshot
// timers, and the simulation clock.
fn toggle_pause(_click: On<PointerClick>, mut time: ResMut<Time<Virtual>>) {
    time.toggle();
}

pub(super) fn update_pause_icon(
    time: Res<Time<Virtual>>,
    buttons: Query<&Children, With<PauseButton>>,
    mut icons: Query<&mut ImageNode>,
    asset_server: Res<AssetServer>,
    mut shown_paused: Local<bool>,
) {
    // `Time<Virtual>` changes every frame, so compare against what the icon last showed instead.
    if time.is_paused() == *shown_paused {
        return;
    }
    *shown_paused = time.is_paused();
    let path = if time.is_paused() { PLAY_ICON } else { PAUSE_ICON };
    for children in &buttons {
        for child in children.iter() {
            if let Ok(mut icon) = icons.get_mut(child) {
                icon.image = asset_server.load(path);
            }
        }
    }
}
