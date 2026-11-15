// Fuses one frame's detail level into the stack's as a soft maximum: every frame
// counts, weighted by its detail strength raised to a high power.
//
// Where one frame is clearly the sharpest, it takes nearly all the weight, as in
// `pyramid_select.wgsl`. Where every frame holds only noise, the strengths are alike
// and the frames average out, lowering the noise instead of picking the noisiest frame.
//
// Weights are kept relative to the strongest frame so far, so they never underflow
// in dark areas: a new strongest frame weighs 1, and the sums so far shrink to match.
// `divide_by_weight.wgsl` turns the sums into detail afterwards.

// Matches `BlendParams` in `fusion_pass.rs`.
struct Params {
    width: u32,
    height: u32,
    power: f32,
    _padding: u32,
}

// ITU-R BT.709 luminance weights for linear RGB with sRGB primaries.
// Matches `LUMINANCE_WEIGHTS` in `raster/luminance.rs`.
const LUMINANCE_WEIGHTS = vec3<f32>(0.2126, 0.7152, 0.0722);

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> frame_level: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> weighted_sum: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> total_weight: array<f32>;
@group(0) @binding(4) var<storage, read_write> strongest: array<f32>;

// Detail strength as in `pyramid_select.wgsl`.
fn detail(x: i32, y: i32) -> f32 {
    let column = u32(clamp(x, 0, i32(params.width) - 1));
    let row = u32(clamp(y, 0, i32(params.height) - 1));
    return dot(abs(frame_level[row * params.width + column].rgb), LUMINANCE_WEIGHTS);
}

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.width || id.y >= params.height {
        return;
    }
    var strength = 0.0;
    for (var dy = -1; dy <= 1; dy += 1) {
        for (var dx = -1; dx <= 1; dx += 1) {
            strength += detail(i32(id.x) + dx, i32(id.y) + dy);
        }
    }
    // False for NaN too, so a broken frame never counts.
    if !(strength >= 0.0) {
        return;
    }
    let index = id.y * params.width + id.x;
    let current = strongest[index];
    if strength > current {
        let shrink = pow(current / strength, params.power);
        weighted_sum[index] = weighted_sum[index] * shrink + frame_level[index];
        total_weight[index] = total_weight[index] * shrink + 1.0;
        strongest[index] = strength;
    } else {
        // A strongest of zero means no frame has any detail here yet: all weigh the same.
        var weight = 1.0;
        if current > 0.0 {
            weight = pow(strength / current, params.power);
        }
        weighted_sum[index] += weight * frame_level[index];
        total_weight[index] += weight;
    }
}
