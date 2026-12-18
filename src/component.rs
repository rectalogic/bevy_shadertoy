use std::collections::VecDeque;

use crate::material::{ShadertoyMaterial, ShadertoyUniforms};
use bevy::{
    asset::RenderAssetUsages,
    camera::{RenderTarget, visibility::RenderLayers},
    ecs::bevy_error,
    image::TextureFormatPixelInfo,
    mesh::PrimitiveTopology,
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureViewDescriptor, TextureViewDimension,
    },
    window::{PrimaryWindow, WindowResized},
};

pub struct ShadertoyPlugin;

impl Plugin for ShadertoyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                resize_render_buffers,
                update_uniforms,
                postprocess_images.run_if(on_message::<AssetEvent<Image>>),
            ),
        )
        .add_observer(on_insert_shadertoy);
    }
}

#[derive(Default, Copy, Clone)]
pub enum ImageType {
    #[default]
    Texture,
    CubeMap,
}

impl TryFrom<&str> for ImageType {
    type Error = BevyError;

    fn try_from(value: &str) -> Result<Self> {
        match value {
            "texture" => Ok(ImageType::Texture),
            "cubemap" => Ok(ImageType::CubeMap),
            _ => Err(bevy_error!("Unsupported image type {}", value)),
        }
    }
}

#[derive(Component, Default, Clone)]
pub struct Channel {
    pub image: Handle<Image>,
    pub cubemap: Option<[Handle<Image>; 6]>,
    pub r#type: ImageType,
    pub vflip: bool,
}

#[derive(Component, Default, Clone)]
pub struct Shadertoy {
    pub shader: String,
    pub common: Option<String>,
    pub channels: [Option<Channel>; 4],
}

#[derive(Component, Default, Copy, Clone)]
pub struct BufferedRender;

#[derive(Component, Clone)]
#[relationship(relationship_target = CameraView)]
struct ViewOf(Entity);

#[derive(Component, Clone)]
#[relationship_target(relationship = ViewOf, linked_spawn)]
struct CameraView(Entity);

fn postprocess_images(
    mut commands: Commands,
    channels: Query<(Entity, &Channel)>,
    mut images: ResMut<Assets<Image>>,
) {
    for (channel_entity, channel) in &channels {
        match channel.r#type {
            ImageType::Texture => {
                let Some(mut image) = images.get_mut(&channel.image) else {
                    continue;
                };
                if channel.vflip {
                    vflip_image(&mut image);
                }
                commands.entity(channel_entity).despawn();
            }
            ImageType::CubeMap => {
                if cubemap_image(channel, &mut images) {
                    commands.entity(channel_entity).despawn();
                }
            }
        }
    }
}

fn cubemap_image(channel: &Channel, images: &mut Assets<Image>) -> bool {
    let Some(ref cubemap_images) = channel.cubemap else {
        return false;
    };
    let cubemap_images: Option<Vec<&Image>> = cubemap_images
        .iter()
        .map(|handle| images.get(handle))
        .collect();
    let Some(cubemap_images) = cubemap_images else {
        return false;
    };
    match create_cubemap(cubemap_images.try_into().expect("6 images")) {
        Ok(cubemap) => {
            if let Err(e) = images.insert(&channel.image, cubemap) {
                error!("Failed to insert cubemap: {e}");
            }
        }
        Err(e) => {
            error!("Failed to create cubemap: {e}");
        }
    };
    true
}

fn create_cubemap(faces: [&Image; 6]) -> Result<Image> {
    let first = faces[0];

    let width = first.texture_descriptor.size.width;
    let height = first.texture_descriptor.size.height;
    let format = first.texture_descriptor.format;

    if width != height {
        return Err("Cubemap faces must be square".into());
    }

    let mut data = Vec::new();

    for (index, face) in faces.iter().enumerate() {
        let desc = &face.texture_descriptor;

        if desc.size.width != width
            || desc.size.height != height
            || desc.size.depth_or_array_layers != 1
            || desc.dimension != TextureDimension::D2
            || desc.format != format
        {
            return Err(bevy_error!(
                "Cubemap face {} has incompatible dimensions or format",
                index
            ));
        }

        let pixels = face
            .data
            .as_ref()
            .ok_or_else(|| bevy_error!("Face {} has no CPU pixel data", index))?;

        data.extend_from_slice(pixels);
    }

    let mut cubemap = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );

    // Interpret the six array layers as a cubemap.
    cubemap.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });

    // Preserve the sampler configuration.
    cubemap.sampler = first.sampler.clone();

    Ok(cubemap)
}

