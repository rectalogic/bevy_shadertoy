use bevy::{
    asset::uuid_handle,
    material::{descriptor::RenderPipelineDescriptor, specialize::SpecializedMeshPipelineError},
    mesh::MeshVertexBufferLayoutRef,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dKey, Material2dPipeline, Material2dPlugin},
};
use naga::{back::wgsl, front::glsl};

pub struct FullscreenPlugin;

impl Plugin for FullscreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<ShadertoyMaterial>::default());
    }
}

const DEFAULT_SHADERTOY_FRAG: Handle<Shader> = uuid_handle!("11111111-2222-3333-4444-555555555555");
static FRAGMENT_HARNESS_GLSL: &str = include_str!("fragment_harness.glsl");

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ShadertoyMaterialKey {
    pub fragment_shader: Handle<Shader>,
}

impl From<&ShadertoyMaterial> for ShadertoyMaterialKey {
    fn from(material: &ShadertoyMaterial) -> Self {
        Self {
            fragment_shader: material.fragment_shader.clone(),
        }
    }
}

#[derive(Clone, ShaderType, Default)]
struct ShadertoyUniforms {
    i_resolution: Vec3,
    i_time: f32,
    i_time_delta: f32,
    i_frame_rate: f32,
    i_frame: i32,
    i_channel_time: Vec4,
    i_channel_resolution: [Vec3; 4],
    i_mouse: Vec4,
    i_date: Vec4,
    i_sample_rate: f32,
}

#[derive(Asset, Clone, AsBindGroup, TypePath, Default)]
#[bind_group_data(ShadertoyMaterialKey)]
struct ShadertoyMaterial {
    #[uniform(2)]
    uniforms: ShadertoyUniforms,
    #[sampler(1)]
    #[texture(3)]
    i_channel0: Option<Handle<Image>>,
    #[texture(4)]
    i_channel1: Option<Handle<Image>>,
    #[texture(5)]
    i_channel2: Option<Handle<Image>>,
    #[texture(6)]
    i_channel3: Option<Handle<Image>>,

    fragment_shader: Handle<Shader>,
}

impl ShadertoyMaterial {
    pub fn load_shader(_glsl: &str) -> Result<Shader, BevyError> {
        let mut frontend = glsl::Frontend::default();
        let options = glsl::Options::from(naga::ShaderStage::Fragment);
        //XXX append _glsl to FRAGMENT_HARNESS_GLSL
        let module = frontend.parse(&options, FRAGMENT_HARNESS_GLSL)?;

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
        DEFAULT_SHADERTOY_FRAG.into()
    }

    fn specialize(
        _pipeline: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Clear vertex buffers for the vertex-less fullscreen triangle
        descriptor.vertex.buffers.clear();

        // Point the fragment stage at this material's dynamically generated WGSL shader
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.shader = key.bind_group_data.fragment_shader.clone();
        }
        Ok(())
    }
}
