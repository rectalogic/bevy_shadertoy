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
            app.insert_resource(ShaderHandle(Some(
                app.world()
                    .resource::<AssetServer>()
                    .load::<ShaderModel>(path),
            )));
        }
    }
}

#[derive(Resource, Clone, Debug)]
pub struct ShaderHandle(pub Option<Handle<ShaderModel>>);
