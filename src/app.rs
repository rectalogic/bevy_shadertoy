use bevy::prelude::*;

use crate::{
    component::ShadertoyPlugin,
    loader::LoaderPlugin,
    material::ShadertoyMaterialPlugin,
    model::{ShaderModel, ShaderModelPlugin},
};

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ShaderModelPlugin,
            LoaderPlugin,
            ShadertoyPlugin,
            ShadertoyMaterialPlugin,
        ));
    }

    fn finish(&self, app: &mut App) {
        if let Some(path) = std::env::args().nth(1) {
            let _ = app
                .world()
                .resource::<AssetServer>()
                .load::<ShaderModel>(path);
        }
    }
}
