use std::collections::VecDeque;

use crate::material::{ShadertoyMaterial, ShadertoyUniforms};
use bevy::{
    asset::{HandleTemplate, RenderAssetUsages},
    ecs::template::OptionTemplate,
    mesh::PrimitiveTopology,
    prelude::*,
    window::PrimaryWindow,
};

pub struct ShadertoyPlugin;

impl Plugin for ShadertoyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_uniforms)
            .add_observer(on_insert_shadertoy);
    }
}

#[derive(Component, Default, FromTemplate)]
pub struct Shadertoy {
    pub shader: String,
    #[template(OptionTemplate<HandleTemplate<Image>>)]
    pub i_channel0: Option<Handle<Image>>,
    #[template(OptionTemplate<HandleTemplate<Image>>)]
    pub i_channel1: Option<Handle<Image>>,
    #[template(OptionTemplate<HandleTemplate<Image>>)]
    pub i_channel2: Option<Handle<Image>>,
    #[template(OptionTemplate<HandleTemplate<Image>>)]
    pub i_channel3: Option<Handle<Image>>,
}

fn on_insert_shadertoy(
    event: On<Insert<Shadertoy>>,
    shadertoys: Query<&Shadertoy>,
    images: Res<Assets<Image>>,
    mut shaders: ResMut<Assets<Shader>>,
    mut commands: Commands,
) -> Result {
    // 3-vertex dummy mesh (drives the fullscreen triangle vertex shader)
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3]; 3]);

    // XXX handle errors, insert UI message
    let shadertoy = shadertoys.get(event.entity)?;
    let shader = ShadertoyMaterial::load_shader(&shadertoy.shader)?;

    let now = time::UtcDateTime::now();
    let channel_resolutions: [Vec3; 4] = [
        &shadertoy.i_channel0,
        &shadertoy.i_channel1,
        &shadertoy.i_channel2,
        &shadertoy.i_channel3,
    ]
    .iter()
    .map(|channel| {
        if let Some(handle) = channel
            && let Some(image) = images.get(handle)
        {
            (image.size_f32(), 1.0).into()
        } else {
            Vec3::ZERO
        }
    })
    .collect::<Vec<Vec3>>()
    .try_into()
    .expect("length 4");

    let shader = shaders.add(shader);
    let material = ShadertoyMaterial {
        fragment_shader: shader,
        i_channel0: shadertoy.i_channel0.clone(),
        i_channel1: shadertoy.i_channel1.clone(),
        i_channel2: shadertoy.i_channel2.clone(),
        i_channel3: shadertoy.i_channel3.clone(),
        uniforms: ShadertoyUniforms {
            i_channel_resolution: channel_resolutions,
            i_date: Vec4::new(
                now.year() as f32,
                now.month() as u8 as f32,
                now.day() as f32,
                now.time().hour() as f32 * 60. * 60.
                    + now.time().minute() as f32 * 60.
                    + now.time().second() as f32,
            ),
            ..default()
        },
    };

    commands.entity(event.entity).apply_scene(bsn! {
        Mesh2d(asset_value(mesh))
        MeshMaterial2d::<ShadertoyMaterial>(asset_value(material))
    });
    Ok(())
}

fn update_uniforms(
    shadertoys: Query<&MeshMaterial2d<ShadertoyMaterial>>,
    time: Res<Time>,
    mut frame_timestamps: Local<VecDeque<f32>>,
    window: Single<&Window, With<PrimaryWindow>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut materials: ResMut<Assets<ShadertoyMaterial>>,
) {
    let now = time.elapsed_secs();
    for shadertoy in &shadertoys {
        if let Some(mut material) = materials.get_mut(&shadertoy.0) {
            // gl_FragCoord is physical pixels, so i_resolution should be too
            material.uniforms.i_resolution = Vec3::new(
                window.resolution.physical_width() as f32,
                window.resolution.physical_height() as f32,
                1.0,
            );
            material.uniforms.i_time = now;
            material.uniforms.i_time_delta = time.delta_secs();
            material.uniforms.i_frame += 1;

            frame_timestamps.push_back(now);
            while frame_timestamps.front().is_some_and(|&t| now - t >= 1.0) {
                frame_timestamps.pop_front();
            }
            material.uniforms.i_frame_rate = frame_timestamps.len() as f32;

            if let Some(cursor) = window.physical_cursor_position() {
                if buttons.just_pressed(MouseButton::Left) {
                    material.uniforms.i_mouse.z = cursor.x;
                    material.uniforms.i_mouse.w = cursor.y;
                }
                if buttons.pressed(MouseButton::Left) {
                    material.uniforms.i_mouse.x = cursor.x;
                    material.uniforms.i_mouse.y = cursor.y;
                } else {
                    material.uniforms.i_mouse.z = -material.uniforms.i_mouse.z.abs();
                    material.uniforms.i_mouse.w = -material.uniforms.i_mouse.w.abs();
                }
            }
        }
    }
}
