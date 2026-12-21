use bevy::{
    asset::{AssetMetaCheck, UnapprovedPathMode, io::web::WebAssetPlugin},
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
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WebAssetPlugin {
                    silence_startup_warning: true,
                }),
            AppPlugin,
        ))
        .run();
}
