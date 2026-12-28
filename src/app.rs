use bevy::{color::palettes::css, ecs::bevy_error, prelude::*};

use crate::{
    keyboard::{KeyboardPlugin, KeyboardTexture},
    loader::{LoaderPlugin, MainShader, cleanup},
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
        ))
        .add_systems(Startup, setup.pipe(error_handler));
    }
}

#[derive(Resource, Clone, Debug)]
pub struct ShaderHandle(pub Handle<ShaderModel>);

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) -> Result {
    commands.spawn(Camera2d);
    if let Some(path) = std::env::args().nth(1) {
        commands.insert_resource(ShaderHandle(asset_server.load::<ShaderModel>(path)));
        Ok(())
    } else {
        Err(bevy_error!("Specify shader JSON argument"))
    }
}

pub fn error_handler(
    result: In<Result>,
    mut commands: Commands,
    main_shaders: Query<Entity, With<MainShader>>,
    keyboard_texture: Option<ResMut<KeyboardTexture>>,
) {
    let Err(err) = result.0 else {
        return;
    };
    cleanup(&mut commands, &main_shaders, &keyboard_texture);
    let message = err.to_string();
    commands.spawn_scene(bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceAround,
            align_items: AlignItems::Center,
        }
        BackgroundColor(css::RED)
        Text(message)
        TextLayout::new(Justify::Left, LineBreak::WordOrCharacter)
    });
}
