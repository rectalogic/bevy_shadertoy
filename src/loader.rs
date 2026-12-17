use crate::{
    app::ShaderHandle,
    component::{Channel, ImageType, Shadertoy},
    model::{RenderPass, ShaderModel},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::{ImageRenderTarget, RenderTarget, visibility::RenderLayers},
    image::{ImageLoaderSettings, ImageSampler},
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

    let inputs: HashMap<String, (Channel, bool)> = shader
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
                match output_channel {
                    None => {
                        let mut image = Image::new_target_texture(1, 1, format, None);
                        if let Ok(sampler) = input.sampler.clone().try_into() {
                            image.sampler = ImageSampler::Descriptor(sampler);
                        }
                        let channel = Channel {
                            image: images.add(image),
                            r#type: image_type,
                            vflip: input.sampler.vflip,
                        };
                        *output_channel = Some(channel.clone());
                        Some((channel, false))
                    }
                    Some(channel) => Some((channel.clone(), false)),
                }
            } else {
                let input_sampler = input.sampler.clone();
                Some((
                    Channel {
                        image: asset_server
                            .load_builder()
                            .with_settings(move |settings: &mut ImageLoaderSettings| {
                                if let Ok(sampler) = input_sampler.clone().try_into() {
                                    settings.texture_format = Some(format);
                                    settings.sampler = ImageSampler::Descriptor(sampler);
                                    settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
                                }
                            })
                            .load::<Image>(format!("https://www.shadertoy.com{}", input.filepath)),
                        r#type: image_type,
                        vflip: input.sampler.vflip,
                    },
                    input.sampler.vflip || matches!(image_type, ImageType::CubeMap),
                ))
            };
            channel.map(|channel| (input.id.clone(), channel))
        })
        .collect();

    commands
        .spawn((
            Camera2d,
            build_shadertoy(main_renderpass, common_glsl.clone(), &inputs),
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
                        build_shadertoy(renderpass, common_glsl.clone(), &inputs),
                    ));
                }
            }
        });

    // Spawn asset loading channels so we can postprocess the image
    commands.spawn_batch(
        inputs
            .into_iter()
            .filter_map(|(_, (channel, requires_postprocess))| {
                requires_postprocess.then_some(channel)
            }),
    );

    Ok(())
}

fn build_shadertoy(
    renderpass: &RenderPass,
    common_glsl: Option<String>,
    inputs: &HashMap<String, (Channel, bool)>,
) -> Shadertoy {
    let mut channels: [Option<Channel>; 4] = [None, None, None, None];
    for input in &renderpass.inputs {
        channels[input.channel as usize] = inputs.get(&input.id).map(|(c, _)| c).cloned();
    }
    Shadertoy {
        shader: renderpass.code.clone(),
        common: common_glsl,
        channels,
    }
}
