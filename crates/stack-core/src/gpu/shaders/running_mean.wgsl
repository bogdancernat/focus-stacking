// Folds one frame's top pyramid level into the mean of all frames' top levels so far.
// The top level holds only the image's broadest brightness, which is averaged rather
// than picked, so the stack's overall tone stays steady. The frame's colour is first
// scaled by its gain (see `frame_gain.wgsl`); alpha stays as it is.

// Matches `MeanParams` in `fusion_pass.rs`.
struct Params {
    width: u32,
    height: u32,
    // Frames in the mean, this one included.
    frame_count: u32,
    _padding: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> frame_top: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> gain: array<f32>;
@group(0) @binding(3) var<storage, read_write> mean: array<vec4<f32>>;

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.width || id.y >= params.height {
        return;
    }
    let index = id.y * params.width + id.x;
    let top = frame_top[index];
    let value = vec4<f32>(gain[0] * top.rgb, top.a);
    mean[index] += (value - mean[index]) / f32(params.frame_count);
}
