// Turns a soft-fused detail level's weighted sums into its detail, in place.
// Every pixel's total weight is at least 1 once a frame is in: the strongest frame weighs 1.

// Matches `DivideParams` in `fusion_pass.rs`.
struct Params {
    width: u32,
    height: u32,
    _padding0: u32,
    _padding1: u32,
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
    weighted_sum[index] = weighted_sum[index] / total_weight[index];
}