fn vflip_image(image: &mut Image) {
    let pixel_size = image
        .texture_descriptor
        .format
        .pixel_size()
        .expect("Unsupported texture format");

    let width = image.width() as usize;
    let height = image.height() as usize;

    let row_size = width * pixel_size;
    let data = image.data.as_mut().expect("Image has no CPU data");

    for y in 0..height / 2 {
        let top = y * row_size;
        let bottom = (height - 1 - y) * row_size;

        for x in 0..row_size {
            data.swap(top + x, bottom + x);
        }
    }
}

#[expect(clippy::too_many_arguments)]
fn on_insert_shadertoy(
    event: On<Insert<Shadertoy>>,
    shadertoys: Query<(&Shadertoy, &RenderLayers)>,
    images: Res<Assets<Image>>,
    mut shaders: ResMut<Assets<Shader>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ShadertoyMaterial>>,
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
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3]; 3]);
            meshes.add(mesh)
        })
        .clone();

    let (shadertoy, layers) = shadertoys.get(event.entity)?;
    // XXX handle errors, insert UI message
    let shader = shaders.add(ShadertoyMaterial::load_shader(shadertoy)?);

    let now = time::UtcDateTime::now();
    let channel_resolutions: [Vec3; 4] = shadertoy
        .channels
        .iter()
        .map(|channel| {
            if let Some(Channel { image: handle, .. }) = channel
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
        channel
            .as_ref()
            .and_then(|c| (matches!(c.r#type, ImageType::Texture)).then_some(c.image.clone()))
    }

    fn cube(channel: &Option<Channel>) -> Option<Handle<Image>> {
        channel
            .as_ref()
            .and_then(|c| (matches!(c.r#type, ImageType::CubeMap)).then_some(c.image.clone()))
    }

    let material = ShadertoyMaterial {
        fragment_shader: shader,
        i_channel_tex0: tex(&shadertoy.channels[0]),
        i_channel_tex1: tex(&shadertoy.channels[1]),
        i_channel_tex2: tex(&shadertoy.channels[2]),
        i_channel_tex3: tex(&shadertoy.channels[3]),
        i_channel_cube0: cube(&shadertoy.channels[0]),
        i_channel_cube1: cube(&shadertoy.channels[1]),
        i_channel_cube2: cube(&shadertoy.channels[2]),
        i_channel_cube3: cube(&shadertoy.channels[3]),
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

    commands.spawn((
        Mesh2d(mesh),
        MeshMaterial2d(materials.add(material)),
        layers.clone(),
        ViewOf(event.entity),
    ));
    Ok(())
}

fn update_uniforms(
    shadertoys: Query<&MeshMaterial2d<ShadertoyMaterial>>,
    time: Res<Time>,
    mut frame_timestamps: Local<VecDeque<f32>>,
    window: Single<&Window, With<PrimaryWindow>>,
    buttons: Res<ButtonInput<MouseButton>>,
    gamepads: Query<&Gamepad>,
    mut materials: ResMut<Assets<ShadertoyMaterial>>,
) {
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
    for shadertoy in &shadertoys {
        if let Some(mut material) = materials.get_mut(&shadertoy.0) {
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
    targets: Query<&RenderTarget, With<BufferedRender>>,
    mut images: ResMut<Assets<Image>>,
) {
    if resize_reader.read().count() > 0 {
        let size = window.physical_size();
        for handle in targets.iter().filter_map(|target| target.as_image()) {
            if let Some(image) = images.get(handle) {
                if image.size() == size {
                    continue;
                };
            } else {
                continue;
            };

            if let Some(mut image) = images.get_mut(handle) {
                image.resize(Extent3d {
                    width: size.x,
                    height: size.y,
                    ..default()
                });
            }
        }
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
