use crate::{
    component::Shadertoy,
    model::{RenderPass, Shader},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::{ImageRenderTarget, RenderTarget},
    image::{ImageLoaderSettings, ImageSampler},
    platform::collections::{HashMap, HashSet},
    prelude::*,
    render::render_resource::TextureFormat,
};

pub struct LoaderPlugin;

impl Plugin for LoaderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}

#[derive(Component, Clone, Default)]
pub struct Loader {
    pub shader: Shader,
}

#[derive(Component, Clone)]
#[relationship(relationship_target = MainShader)]
pub struct ShaderOf(Entity);

#[derive(Component, Clone)]
#[relationship_target(relationship = ShaderOf, linked_spawn)]
pub struct MainShader(Vec<Entity>);

fn setup(
    mut commands: Commands,
    loader: Single<(Entity, &Loader)>,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
) -> Result<()> {
    let (loader_entity, loader) = *loader;

    let main_renderpass = loader
        .shader
        .renderpass
        .iter()
        .find(|&renderpass| renderpass.r#type == "image")
        .ok_or("No main shader")?;

    let common_glsl = loader
        .shader
        .renderpass
        .iter()
        .find(|&renderpass| renderpass.r#type == "common")
        .map(|renderpass| &renderpass.code)
        .cloned();

    let mut renderpass_ids: HashSet<&String> = loader
        .shader
        .renderpass
        .iter()
        .map(|renderpass| &renderpass.outputs[0].id)
        .collect();

    let inputs: HashMap<&String, Handle<Image>> = loader
        .shader
        .renderpass
        .iter()
        .flat_map(|renderpass| renderpass.inputs.iter())
        .map(|input| {
            let format = if input.sampler.srgb {
                TextureFormat::Rgba8UnormSrgb
            } else {
                TextureFormat::Rgba8Unorm
            };
            let image_handle = if renderpass_ids.remove(&input.id) {
                let mut image = Image::new_target_texture(0, 0, format, None);
                //XXX honor vflip
                if let Ok(sampler) = input.sampler.clone().try_into() {
                    image.sampler = ImageSampler::Descriptor(sampler);
                }
                images.add(image)
            } else {
                let input_sampler = input.sampler.clone();
                asset_server
                    .load_builder()
                    .with_settings(move |settings: &mut ImageLoaderSettings| {
                        if let Ok(sampler) = input_sampler.clone().try_into() {
                            settings.texture_format = Some(format);
                            settings.sampler = ImageSampler::Descriptor(sampler);
                            settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
                        }
                    })
                    .load(format!("https://www.shadertoy.com{}", input.filepath))
            };
            (&input.id, image_handle)
        })
        .collect();

    commands
        .spawn((
            Camera2d,
            build_shadertoy(main_renderpass, common_glsl.clone(), &inputs),
        ))
        .with_related_entities::<ShaderOf>(|spawner| {
            for renderpass in loader
                .shader
                .renderpass
                .iter()
                .filter(|renderpass| renderpass.r#type == "buffer")
            {
                if let Some(handle) = inputs.get(&renderpass.outputs[0].id) {
                    spawner.spawn((
                        Camera2d,
                        Camera {
                            order: -1, //XXX need to order based on dependencies? if A has B as input, need to render B first
                            ..default()
                        },
                        RenderTarget::Image(ImageRenderTarget {
                            handle: handle.clone(),
                            scale_factor: 1.0,
                        }),
                        build_shadertoy(renderpass, common_glsl.clone(), &inputs),
                    ));
                }
            }
        });

    commands.entity(loader_entity).despawn();
    Ok(())
}

fn build_shadertoy(
    renderpass: &RenderPass,
    common_glsl: Option<String>,
    inputs: &HashMap<&String, Handle<Image>>,
) -> Shadertoy {
    let mut channels: [Option<Handle<Image>>; 4] = [None, None, None, None];
    for input in &renderpass.inputs {
        channels[input.channel as usize] = inputs.get(&input.id).cloned();
    }
    Shadertoy {
        shader: renderpass.code.clone(),
        common: common_glsl,
        channels,
    }
}
