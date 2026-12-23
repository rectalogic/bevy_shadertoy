use std::{collections::VecDeque, mem::DropGuard};

use crate::{
    image_processor::ImageProcessorPlugin,
    material::{ShadertoyMaterial, ShadertoyUniforms},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::RenderTarget,
    mesh::PrimitiveTopology,
    prelude::*,
    render::render_resource::Extent3d,
    window::{PrimaryWindow, WindowResized},
};

pub struct RenderPassRendererPlugin;

impl Plugin for RenderPassRendererPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ImageProcessorPlugin)
            .add_systems(Update, (resize_render_buffers, update_uniforms))
            .add_observer(on_insert_renderer);
    }
}

#[derive(Clone)]
pub enum Channel {
    Texture(Handle<Image>),
    CubeMap(Handle<Image>),
    Keyboard(Handle<Image>),
    RenderTexture(SwapChain),
}

#[derive(Component, Clone, Debug)]
pub struct SwapChain {
    screenbuffer: Handle<Image>,
    backbuffer: Handle<Image>,
}

impl SwapChain {
    pub fn new(screenbuffer: Handle<Image>, backbuffer: Handle<Image>) -> Self {
        Self {
            screenbuffer,
            backbuffer,
        }
    }

    pub fn screenbuffer(&self, swap: bool) -> &Handle<Image> {
        if swap {
            &self.backbuffer
        } else {
            &self.screenbuffer
        }
    }

    pub fn backbuffer(&self, swap: bool) -> &Handle<Image> {
        if swap {
            &self.screenbuffer
        } else {
            &self.backbuffer
        }
    }
}

#[derive(Component, Default, Clone)]
pub struct RenderPassRenderer {
    pub shader: String,
    pub common: Option<String>,
    pub channels: [Option<Channel>; 4],
    /// Buffer passes render into a texture that is later sampled with
    /// `texelFetch`, so they must not have their y coordinate flipped.
    pub is_buffer: bool,
}

fn on_insert_renderer(
    event: On<Insert<RenderPassRenderer>>,
    renderers: Query<&RenderPassRenderer>,
    images: Res<Assets<Image>>,
    mut shaders: ResMut<Assets<Shader>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mesh_handle: Local<Option<Handle<Mesh>>>,
    mut commands: Commands,
) -> Result {
    // Use a shared Mesh handle to avoid Bevy issue
    let mesh = mesh_handle
        .get_or_insert_with(|| {
            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            );
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_POSITION,
                vec![[-1.0, 1.0, 0.0], [-1.0, -3.0, 0.0], [3.0, 1.0, 0.0]],
            );
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_UV_0,
                vec![[0.0, 0.0], [0.0, 2.0], [2.0, 0.0]],
            );
            meshes.add(mesh)
        })
        .clone();

    let renderer = renderers.get(event.entity)?;
    // XXX handle errors, insert UI message
    let shader = shaders.add(ShadertoyMaterial::load_shader(renderer)?);

    let now = time::UtcDateTime::now();
    let channel_resolutions: [Vec3; 4] = renderer
        .channels
        .iter()
        .map(|channel| {
            if let Some(
                Channel::Texture(handle)
                | Channel::CubeMap(handle)
                | Channel::Keyboard(handle)
                | Channel::RenderTexture(SwapChain {
                    backbuffer: handle, ..
                }),
            ) = channel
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

    fn tex(channel: &Option<Channel>) -> Option<Handle<Image>> {
        if let Some(
            Channel::Texture(handle)
            | Channel::Keyboard(handle)
            | Channel::RenderTexture(SwapChain {
                backbuffer: handle, ..
            }),
        ) = channel
        {
            Some(handle.clone())
        } else {
            None
        }
    }

    fn rendertex(channel: &Option<Channel>) -> Option<SwapChain> {
        if let Some(Channel::RenderTexture(render_textures)) = channel {
            Some(render_textures.clone())
        } else {
            None
        }
    }

    fn cube(channel: &Option<Channel>) -> Option<Handle<Image>> {
        if let Some(Channel::CubeMap(handle)) = channel {
            Some(handle.clone())
        } else {
            None
        }
    }

    let material = ShadertoyMaterial {
        fragment_shader: shader,
        i_channel_tex0: tex(&renderer.channels[0]),
        i_channel_tex1: tex(&renderer.channels[1]),
        i_channel_tex2: tex(&renderer.channels[2]),
        i_channel_tex3: tex(&renderer.channels[3]),
        i_channel_cube0: cube(&renderer.channels[0]),
        i_channel_cube1: cube(&renderer.channels[1]),
        i_channel_cube2: cube(&renderer.channels[2]),
        i_channel_cube3: cube(&renderer.channels[3]),
        i_channel_swapchain0: rendertex(&renderer.channels[0]),
        i_channel_swapchain1: rendertex(&renderer.channels[1]),
        i_channel_swapchain2: rendertex(&renderer.channels[2]),
        i_channel_swapchain3: rendertex(&renderer.channels[3]),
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
        Mesh2d(mesh)
        MeshMaterial2d::<ShadertoyMaterial>(asset_value(material))
    });

    Ok(())
}

