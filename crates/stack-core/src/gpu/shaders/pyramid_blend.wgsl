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
    coarse_width: u32,
    coarse_height: u32,
    power: f32,
    frame_index: f32,
    _padding0: u32,
    _padding1: u32,
}

// ITU-R BT.709 luminance weights for linear RGB with sRGB primaries.
// Matches `LUMINANCE_WEIGHTS` in `raster/luminance.rs`.
const LUMINANCE_WEIGHTS = vec3<f32>(0.2126, 0.7152, 0.0722);

// Matches `pyramid_select.wgsl`.
const BRIGHTNESS_FLOOR = 0.01;

// Matches `pyramid_select.wgsl`.
const FULL_DISTANCE = 3.0;
const FADE_DISTANCE = 2.0;
const MIN_NEARNESS = 1e-6;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> frame_level: array<vec4<f32>>;
// The frame's next coarser Gaussian level, which this detail level was taken from.
@group(0) @binding(2) var<storage, read> frame_coarse: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> gain: array<f32>;
// The index of the frame in focus at each pixel, which may lie between two frames.
@group(0) @binding(4) var<storage, read> guide: array<f32>;
@group(0) @binding(5) var<storage, read_write> weighted_sum: array<vec4<f32>>;
@group(0) @binding(6) var<storage, read_write> total_weight: array<f32>;
@group(0) @binding(7) var<storage, read_write> strongest: array<f32>;

// Detail strength as in `pyramid_select.wgsl`.
fn detail(x: i32, y: i32) -> f32 {
    let column = u32(clamp(x, 0, i32(params.width) - 1));
    let row = u32(clamp(y, 0, i32(params.height) - 1));
    return dot(abs(frame_level[row * params.width + column].rgb), LUMINANCE_WEIGHTS);
}

// Matches `pyramid_select.wgsl`.
fn binomial(offset: i32) -> f32 {
    switch abs(offset) {
        case 0: { return 0.375; }
        case 1: { return 0.25; }
        case 2: { return 0.0625; }
        default: { return 0.0; }
    }
}

// Matches `pyramid_select.wgsl`.
fn local_brightness(x: i32, y: i32) -> f32 {
    let last_x = i32(params.coarse_width) - 1;
    let last_y = i32(params.coarse_height) - 1;
    var sum = 0.0;
    for (var j = -1; j <= 1; j += 1) {
        let coarse_y = y / 2 + j;
        let weight_y = 2.0 * binomial(y - 2 * coarse_y);
        let row = u32(clamp(coarse_y, 0, last_y)) * params.coarse_width;
        for (var i = -1; i <= 1; i += 1) {
            let coarse_x = x / 2 + i;
            let weight_x = 2.0 * binomial(x - 2 * coarse_x);
            let color = frame_coarse[row + u32(clamp(coarse_x, 0, last_x))].rgb;
            sum += weight_x * weight_y * dot(color, LUMINANCE_WEIGHTS);
        }
    }
    return sum;
}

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
    let x = i32(id.x);
    let y = i32(id.y);
    var detail_sum = 0.0;
    for (var dy = -1; dy <= 1; dy += 1) {
        for (var dx = -1; dx <= 1; dx += 1) {
            detail_sum += detail(x + dx, y + dy);
        }
    }
    let frame_gain = gain[0];
    let brightness = max(frame_gain * local_brightness(x, y), BRIGHTNESS_FLOOR);
    let index = id.y * params.width + id.x;
    let strength = nearness(index) * frame_gain * detail_sum / brightness;
    // False for NaN too, so a broken frame never counts.
    if !(strength >= 0.0) {
        return;
    }
    // Colour scaled by the gain, as in `pyramid_select.wgsl`; alpha stays as it is.
    let detail = frame_level[index];
    let value = vec4<f32>(frame_gain * detail.rgb, detail.a);
    let current = strongest[index];
    if strength > current {
        let shrink = pow(current / strength, params.power);
        weighted_sum[index] = weighted_sum[index] * shrink + value;
        total_weight[index] = total_weight[index] * shrink + 1.0;
        strongest[index] = strength;
    } else {
        // A strongest of zero means no frame has any detail here yet: all weigh the same.
        var weight = 1.0;
        if current > 0.0 {
            weight = pow(strength / current, params.power);
        }
        weighted_sum[index] += weight * value;
        total_weight[index] += weight;
    }
}
