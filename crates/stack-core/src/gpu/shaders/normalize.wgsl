// Turns the weighted color sums into the stacked image, in place: divides by the
// total weight and sets alpha to 1. Matches `Accumulator::finish` in `stack/accumulator.rs`.

// Matches `NormalizeParams` in `gpu_accumulator.rs`.
struct Params {
    width: u32,
    height: u32,
    _padding: vec2<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read_write> weighted_sum: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> total_weight: array<f32>;

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.width || id.y >= params.height {
        return;
    }
    let index = id.y * params.width + id.x;
    let color = weighted_sum[index].rgb / total_weight[index];
    weighted_sum[index] = vec4<f32>(color, 1.0);
}
