use std::collections::VecDeque;

use crate::material::{ShadertoyMaterial, ShadertoyUniforms};
use bevy::{
    asset::RenderAssetUsages, ecs::template::TemplateContext, mesh::PrimitiveTopology, prelude::*,
    window::PrimaryWindow,
};

pub struct ShadertoyPlugin;

impl Plugin for ShadertoyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update);
    }
}

#[derive(SceneComponent, Clone, Default)]
#[scene(ShadertoyProps)]
pub struct Shadertoy;

#[derive(Default)]
pub struct ShadertoyProps {
    pub shader: String,
    pub i_channels: [Option<Handle<Image>>; 4],
}

impl Shadertoy {
    fn scene(props: ShadertoyProps) -> Box<dyn Scene> {
        // 3-vertex dummy mesh (drives the fullscreen triangle vertex shader)
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3]; 3]);

        match ShadertoyMaterial::load_shader(&props.shader) {
            Ok(shader) => {
                let template_closure = move |ctx: &mut TemplateContext| {
                    let now = time::UtcDateTime::now();
                    let images = ctx.resource::<Assets<Image>>();
                    let channel_resolutions: [Vec3; 4] = props
                        .i_channels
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
                        .expect("array 4");
                    let shader = ctx.resource_mut::<Assets<Shader>>().add(shader.clone());
                    let material = ShadertoyMaterial {
                        fragment_shader: shader,
                        i_channel0: props.i_channels[0].clone(),
                        i_channel1: props.i_channels[1].clone(),
                        i_channel2: props.i_channels[2].clone(),
                        i_channel3: props.i_channels[3].clone(),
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
                    let handle = ctx
                        .resource_mut::<Assets<ShadertoyMaterial>>()
                        .add(material);
                    Ok(MeshMaterial2d(handle))
                };

                bsn! {
                    Mesh2d(asset_value(mesh))
                    template(template_closure)
                }
                .into()
            }
            Err(e) => {
                error!("Failed to load shader: {e:?}");
                //XXX render fullscreen UI label with error
                bsn! {}.into()
            }
        }
    }
}

fn update(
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
            material.uniforms.i_resolution =
                Vec3::new(window.resolution.width(), window.resolution.height(), 1.0);
            material.uniforms.i_time = now;
            material.uniforms.i_time_delta = time.delta_secs();
            material.uniforms.i_frame += 1;

            frame_timestamps.push_back(now);
            while frame_timestamps.front().is_some_and(|&t| now - t >= 1.0) {
                frame_timestamps.pop_front();
            }
            material.uniforms.i_frame_rate = frame_timestamps.len() as f32;

            if let Some(cursor) = window.cursor_position() {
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
