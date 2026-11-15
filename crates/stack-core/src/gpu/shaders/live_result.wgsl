// Shrinks the running blend into a small preview for the live view, without touching
// the sums: each output pixel averages a `factor` × `factor` block of normalized
// pixels, normalized as `normalize.wgsl` does.

// Matches `LiveResultParams` in `live_result_pass.rs`.
struct Params {
    // The preview's size.
    width: u32,
    height: u32,
    // Width of the full-size sums.
    source_width: u32,
    // Full-size pixels per preview pixel, along each axis.
    factor: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> weighted_sum: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> total_weight: array<f32>;
@group(0) @binding(3) var<storage, read_write> preview: array<vec4<f32>>;

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.width || id.y >= params.height {
        return;
    }
    var sum = vec3<f32>(0.0);
    for (var dy = 0u; dy < params.factor; dy += 1u) {
        let row = (id.y * params.factor + dy) * params.source_width;
        for (var dx = 0u; dx < params.factor; dx += 1u) {
            let source = row + id.x * params.factor + dx;
            sum += weighted_sum[source].rgb / total_weight[source];
        }
    }
    let count = f32(params.factor * params.factor);
    preview[id.y * params.width + id.x] = vec4<f32>(sum / count, 1.0);
}
