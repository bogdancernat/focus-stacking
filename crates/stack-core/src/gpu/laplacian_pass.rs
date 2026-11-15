//! The GPU's first focus-measure step: luminance, then the absolute Laplacian.

use bytemuck::{Pod, Zeroable};
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{
    BindGroupDescriptor, BindGroupEntry, BufferUsages, CommandEncoder, ComputePassDescriptor,
    ComputePipeline, ComputePipelineDescriptor, ShaderModuleDescriptor, ShaderSource,
};

use super::gpu_context::GpuContext;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::workgroups::workgroups_for;

/// The shader, matching the CPU reference's luminance and Laplacian.
const SHADER: &str = include_str!("shaders/laplacian.wgsl");

/// Image dimensions for the shader. Matches `Params` in `laplacian.wgsl`,
/// padded to 16 bytes as uniform buffers require.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct LaplacianParams {
    width: u32,
    height: u32,
    _padding: [u32; 2],
}

/// Computes each pixel's unblurred sharpness on the GPU: the absolute Laplacian of its luminance.
///
/// Create it once; the compiled shader is reused for every frame.
pub(crate) struct LaplacianPass {
    pipeline: ComputePipeline,
}

impl LaplacianPass {
    /// Compiles the shader.
    pub(crate) fn new(gpu: &GpuContext) -> Self {
        let module = gpu.device().create_shader_module(ShaderModuleDescriptor {
            label: Some("laplacian"),
            source: ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline = gpu
            .device()
            .create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some("laplacian"),
                // Derived from the shader's bindings.
                layout: None,
                module: &module,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });
        Self { pipeline }
    }

    /// Records the pass into `encoder`: reads `image`, writes `sharpness`.
    ///
    /// # Panics
    ///
    /// Panics if `image` and `sharpness` differ in size, which is a bug in the caller.
    pub(crate) fn encode(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        image: &GpuImage,
        sharpness: &GpuScalarImage,
    ) {
        let size = image.size();
        assert_eq!(
            size,
            sharpness.size(),
            "the sharpness map must match the image size"
        );
        let params = LaplacianParams {
            width: size.width,
            height: size.height,
            _padding: [0; 2],
        };
        let params = gpu.device().create_buffer_init(&BufferInitDescriptor {
            label: Some("laplacian params"),
            contents: bytemuck::bytes_of(&params),
            usage: BufferUsages::UNIFORM,
        });
        let bind_group = gpu.device().create_bind_group(&BindGroupDescriptor {
            label: Some("laplacian"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: params.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: image.buffer().as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: sharpness.buffer().as_entire_binding(),
                },
            ],
        });

        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("laplacian"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        let (groups_x, groups_y) = workgroups_for(size);
        pass.dispatch_workgroups(groups_x, groups_y, 1);
    }
}
