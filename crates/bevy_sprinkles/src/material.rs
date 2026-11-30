use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline, MeshPipelineKey},
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError,
        },
        storage::ShaderBuffer,
    },
    shader::ShaderRef,
};
use bytemuck::{Pod, Zeroable};

const SHADER_ASSET_PATH: &str = "embedded://bevy_sprinkles/shaders/particle_material.wesl";

/// Number of samples in the baked trail thickness curve LUT.
pub const TRAIL_THICKNESS_CURVE_SAMPLES: usize = 16;

/// GPU-side per-emitter uniforms passed to the particle material shader.
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct ParticleEmitterUniforms {
    /// World-space transform matrix for the emitter.
    pub emitter_transform: Mat4,
    /// Maximum number of particles this emitter can hold.
    pub max_particles: u32,
    /// Particle behavior flags (see [`ParticleFlags`](crate::ParticleFlags)).
    pub particle_flags: u32,
    /// Whether particles are simulated in local coordinates rather than world coordinates.
    pub use_local_coords: u32,
    /// Number of trail segments per particle.
    pub trail_size: u32,
    /// Transform alignment mode for particles.
    ///
    /// - `0`: Disabled
    /// - `1`: Billboard
    /// - `2`: Y to velocity
    /// - `3`: Billboard Y to velocity
    /// - `4`: Billboard fixed Y
    pub transform_align: u32,
    /// Baked trail thickness curve samples.
    pub trail_thickness_curve: [f32; TRAIL_THICKNESS_CURVE_SAMPLES],
    pub(crate) _pad: [u32; 3],
}

impl Default for ParticleEmitterUniforms {
    fn default() -> Self {
        Self {
            emitter_transform: Mat4::IDENTITY,
            max_particles: 0,
            particle_flags: 0,
            use_local_coords: 0,
            trail_size: 1,
            transform_align: 0,
            trail_thickness_curve: [1.0; TRAIL_THICKNESS_CURVE_SAMPLES],
            _pad: [0; 3],
        }
    }
}

/// A material extension that binds particle data buffers for GPU particle rendering.
///
/// This extension provides the sorted particle buffer and per-emitter uniforms
/// to the vertex shader so it can read per-particle state (position, color,
/// scale, etc.) and transform each instanced mesh accordingly.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct ParticleMaterialExtension {
    /// Handle to the particle data the vertex shader reads: the sorted copy, or the simulation
    /// buffer itself for [`DrawOrder::Index`](crate::asset::DrawOrder::Index).
    #[storage(100, read_only)]
    pub sorted_particles: Handle<ShaderBuffer>,
    /// Handle to the per-emitter uniforms buffer (transform, flags, etc.).
    #[storage(101, read_only)]
    pub emitter_uniforms: Handle<ShaderBuffer>,
}

impl MaterialExtension for ParticleMaterialExtension {
    fn vertex_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn enable_oit() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let is_transparent = key.mesh_key.contains(MeshPipelineKey::BLEND_ALPHA)
            || key
                .mesh_key
                .contains(MeshPipelineKey::BLEND_PREMULTIPLIED_ALPHA)
            || key.mesh_key.contains(MeshPipelineKey::BLEND_MULTIPLY)
            || key
                .mesh_key
                .contains(MeshPipelineKey::BLEND_ALPHA_TO_COVERAGE);

        if let Some(depth_stencil) = &mut descriptor.depth_stencil {
            depth_stencil.depth_write_enabled = Some(!is_transparent);
            depth_stencil.depth_compare = Some(CompareFunction::GreaterEqual);
        }

        // disable backface culling so trail tubes render both sides
        descriptor.primitive.cull_mode = None;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emitter_uniforms_match_wgsl_layout() {
        assert_eq!(size_of::<ParticleEmitterUniforms>(), 160);
        assert_eq!(size_of::<ParticleEmitterUniforms>() % 16, 0);
    }
}
