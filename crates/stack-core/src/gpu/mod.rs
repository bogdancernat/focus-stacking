//! GPU compute with wgpu: the shared device, images in GPU memory, the stacking
//! shaders and the GPU stacking loop.

mod blur_pass;
mod color_range;
mod depth_tracker;
mod focus_survey;
mod frame_gain;
mod frame_placer;
mod frame_pyramid;
mod fused_pyramid;
mod fusion_pass;
mod gpu_context;
mod gpu_error;
mod gpu_image;
mod gpu_pipeline;
mod gpu_scalar_image;
mod image_shader;
mod laplacian_pass;
mod placed_frame;
mod pyramid_fusion;
mod pyramid_levels;
mod pyramid_pass;
mod read_back;
mod survey;
mod top_mean;
mod warp_pass;
mod workgroups;

pub use gpu_context::GpuContext;
pub use gpu_error::GpuError;
pub use gpu_image::GpuImage;
pub use gpu_pipeline::stack_frames_on_gpu;
pub use placed_frame::place_frame_on_gpu;