#[expect(clippy::too_many_arguments)]
fn update_uniforms(
    shadertoy_materials: Query<&MeshMaterial2d<ShadertoyMaterial>>,
    time: Res<Time>,
    mut frame_timestamps: Local<VecDeque<f32>>,
    window: Single<&Window, With<PrimaryWindow>>,
    buttons: Res<ButtonInput<MouseButton>>,
    gamepads: Query<&Gamepad>,
    mut materials: ResMut<Assets<ShadertoyMaterial>>,
    q_render_textures: Query<(&SwapChain, &mut RenderTarget)>,
    swap_rendertextures: Local<bool>,
) {
    let swap = *swap_rendertextures;
    let _swap = DropGuard::new(swap_rendertextures, |mut s| *s = !*s);

    let now = time.elapsed_secs();
    // gl_FragCoord is physical pixels, so i_resolution should be too
    let resolution = Vec3::new(
        window.resolution.physical_width() as f32,
        window.resolution.physical_height() as f32,
        1.0,
    );
    frame_timestamps.push_back(now);
    while frame_timestamps.front().is_some_and(|&t| now - t >= 1.0) {
        frame_timestamps.pop_front();
    }
    let frame_rate = frame_timestamps.len() as f32;
    let gamepad = gamepads.iter().next();

    for (render_textures, mut render_target) in q_render_textures {
        if let RenderTarget::Image(target) = render_target.as_mut() {
            target.handle = render_textures.backbuffer(swap).clone();
        }
    }

    for shadertoy_material in &shadertoy_materials {
        if let Some(mut material) = materials.get_mut(&shadertoy_material.0) {
            if let Some(chain) = &material.i_channel_swapchain0 {
                material.i_channel_tex0 = Some(chain.screenbuffer(swap).clone());
            }
            if let Some(chain) = &material.i_channel_swapchain1 {
                material.i_channel_tex1 = Some(chain.screenbuffer(swap).clone());
            }
            if let Some(chain) = &material.i_channel_swapchain2 {
                material.i_channel_tex2 = Some(chain.screenbuffer(swap).clone());
            }
            if let Some(chain) = &material.i_channel_swapchain3 {
                material.i_channel_tex3 = Some(chain.screenbuffer(swap).clone());
            }

            material.uniforms.i_resolution = resolution;
            material.uniforms.i_time = now;
            material.uniforms.i_time_delta = time.delta_secs();
            material.uniforms.i_frame += 1;
            material.uniforms.i_frame_rate = frame_rate;

            let cursor_info = if let Some(cursor) = window.physical_cursor_position() {
                Some((
                    cursor,
                    buttons.just_pressed(MouseButton::Left),
                    buttons.pressed(MouseButton::Left),
                ))
            } else {
                gamepad.map(|gamepad| {
                    (
                        ((gamepad.left_stick() + 1.0) / 2.0 * vec2(1.0, -1.0)) * resolution.xy(),
                        gamepad.just_pressed(GamepadButton::LeftThumb),
                        gamepad.pressed(GamepadButton::LeftThumb),
                    )
                })
            };

            if let Some((cursor, just_pressed, pressed)) = cursor_info {
                if just_pressed {
                    material.uniforms.i_mouse.z = cursor.x;
                    material.uniforms.i_mouse.w = cursor.y;
                }
                if pressed {
                    material.uniforms.i_mouse.x = cursor.x;
                    material.uniforms.i_mouse.y = cursor.y;
                } else {
                    material.uniforms.i_mouse.z = -material.uniforms.i_mouse.z.abs();
                    material.uniforms.i_mouse.w = -material.uniforms.i_mouse.w.abs();
                }
            };

            if let Some(gamepad) = gamepad {
                material.uniforms.i_gamepad.stick[0] = stick(gamepad, GamepadButton::LeftThumb);
                material.uniforms.i_gamepad.stick[1] = stick(gamepad, GamepadButton::RightThumb);
                material.uniforms.i_gamepad.buttons = vec4(
                    bool(gamepad.pressed(GamepadButton::South)),
                    bool(gamepad.pressed(GamepadButton::East)),
                    bool(gamepad.pressed(GamepadButton::West)),
                    bool(gamepad.pressed(GamepadButton::North)),
                );
                material.uniforms.i_gamepad.bumper = vec2(
                    bool(gamepad.pressed(GamepadButton::LeftTrigger2)),
                    bool(gamepad.pressed(GamepadButton::RightTrigger2)),
                );
                material.uniforms.i_gamepad.trigger = vec2(
                    bool(gamepad.pressed(GamepadButton::LeftTrigger)),
                    bool(gamepad.pressed(GamepadButton::RightTrigger)),
                );
                material.uniforms.i_gamepad.dpad = vec4(
                    bool(gamepad.pressed(GamepadButton::DPadUp)),
                    bool(gamepad.pressed(GamepadButton::DPadDown)),
                    bool(gamepad.pressed(GamepadButton::DPadLeft)),
                    bool(gamepad.pressed(GamepadButton::DPadRight)),
                );
                material.uniforms.i_gamepad.controls = vec2(
                    bool(gamepad.pressed(GamepadButton::Start)),
                    bool(gamepad.pressed(GamepadButton::Select)),
                );
                material.uniforms.i_gamepad.home = bool(gamepad.pressed(GamepadButton::Mode));
                material.uniforms.i_gamepad.connected = 1.0;
            } else {
                material.uniforms.i_gamepad.connected = 1.0;
            }
        }
    }
}

