use bevy::prelude::*;

use crate::fullscreen::FullscreenPlugin;

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FullscreenPlugin);
    }
}
