// Folds one frame's top pyramid level into the mean of the frames' top levels so far,
// counting each pixel's frames only as far as they are focused near it.
//
// The top level holds only the image's broadest brightness, which is averaged rather
// than picked. Frames focused far away are left out, since they spread the light of
// blurred highlights over their surroundings. The frame's colour is first scaled by
// its gain (see `frame_gain.wgsl`); alpha stays as it is.

// Matches `TopMeanParams` in `top_mean.rs`.
struct Params {
    width: u32,
    height: u32,
    frame_index: f32,
    _padding: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> frame_top: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> gain: array<f32>;
@group(0) @binding(3) var<storage, read> guide: array<f32>;
@group(0) @binding(4) var<storage, read_write> mean: array<vec4<f32>>;
@group(0) @binding(5) var<storage, read_write> total_weight: array<f32>;

// Matches `pyramid_select.wgsl`.
const FULL_DISTANCE = 3.0;
const FADE_DISTANCE = 2.0;
const MIN_NEARNESS = 1e-6;

// Matches `pyramid_select.wgsl`.
fn nearness(index: u32) -> f32 {
    let distance = abs(params.frame_index - guide[index]);
    return clamp(1.0 - (distance - FULL_DISTANCE) / FADE_DISTANCE, MIN_NEARNESS, 1.0);
}

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.width || id.y >= params.height {
        return;
    }
    let index = id.y * params.width + id.x;
    let top = frame_top[index];
    let value = vec4<f32>(gain[0] * top.rgb, top.a);
    let weight = nearness(index);
    let total = total_weight[index] + weight;
    total_weight[index] = total;
    mean[index] += (value - mean[index]) * (weight / total);
}