fn resize_render_buffers(
    mut resize_reader: MessageReader<WindowResized>,
    window: Single<&Window, With<PrimaryWindow>>,
    render_textures: Query<&SwapChain>,
    mut images: ResMut<Assets<Image>>,
) {
    if resize_reader.read().count() > 0 {
        let size = window.physical_size();
        for render_texture in render_textures.iter() {
            resize(size, render_texture.screenbuffer(false), &mut images);
            resize(size, render_texture.backbuffer(false), &mut images);
        }
    }
}

fn resize(size: UVec2, handle: &Handle<Image>, images: &mut Assets<Image>) {
    if let Some(image) = images.get(handle)
        && image.size() == size
    {
        return;
    };

    if let Some(mut image) = images.get_mut(handle) {
        image.resize(Extent3d {
            width: size.x,
            height: size.y,
            ..default()
        });
    }
}

fn bool(b: bool) -> f32 {
    if b { 1.0 } else { 0.0 }
}

fn stick(gamepad: &Gamepad, button: GamepadButton) -> Vec4 {
    let stick = match button {
        GamepadButton::LeftThumb => gamepad.left_stick(),
        GamepadButton::RightThumb => gamepad.right_stick(),
        _ => unreachable!(),
    };
    Vec4::from((stick, bool(gamepad.pressed(button)), 0.0))
}
