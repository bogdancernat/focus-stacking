//! A compiled compute shader that runs once per pixel, and recording its dispatches.

use bytemuck::Pod;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{
    BindGroupDescriptor, BindGroupEntry, Buffer, BufferUsages, CommandEncoder,
    ComputePassDescriptor, ComputePipeline, ComputePipelineDescriptor, ShaderModuleDescriptor,
    ShaderSource,
};

use super::gpu_context::GpuContext;
use super::workgroups::workgroups_for;
use crate::raster::ImageSize;

/// A compute shader with one invocation per pixel, in `@workgroup_size(16, 16)`.
///
/// Its bindings follow one convention: a uniform of parameters at binding 0,
/// then storage buffers from binding 1 on.
pub(crate) struct ImageShader {
    label: &'static str,
    pipeline: ComputePipeline,
}

impl ImageShader {
    /// Compiles the WGSL `source`, whose entry point is `main`.
    pub(crate) fn new(gpu: &GpuContext, label: &'static str, source: &str) -> Self {
        let module = gpu.device().create_shader_module(ShaderModuleDescriptor {
            label: Some(label),
            source: ShaderSource::Wgsl(source.into()),
        });
        let pipeline = gpu
            .device()
            .create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some(label),
                // Derived from the shader's bindings.
                layout: None,
                module: &module,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });
        Self { label, pipeline }
    }

    /// Records one dispatch covering every pixel of `size` into `encoder`.
    ///
    /// Binds `params` as the uniform at binding 0 and `buffers` from binding 1 on, in order.
    pub(crate) fn encode<P: Pod>(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        size: ImageSize,
        params: &P,
        buffers: &[&Buffer],
    ) {
        let params = gpu.device().create_buffer_init(&BufferInitDescriptor {
            label: Some(self.label),
            contents: bytemuck::bytes_of(params),
            usage: BufferUsages::UNIFORM,
        });
        let entries: Vec<BindGroupEntry<'_>> = [&params]
            .into_iter()
            .chain(buffers.iter().copied())
            .zip(0..)
            .map(|(buffer, binding)| BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            })
            .collect();
        let bind_group = gpu.device().create_bind_group(&BindGroupDescriptor {
            label: Some(self.label),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &entries,
        });

        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some(self.label),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        let (groups_x, groups_y) = workgroups_for(size);
        pass.dispatch_workgroups(groups_x, groups_y, 1);
    }
}
