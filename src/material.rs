use bevy::{
    asset::{embedded_asset, uuid_handle},
    material::{descriptor::RenderPipelineDescriptor, specialize::SpecializedMeshPipelineError},
    mesh::MeshVertexBufferLayoutRef,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    sprite_render::{
        MATERIAL_2D_BIND_GROUP_INDEX, Material2d, Material2dKey, Material2dPipeline,
        Material2dPlugin,
    },
};
use naga::{back::wgsl, front::glsl};

use crate::renderer::{Channel, RenderPassRenderer, SwapChain};

pub struct ShadertoyMaterialPlugin;

impl Plugin for ShadertoyMaterialPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "vertex.wesl");
        app.add_plugins(Material2dPlugin::<ShadertoyMaterial>::default());
    }
}

const SHADER_HANDLE_PLACEHOLDER: Handle<Shader> =
    uuid_handle!("a49ed9bd-c969-470e-925a-a7bbe5b86aec");
static FRAGMENT_HARNESS_GLSL: &str = include_str!("fragment_harness.glsl");

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ShadertoyMaterialKey {
    fragment_shader: Handle<Shader>,
}

impl From<&ShadertoyMaterial> for ShadertoyMaterialKey {
    fn from(material: &ShadertoyMaterial) -> Self {
        Self {
            fragment_shader: material.fragment_shader.clone(),
        }
    }
}

#[derive(Clone, ShaderType, Default, Debug)]
pub struct GamepadUniforms {
    pub stick: [Vec4; 2],
    pub buttons: Vec4,
    pub bumper: Vec2,
    pub trigger: Vec2,
    pub dpad: Vec4,
    pub controls: Vec2,
    pub home: f32,
    pub connected: f32,
}

#[derive(Clone, ShaderType, Default, Debug)]
pub struct ShadertoyUniforms {
    pub i_resolution: Vec3,
    pub i_time: f32,
    pub i_time_delta: f32,
    pub i_frame_rate: f32,
    pub i_frame: i32,
    pub i_channel_time: Vec4,
    pub i_channel_resolution: [Vec3; 4],
    pub i_mouse: Vec4,
    pub i_date: Vec4,
    pub i_sample_rate: f32,
    pub i_gamepad: GamepadUniforms,
}

#[derive(Asset, Clone, AsBindGroup, TypePath, Default, Debug)]
#[bind_group_data(ShadertoyMaterialKey)]
pub struct ShadertoyMaterial {
    #[uniform(1)]
    pub uniforms: ShadertoyUniforms,
    #[texture(2)]
    #[sampler(3)]
    pub i_channel_tex0: Option<Handle<Image>>,
    #[texture(4)]
    #[sampler(5)]
    pub i_channel_tex1: Option<Handle<Image>>,
    #[texture(6)]
    #[sampler(7)]
    pub i_channel_tex2: Option<Handle<Image>>,
    #[texture(8)]
    #[sampler(9)]
    pub i_channel_tex3: Option<Handle<Image>>,

    #[texture(10, dimension = "cube")]
    #[sampler(11)]
    pub i_channel_cube0: Option<Handle<Image>>,
    #[texture(12, dimension = "cube")]
    #[sampler(13)]
    pub i_channel_cube1: Option<Handle<Image>>,
    #[texture(14, dimension = "cube")]
    #[sampler(15)]
    pub i_channel_cube2: Option<Handle<Image>>,
    #[texture(16, dimension = "cube")]
    #[sampler(17)]
    pub i_channel_cube3: Option<Handle<Image>>,

    pub i_channel_swapchain0: Option<SwapChain>,
    pub i_channel_swapchain1: Option<SwapChain>,
    pub i_channel_swapchain2: Option<SwapChain>,
    pub i_channel_swapchain3: Option<SwapChain>,

    pub fragment_shader: Handle<Shader>,
}

impl ShadertoyMaterial {
    pub fn load_shader(renderer: &RenderPassRenderer) -> Result<Shader, BevyError> {
        let shader_glsl = &renderer.shader;
        let common_glsl = &renderer.common;
        let mut defines: Vec<(String, String)> = vec![(
            "MATERIAL_BIND_GROUP".into(),
            MATERIAL_2D_BIND_GROUP_INDEX.to_string(),
        )];
        if renderer.is_buffer {
            defines.push(("SHADERTOY_BUFFER".into(), "1".into()));
        }
        defines.extend(renderer.channels.iter().enumerate().map(
            |(index, channel)| match channel {
                None
                | Some(Channel::Texture(_))
                | Some(Channel::Keyboard(_))
                | Some(Channel::RenderTexture { .. }) => (
                    format!("iChannel{index}"),
                    format!("sampler2D(iChannel{index}_tex, channel{index}_tex_sampler)"),
                ),
                Some(Channel::CubeMap(_)) => (
                    format!("iChannel{index}"),
                    format!("samplerCube(iChannel{index}_cube, channel{index}_cube_sampler)"),
                ),
            },
        ));

        let mut frontend = glsl::Frontend::default();
        let options = glsl::Options {
            stage: naga::ShaderStage::Fragment,
            defines: defines.into_iter().collect(),
        };

        const SHADERTOY_COMMON_GLSL: &str = "//{SHADERTOY_COMMON_GLSL}";
        const SHADERTOY_IMAGE_GLSL: &str = "//{SHADERTOY_IMAGE_GLSL}";
        let harness = FRAGMENT_HARNESS_GLSL
            .replace(
                SHADERTOY_COMMON_GLSL,
                common_glsl.as_deref().unwrap_or_default(),
            )
            .replace(SHADERTOY_IMAGE_GLSL, shader_glsl);
        let module = frontend
            .parse(&options, &harness)
            .inspect_err(|_| error!("\n{harness}"))?;

        let module_info: naga::valid::ModuleInfo = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .subgroup_stages(naga::valid::ShaderStages::all())
        .subgroup_operations(naga::valid::SubgroupOperationSet::all())
        .validate(&module)?;

        let mut wgsl_source = String::new();
        wgsl::Writer::new(&mut wgsl_source, wgsl::WriterFlags::empty())
            .write(&module, &module_info)?;

        Ok(Shader::from_wgsl(wgsl_source, "dynamic_fragment.wgsl"))
    }
}

impl Material2d for ShadertoyMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://shadertoy/vertex.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER_HANDLE_PLACEHOLDER.into()
    }

    fn specialize(
        _pipeline: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Point the fragment stage at this material's dynamically generated WGSL shader
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.shader = key.bind_group_data.fragment_shader.clone();
        }
        Ok(())
    }
}
