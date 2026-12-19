use bevy::{
    asset::RenderAssetUsages,
    ecs::bevy_error,
    image::TextureFormatPixelInfo,
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureViewDescriptor, TextureViewDimension,
    },
};

pub struct ImageProcessorPlugin;

impl Plugin for ImageProcessorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            process_images.run_if(on_message::<AssetEvent<Image>>),
        );
    }
}

#[derive(Component, Clone)]
pub enum ImageProcessor {
    Vflip(Handle<Image>),
    CubeMap {
        target: Handle<Image>,
        faces: [Handle<Image>; 6],
    },
}

impl ImageProcessor {
    pub fn process(&self, images: &mut Assets<Image>) -> bool {
        match self {
            Self::Vflip(handle) => {
                if let Some(mut image) = images.get_mut(handle) {
                    if let Err(e) = vflip_image(&mut image) {
                        error!("Failed to vflip image: {e:?}");
                    }
                    true
                } else {
                    false
                }
            }
            Self::CubeMap { target, faces } => cubemap_image(target, faces, images),
        }
    }
}

fn vflip_image(image: &mut Image) -> Result<()> {
    let pixel_size = image.texture_descriptor.format.pixel_size()?;

    let width = image.width() as usize;
    let height = image.height() as usize;

    let row_size = width * pixel_size;
    let data = image.data.as_mut().ok_or(bevy_error!("No image data"))?;

    for y in 0..height / 2 {
        let top = y * row_size;
        let bottom = (height - 1 - y) * row_size;

        for x in 0..row_size {
            data.swap(top + x, bottom + x);
        }
    }
    Ok(())
}

fn cubemap_image(
    target: &Handle<Image>,
    faces: &[Handle<Image>; 6],
    images: &mut Assets<Image>,
) -> bool {
    let cubemap_images: Option<Vec<&Image>> =
        faces.iter().map(|handle| images.get(handle)).collect();
    let Some(cubemap_images) = cubemap_images else {
        return false;
    };
    match create_cubemap(cubemap_images.try_into().expect("6 images")) {
        Ok(cubemap) => {
            if let Err(e) = images.insert(target, cubemap) {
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

fn process_images(
    mut commands: Commands,
    image_processors: Query<(Entity, &ImageProcessor)>,
    mut images: ResMut<Assets<Image>>,
) {
    for (entity, processor) in &image_processors {
        if processor.process(&mut images) {
            commands.entity(entity).despawn();
        }
    }
}
