// Blends one frame into the running per-pixel sums, weighted by its sharpness.
// Matches the blending half of `Accumulator::add` in `stack/accumulator.rs`, plus the
// sharpness power that the CPU's `FocusMeasure::measure` applies. The depth map half
// is `track_sharpest.wgsl`. Frames may come in any order.

// Matches `AccumulateParams` in `gpu_accumulator.rs`.
struct Params {
    width: u32,
    height: u32,
    sharpness_power: f32,
    // Added to every weight, so a pixel where every frame scores zero averages them all.
    weight_floor: f32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> frame: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> sharpness: array<f32>;
@group(0) @binding(3) var<storage, read_write> weighted_sum: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> total_weight: array<f32>;

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.width || id.y >= params.height {
        return;
    }
    let index = id.y * params.width + id.x;
    let pixel_sharpness = sharpness[index];

    var weight = params.weight_floor;
    // False for NaN too, so NaN counts as zero, like the CPU's `max(0.0)`.
    if pixel_sharpness > 0.0 {
        weight += pow(pixel_sharpness, params.sharpness_power);
    }

    weighted_sum[index] += vec4<f32>(weight * frame[index].rgb, 0.0);
    total_weight[index] += weight;
}
