// https://github.com/repi/shadertoy-browser/blob/master/shadertoy/src/types.rs

use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    ecs::bevy_error,
    image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor},
    prelude::*,
};
use serde::{Deserialize, Deserializer, Serialize, de};
use std::str::FromStr;

pub struct ShaderModelPlugin;

impl Plugin for ShaderModelPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<ShaderModel>()
            .init_asset_loader::<ShaderModelAssetLoader>();
    }
}

#[derive(Default, TypePath)]
struct ShaderModelAssetLoader;

#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
enum ShaderModelAssetLoaderError {
    /// A serde Error
    #[error("JSON error loading file: {0}")]
    Json(#[from] serde_json::Error),
    /// An [IO](std::io) Error
    #[error("IO error loading file: {0}")]
    Io(#[from] std::io::Error),
}

impl AssetLoader for ShaderModelAssetLoader {
    type Asset = ShaderModel;
    type Settings = ();
    type Error = ShaderModelAssetLoaderError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    fn extensions(&self) -> &[&str] {
        &["json"]
    }
}

#[derive(Asset, TypePath, Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct ShaderModel {
    pub ver: String,
    pub info: ShaderInfo,
    pub renderpass: Vec<RenderPass>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct ShaderInfo {
    pub id: String,
    pub date_published: u64,
    pub date_created: u64,
    pub viewed: u64,
    pub name: String,
    pub description: String,
    pub likes: u64,
    pub published: String,
    pub ai_disclosure: u64,
    pub license: u64,
    #[serde(rename = "usePreview")]
    pub use_preview: u64,
    pub tags: Vec<String>,
    pub hasliked: u64,
    pub parentid: String,
    pub parentname: String,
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

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct Sampler {
    filter: String,
    wrap: String,
    #[serde(deserialize_with = "bool_from_string")]
    pub vflip: bool,
    #[serde(deserialize_with = "bool_from_string")]
    pub srgb: bool,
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
