//! GPU compute with wgpu: the shared device, images in GPU memory, and the stacking shaders.

#[expect(dead_code, reason = "the GPU pipeline (task 3.6) is its first user")]
mod blur_pass;
#[expect(dead_code, reason = "the GPU pipeline (task 3.6) is its first user")]
mod gpu_accumulator;
mod gpu_context;
mod gpu_error;
mod gpu_image;
#[expect(dead_code, reason = "the GPU pipeline (task 3.6) is its first user")]
mod gpu_scalar_image;
#[expect(dead_code, reason = "the GPU pipeline (task 3.6) is its first user")]
mod image_shader;
#[expect(dead_code, reason = "the GPU pipeline (task 3.6) is its first user")]
mod laplacian_pass;
mod read_back;
#[expect(dead_code, reason = "the GPU pipeline (task 3.6) is its first user")]
mod workgroups;

pub use gpu_context::GpuContext;
pub use gpu_error::GpuError;
pub use gpu_image::GpuImage;
