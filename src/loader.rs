use std::{
    array,
    hash::BuildHasher,
    iter,
    path::{Path, PathBuf},
};

use crate::{
    app::{ShaderHandle, error_handler},
    image_processor::ImageProcessor,
    keyboard::KeyboardTexture,
    model::{RenderPass, RenderPassInput, Sampler, ShaderModel},
    renderer::{Channel, RenderPassRenderer, SwapChain},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::{ImageRenderTarget, RenderTarget, visibility::RenderLayers},
    ecs::bevy_error,
    image::{ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    platform::collections::{HashMap, hash_map::Entry},
    prelude::*,
    render::render_resource::TextureFormat,
    window::PrimaryWindow,
};

pub struct LoaderPlugin;

impl Plugin for LoaderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            spawn_shader
                .pipe(error_handler)
                .run_if(on_message::<AssetEvent<ShaderModel>>),
        );
    }
}

#[derive(Component, Clone)]
#[relationship(relationship_target = MainShader)]
pub struct ShaderOf(Entity);

#[derive(Component, Clone)]
#[relationship_target(relationship = ShaderOf, linked_spawn)]
pub struct MainShader(Vec<Entity>);

pub fn cleanup(
    commands: &mut Commands,
    main_shaders: &Query<Entity, With<MainShader>>,
    keyboard_texture: &Option<ResMut<KeyboardTexture>>,
) {
    commands.remove_resource::<ShaderHandle>();
    if keyboard_texture.is_some() {
        commands.remove_resource::<KeyboardTexture>();
    }
    for e in main_shaders {
        commands.entity(e).despawn();
    }
}

#[expect(clippy::too_many_arguments)]
fn spawn_shader(
    shader_handle: Option<ResMut<ShaderHandle>>,
    shader_models: Res<Assets<ShaderModel>>,
    main_shaders: Query<Entity, With<MainShader>>,
    mut commands: Commands,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    keyboard_texture: Option<ResMut<KeyboardTexture>>,
    asset_server: Res<AssetServer>,
) -> Result {
    let Some(ref handle) = shader_handle else {
        return Ok(());
    };
    let Some(shader) = shader_models.get(&handle.0) else {
        return Ok(());
    };
    cleanup(&mut commands, &main_shaders, &keyboard_texture);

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

    let renderpasses: HashMap<&String, &RenderPass> = shader
        .renderpass
        .iter()
        .filter(|renderpass| renderpass.r#type != "image" && renderpass.r#type != "common")
        .filter_map(|renderpass| {
            renderpass
                .outputs
                .first()
                .map(|output| (&output.id, renderpass))
        })
        .collect();

    let mut external_inputs =
        HashMap::<(&String, &Sampler), (Channel, Option<ImageProcessor>)>::new();
    for input in shader.renderpass.iter().flat_map(|renderpass| {
        renderpass
            .inputs
            .iter()
            .filter(|input| !renderpasses.contains_key(&input.id))
    }) {
        let hash_id = external_inputs.hasher().hash_one(&input.sampler);
        match external_inputs.entry((&input.id, &input.sampler)) {
            Entry::Occupied(_) => {}
            Entry::Vacant(entry) => match input.r#type.as_str() {
                "keyboard" => {
                    let keyboard = if let Some(ref texture) = keyboard_texture {
                        texture.0.clone()
                    } else {
                        let texture = images.add(KeyboardTexture::new_image());
                        commands.insert_resource(KeyboardTexture(texture.clone()));
                        texture
                    };
                    entry.insert((Channel::Keyboard(keyboard), None));
                }
                "texture" => {
                    entry.insert(load_external_texture(
                        &input.filepath,
                        &input.sampler,
                        &asset_server,
                        hash_id,
                    )?);
                }
                "cubemap" => {
                    entry.insert(load_external_cubemap(
                        &input.filepath,
                        &input.sampler,
                        &asset_server,
                        &images,
                    )?);
                }
                t => return Err(bevy_error!("Unsupported input type {}", t)),
            },
        }
    }

    let mut renderpass_output_descriptors = HashMap::<&String, &RenderPassInput>::new();
    for (input_id, input) in shader.renderpass.iter().flat_map(|renderpass| {
        renderpass.inputs.iter().filter_map(|input| {
            renderpasses
                .contains_key(&input.id)
                .then_some((&input.id, input))
        })
    }) {
        match renderpass_output_descriptors.entry(input_id) {
            Entry::Occupied(entry) => {
                if entry.get().sampler != input.sampler {
                    return Err(bevy_error!(
                        "Renderpass output {input_id} has multiple incompatible samplers"
                    ));
                }
            }
            Entry::Vacant(entry) => {
                entry.insert(input);
            }
        }
    }
    let renderpass_outputs = renderpasses
        .iter()
        .map(|(&id, &renderpass)| {
            if renderpass.r#type != "buffer" {
                return Err(bevy_error!(
                    "Unsupported renderpass type {}",
                    renderpass.r#type
                ));
            }
            let input = *renderpass_output_descriptors
                .get(id)
                .ok_or(bevy_error!("Missing renderpass input {} sampler", id))?;
            if "texture" != input.r#type.as_str() {
                return Err(bevy_error!("Unsupported renderpass type {}", input.r#type));
            };
            // Shadertoy buffers are RGBA32F (C4F32)
            let mut image = Image::new_target_texture(
                window_size.x,
                window_size.y,
                TextureFormat::Rgba32Float,
                None,
            );
            image.sampler = ImageSampler::Descriptor(input.sampler.clone().try_into()?);
            Ok((
                (id, &input.sampler),
                (
                    Channel::RenderTexture(SwapChain::new(
                        images.add(image.clone()),
                        images.add(image),
                    )),
                    None,
                ),
            ))
        })
        .collect::<Result<HashMap<(&String, &Sampler), (Channel, Option<ImageProcessor>)>>>()?;

    let all_inputs: HashMap<(&String, &Sampler), Channel> =
        iter::chain(renderpass_outputs.iter(), external_inputs.iter())
            .map(|(&k, (channel, _))| (k, channel.clone()))
            .collect();

    // Spawn image processors
    let processors: Vec<ImageProcessor> = external_inputs
        .into_iter()
        .filter_map(|(_, (_, mut processor))| processor.take())
        .collect();
    commands.spawn_batch(processors);

    let related_renderers: Vec<Entity> = (1usize..)
        .zip(renderpasses.iter().map(|(_, &renderpass)| renderpass))
        .filter_map(|(layer, renderpass)| {
            if let Some(output_id) = renderpass.outputs.first().map(|o| &o.id)
                && let Some(&input) = renderpass_output_descriptors.get(output_id)
                && let Some(Channel::RenderTexture(textures)) =
                    all_inputs.get(&(output_id, &input.sampler))
            {
                Some(
                    commands
                        .spawn((
                            textures.clone(),
                            RenderLayers::layer(layer),
                            Camera2d,
                            Camera {
                                order: -1, //XXX need to order based on dependencies? if A has B as input, need to render B first
                                ..default()
                            },
                            RenderTarget::Image(ImageRenderTarget {
                                handle: textures.backbuffer(false).clone(),
                                scale_factor: 1.0,
                            }),
                            build_renderer(renderpass, common_glsl.clone(), &all_inputs),
                        ))
                        .id(),
                )
            } else {
                None
            }
        })
        .collect();

    // Spawn renderpasses
    commands
        .spawn(build_renderer(
            main_renderpass,
            common_glsl.clone(),
            &all_inputs,
        ))
        .add_related::<ShaderOf>(&related_renderers);

    Ok(())
}

