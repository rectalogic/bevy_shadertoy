use crate::material::ShadertoyMaterial;
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

pub struct ShadertoyPlugin;

impl Plugin for ShadertoyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update);
    }
}

#[derive(SceneComponent, Clone, Default)]
#[scene(ShadertoyProps)]
pub struct Shadertoy;

#[derive(Default)]
pub struct ShadertoyProps {
    pub shader: String,
}

impl Shadertoy {
    fn scene(props: ShadertoyProps) -> Box<dyn Scene> {
        // 3-vertex dummy mesh (drives the fullscreen triangle vertex shader)
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3]; 3]);

        match ShadertoyMaterial::load_shader(&props.shader) {
            Ok(shader) => bsn! {
                Mesh2d(asset_value(mesh))
                MeshMaterial2d::<ShadertoyMaterial>(ShadertoyMaterial {
                    fragment_shader: asset_value(shader),
                })
            }
            .into(),
            Err(e) => {
                error!("Failed to load shader: {e:?}");
                //XXX render fullscreen UI label with error
                bsn! {}.into()
            }
        }
    }
}

fn update(materials: Res<Assets<ShadertoyMaterial>>) {}
