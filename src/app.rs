use bevy::prelude::*;

use crate::{
    component::{Shadertoy, ShadertoyPlugin},
    material::ShadertoyMaterialPlugin,
};

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((ShadertoyPlugin, ShadertoyMaterialPlugin))
            .add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands) {
    let shader = "
    void mainImage(out vec4 fragColor, in vec2 fragCoord)
    {
        vec2 uv = fragCoord / iResolution.xy;

        vec3 col = 0.5 + 0.5 * cos(
            iTime + uv.xyx + vec3(0.0, 2.0, 4.0)
        );

        fragColor = vec4(col, 1.0);
    }
    ";
    commands.spawn_scene_list(bsn_list! {
        Camera2d
        --
        @Shadertoy {
            @shader: shader
        }
    })
}
