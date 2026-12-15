use bevy::{
    asset::{UnapprovedPathMode, io::web::WebAssetPlugin},
    prelude::*,
};
use shadertoy::AppPlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: (640, 480).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    unapproved_path_mode: UnapprovedPathMode::Allow,
                    ..default()
                })
                .set(WebAssetPlugin {
                    silence_startup_warning: true,
                }),
            AppPlugin,
        ))
        .run();
}
