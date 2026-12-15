// https://github.com/repi/shadertoy-browser/blob/master/shadertoy/src/types.rs

use bevy::{
    ecs::bevy_error,
    image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor},
    prelude::*,
};
use serde::{Deserialize, Deserializer, Serialize, de};
use std::str::FromStr;

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Shader {
    pub ver: String,
    pub info: ShaderInfo,
    pub renderpass: Vec<RenderPass>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct ShaderInfo {
    pub id: String,
    pub date: String,
    pub viewed: u64,
    pub name: String,
    pub username: String,
    pub description: String,
    pub likes: u64,
    pub published: u64,
    pub flags: u64,
    pub tags: Vec<String>,
    pub hasliked: u64,
    pub use_preview: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct RenderPass {
    pub inputs: Vec<RenderPassInput>,
    pub outputs: Vec<RenderPassOutput>,
    pub code: String,
    pub name: String,
    pub description: String,
    pub r#type: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct RenderPassInput {
    pub id: String,
    pub filepath: String,
    pub src: String,
    pub r#type: String,
    pub channel: u64,
    pub sampler: Sampler,
    pub published: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct RenderPassOutput {
    pub id: String,
    pub channel: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Sampler {
    filter: String,
    wrap: String,
    #[serde(deserialize_with = "bool_from_string")]
    pub vflip: bool,
    #[serde(deserialize_with = "bool_from_string")]
    pub srgb: bool, //XXX if false use TextureFormat::Rgba8Unorm else TextureFormat::Rgba8UnormSrgb
    pub internal: String,
    anisotropy: u16,
}

fn bool_from_string<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    bool::from_str(&s).map_err(de::Error::custom)
}

impl TryFrom<Sampler> for ImageSamplerDescriptor {
    type Error = BevyError;

    fn try_from(sampler: Sampler) -> Result<Self> {
        let mut descriptor = ImageSamplerDescriptor {
            anisotropy_clamp: sampler.anisotropy,
            ..default()
        };

        (
            descriptor.mag_filter,
            descriptor.min_filter,
            descriptor.mipmap_filter,
        ) = if sampler.anisotropy > 1 {
            (
                ImageFilterMode::Linear,
                ImageFilterMode::Linear,
                ImageFilterMode::Linear,
            )
        } else {
            match sampler.filter.as_str() {
                "nearest" => (
                    ImageFilterMode::Nearest,
                    ImageFilterMode::Nearest,
                    ImageFilterMode::Nearest,
                ),
                "linear" => (
                    ImageFilterMode::Linear,
                    ImageFilterMode::Linear,
                    ImageFilterMode::Nearest,
                ),
                "mipmap" => (
                    ImageFilterMode::Linear,
                    ImageFilterMode::Linear,
                    ImageFilterMode::Linear,
                ),
                filter => return Err(bevy_error!("Invalid filter {}", filter)),
            }
        };

        let wrap = match sampler.wrap.as_str() {
            "clamp" => ImageAddressMode::ClampToEdge,
            "repeat" => ImageAddressMode::Repeat,
            wrap => return Err(bevy_error!("Invalid wrap {}", wrap)),
        };
        descriptor.address_mode_u = wrap;
        descriptor.address_mode_v = wrap;
        descriptor.address_mode_w = wrap;

        Ok(descriptor)
    }
}
