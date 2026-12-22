use bevy::prelude::*;

use crate::{
    keyboard::KeyboardPlugin,
    loader::LoaderPlugin,
    material::ShadertoyMaterialPlugin,
    model::{ShaderModel, ShaderModelPlugin},
    renderer::RenderPassRendererPlugin,
};

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ShaderModelPlugin,
            LoaderPlugin,
            RenderPassRendererPlugin,
            ShadertoyMaterialPlugin,
            KeyboardPlugin,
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
