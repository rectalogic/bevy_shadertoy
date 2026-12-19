use std::{array, path::PathBuf};

use crate::{
    app::ShaderHandle,
    image_processor::ImageProcessor,
    model::{RenderPass, ShaderModel},
    renderer::{BufferedRender, Channel, ImageType, RenderPassRenderer},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::{ImageRenderTarget, RenderTarget, visibility::RenderLayers},
    image::{ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::TextureFormat,
    window::PrimaryWindow,
};

pub struct LoaderPlugin;

impl Plugin for LoaderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            spawn_shader.run_if(on_message::<AssetEvent<ShaderModel>>),
        );
    }
}

#[derive(Component, Clone)]
#[relationship(relationship_target = MainShader)]
pub struct ShaderOf(Entity);

#[derive(Component, Clone)]
#[relationship_target(relationship = ShaderOf, linked_spawn)]
pub struct MainShader(Vec<Entity>);

fn spawn_shader(
    mut shader_handle: ResMut<ShaderHandle>,
    shader_models: Res<Assets<ShaderModel>>,
    main_shaders: Query<Entity, With<MainShader>>,
    mut commands: Commands,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
) -> Result<()> {
    let Some(ref handle) = shader_handle.0 else {
        return Ok(());
    };
    let Some(shader) = shader_models.get(handle) else {
        return Ok(());
    };
    shader_handle.0 = None;
    for e in main_shaders {
        commands.entity(e).despawn();
    }

    window.title = shader.info.name.clone();
    let window_size = window.physical_size();

    let main_renderpass = shader
        .renderpass
        .iter()
        .find(|&renderpass| renderpass.r#type == "image")
        .ok_or("No main shader")?;

    let common_glsl = shader
        .renderpass
        .iter()
        .find(|&renderpass| renderpass.r#type == "common")
        .map(|renderpass| &renderpass.code)
        .cloned();

    let mut renderpass_output_ids: HashMap<&String, Option<Channel>> = shader
        .renderpass
        .iter()
        .filter_map(|renderpass| renderpass.outputs.first().map(|o| (&o.id, None)))
        .collect();

    let inputs: HashMap<String, (Channel, Option<ImageProcessor>)> = shader
        .renderpass
        .iter()
        .flat_map(|renderpass| renderpass.inputs.iter())
        .filter_map(|input| {
            let format = if input.sampler.srgb {
                TextureFormat::Rgba8UnormSrgb
            } else {
                TextureFormat::Rgba8Unorm
            };
            let image_type = ImageType::try_from(input.r#type.as_str()).ok()?;
            let channel = if let Some(output_channel) = renderpass_output_ids.get_mut(&input.id) {
                if matches!(image_type, ImageType::CubeMap) {
                    return None;
                };
                match output_channel {
                    None => {
                        let mut image =
                            Image::new_target_texture(window_size.x, window_size.y, format, None);
                        if let Ok(sampler) = input.sampler.clone().try_into() {
                            image.sampler = ImageSampler::Descriptor(sampler);
                        }
                        let channel = Channel {
                            image: images.add(image),
                            r#type: image_type,
                        };
                        *output_channel = Some(channel.clone());
                        Some((channel, None))
                    }
                    Some(channel) => Some((channel.clone(), None)),
                }
            } else {
                let sampler = input.sampler.clone().try_into().ok();
                match image_type {
                    ImageType::Texture => {
                        let image_handle = load_image(
                            format!("https://www.shadertoy.com{}", input.filepath),
                            &asset_server,
                            sampler.clone(),
                            format,
                            RenderAssetUsages::RENDER_WORLD,
                        );
                        Some((
                            Channel {
                                image: image_handle.clone(),
                                r#type: image_type,
                            },
                            //XXX need to track handles, so we don't flip the same loaded url twice - same for cubemaps - need to track urls?
                            input
                                .sampler
                                .vflip
                                .then_some(ImageProcessor::Vflip(image_handle)),
                        ))
                    }
                    ImageType::CubeMap => {
                        let image_handle = images.reserve_handle();
                        Some((
                            Channel {
                                image: image_handle.clone(),
                                r#type: image_type,
                            },
                            Some(ImageProcessor::CubeMap {
                                target: image_handle,
                                faces: array::from_fn(|i| {
                                    let url = if i == 0 {
                                        format!("https://www.shadertoy.com{}", input.filepath)
                                    } else {
                                        let mut path = PathBuf::from(&input.filepath);
                                        let stem =
                                            path.file_stem().unwrap().to_string_lossy().to_string();
                                        let ext =
                                            path.extension().unwrap().to_string_lossy().to_string();
                                        path.set_file_name(format!("{}_{}.{}", stem, i, ext));
                                        format!("https://www.shadertoy.com{}", path.display())
                                    };
                                    load_image(
                                        url,
                                        &asset_server,
                                        sampler.clone(),
                                        format,
                                        RenderAssetUsages::MAIN_WORLD,
                                    )
                                }),
                            }),
                        ))
                    }
                }
            };
            channel.map(|channel| (input.id.clone(), channel))
        })
        .collect();

    commands
        .spawn((
            Camera2d,
            RenderLayers::layer(0),
            build_renderer(main_renderpass, common_glsl.clone(), &inputs),
        ))
        .with_related_entities::<ShaderOf>(|spawner| {
            for (layer, renderpass) in (1usize..).zip(
                shader
                    .renderpass
                    .iter()
                    .filter(|renderpass| renderpass.r#type == "buffer"),
            ) {
                if let Some(output_id) = renderpass.outputs.first().map(|o| &o.id)
                    && let Some((channel, _)) = inputs.get(output_id)
                {
                    spawner.spawn((
                        BufferedRender,
                        RenderLayers::layer(layer),
                        Camera2d,
                        Camera {
                            order: -1, //XXX need to order based on dependencies? if A has B as input, need to render B first
                            ..default()
                        },
                        RenderTarget::Image(ImageRenderTarget {
                            handle: channel.image.clone(),
                            scale_factor: 1.0,
                        }),
                        build_renderer(renderpass, common_glsl.clone(), &inputs),
                    ));
                }
            }
        });

    // Spawn image processors
    commands.spawn_batch(
        inputs
            .into_iter()
            .filter_map(|(_, (_, processor))| processor),
    );

    Ok(())
}

fn load_image(
    url: String,
    asset_server: &Res<AssetServer>,
    sampler: Option<ImageSamplerDescriptor>,
    format: TextureFormat,
    asset_usage: RenderAssetUsages,
) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(move |settings: &mut ImageLoaderSettings| {
            if let Some(sampler) = sampler.clone() {
                settings.texture_format = Some(format);
                settings.sampler = ImageSampler::Descriptor(sampler);
                settings.asset_usage = asset_usage;
            }
        })
        .load::<Image>(url)
}

fn build_renderer(
    renderpass: &RenderPass,
    common_glsl: Option<String>,
    inputs: &HashMap<String, (Channel, Option<ImageProcessor>)>,
) -> RenderPassRenderer {
    let mut channels: [Option<Channel>; 4] = [None, None, None, None];
    for input in &renderpass.inputs {
        channels[input.channel as usize] = inputs.get(&input.id).map(|(c, _)| c).cloned();
    }
    RenderPassRenderer {
        shader: renderpass.code.clone(),
        common: common_glsl,
        channels,
    }
}