fn load_external_texture(
    filepath: &str,
    sampler: &Sampler,
    asset_server: &Res<AssetServer>,
    hash_id: u64,
) -> Result<(Channel, Option<ImageProcessor>)> {
    let suffix = Path::new(filepath).extension().unwrap_or_default();
    let image_handle = load_image(
        //XXX # is treated as asset label, ? destroys suffix
        format!(
            "https://www.shadertoy.com{}?{hash_id}.{}",
            filepath,
            suffix.display()
        ),
        asset_server,
        sampler.clone().try_into()?,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    Ok((
        Channel::Texture(image_handle.clone()),
        sampler.vflip.then_some(ImageProcessor::Vflip(image_handle)),
    ))
}

fn load_external_cubemap(
    filepath: &str,
    sampler: &Sampler,
    asset_server: &Res<AssetServer>,
    images: &Assets<Image>,
) -> Result<(Channel, Option<ImageProcessor>)> {
    let image_handle = images.reserve_handle();
    let image_sampler: ImageSamplerDescriptor = sampler.clone().try_into()?;
    Ok((
        Channel::CubeMap(image_handle.clone()),
        Some(ImageProcessor::CubeMap {
            target: image_handle,
            faces: array::from_fn(|i| {
                let url = if i == 0 {
                    format!("https://www.shadertoy.com{}", filepath)
                } else {
                    let mut path = PathBuf::from(filepath);
                    let stem = path.file_stem().unwrap().to_string_lossy().to_string();
                    let ext = path.extension().unwrap().to_string_lossy().to_string();
                    path.set_file_name(format!("{}_{}.{}", stem, i, ext));
                    format!("https://www.shadertoy.com{}", path.display())
                };
                load_image(
                    url,
                    asset_server,
                    image_sampler.clone(),
                    TextureFormat::Rgba8Unorm,
                    RenderAssetUsages::MAIN_WORLD,
                )
            }),
        }),
    ))
}

fn load_image(
    url: String,
    asset_server: &Res<AssetServer>,
    sampler: ImageSamplerDescriptor,
    format: TextureFormat,
    asset_usage: RenderAssetUsages,
) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(move |settings: &mut ImageLoaderSettings| {
            settings.texture_format = Some(format);
            settings.sampler = ImageSampler::Descriptor(sampler.clone());
            settings.asset_usage = asset_usage;
        })
        .load::<Image>(url)
}

fn build_renderer(
    renderpass: &RenderPass,
    common_glsl: Option<String>,
    inputs: &HashMap<(&String, &Sampler), Channel>,
) -> RenderPassRenderer {
    let mut channels: [Option<Channel>; 4] = [None, None, None, None];
    for input in &renderpass.inputs {
        channels[input.channel as usize] = inputs.get(&(&input.id, &input.sampler)).cloned();
    }
    RenderPassRenderer {
        shader: renderpass.code.clone(),
        common: common_glsl,
        channels,
        is_buffer: renderpass.r#type == "buffer",
    }
}
