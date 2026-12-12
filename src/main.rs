use bevy::prelude::*;
use shadertoy::AppPlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: (640, 480).into(),
                    ..default()
                }),
                ..default()
            }),
            AppPlugin,
        ))
        .run();
}
