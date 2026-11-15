//! GPU compute with wgpu: the shared device, images in GPU memory, the stacking
//! shaders and the GPU stacking loop.

mod blur_pass;
mod depth_tracker;
mod frame_pyramid;
mod fusion_pass;
mod gpu_accumulator;
mod gpu_context;
mod gpu_error;
mod gpu_image;
mod gpu_pipeline;
mod gpu_scalar_image;
mod gpu_stacker;
mod image_shader;
mod laplacian_pass;
mod live_result_pass;
mod pyramid_fusion;
mod pyramid_levels;
mod pyramid_pass;
mod read_back;
mod warp_pass;
mod workgroups;

pub use gpu_context::GpuContext;
pub use gpu_error::GpuError;
pub use gpu_image::GpuImage;
pub use gpu_pipeline::stack_frames_on_gpu;
