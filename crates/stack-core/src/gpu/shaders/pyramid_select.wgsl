// Fuses one frame's detail level into the stack's: at each pixel, keeps the frame
// whose detail around it is strongest so far.
//
// Detail strength is the absolute detail of the pixel and its 8 neighbours, with the
// channels weighted like luminance. Summing a neighbourhood keeps a single noisy pixel
// from winning on its own; weighting channels instead of taking luminance first keeps
// edges between colours of equal brightness.
//
// The strength is contrast: detail divided by the local brightness it sits on, the
// next coarser Gaussian level expanded. In linear light, the soft edge of a blurred
// highlight spreading into a dark area carries far more absolute detail than the dark
// area's own sharp texture, and would win, as a halo. Relative to the brightness each
// frame has there, the sharp texture wins.
//
// Only frames focused near the pixel compete. In others, objects in front may be blurred
// so far that their light covers the pixel.
//
// The frame's colour is first scaled by its gain, which evens out its brightness with
// the reference frame's (see `frame_gain.wgsl`). Alpha stays as it is.

// Matches `SelectParams` in `fusion_pass.rs`.
struct Params {
    width: u32,
    height: u32,
    coarse_width: u32,
    coarse_height: u32,
    frame_index: f32,
    _padding0: u32,
    _padding1: u32,
    _padding2: u32,
}

// ITU-R BT.709 luminance weights for linear RGB with sRGB primaries.
// Matches `LUMINANCE_WEIGHTS` in `raster/luminance.rs`.
const LUMINANCE_WEIGHTS = vec3<f32>(0.2126, 0.7152, 0.0722);

// Local brightness below this, about 1% of white, counts as this much. In deep shadow
// detail then counts as absolute rather than relative, so noise there isn't taken for
// strong contrast. Matches `pyramid_blend.wgsl`.
const BRIGHTNESS_FLOOR = 0.01;

// A frame counts fully up to this many frames from the one in focus, then fades out over
// this many more. Beyond that, blur from objects in front could spill in. Wide enough
// for things at different depths side by side, like a chain's links. Tuned on real stacks.
const FULL_DISTANCE = 3.0;
const FADE_DISTANCE = 2.0;

// What a frame outside that range still counts: enough to fill the live result until a
// nearer frame arrives, and too little to matter after that.
const MIN_NEARNESS = 1e-6;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> frame_level: array<vec4<f32>>;
// The frame's next coarser Gaussian level, which this detail level was taken from.
@group(0) @binding(2) var<storage, read> frame_coarse: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> gain: array<f32>;
// The index of the frame in focus at each pixel, which may lie between two frames.
@group(0) @binding(4) var<storage, read> guide: array<f32>;
@group(0) @binding(5) var<storage, read_write> fused_level: array<vec4<f32>>;
@group(0) @binding(6) var<storage, read_write> strongest: array<f32>;

fn detail(x: i32, y: i32) -> f32 {
    let column = u32(clamp(x, 0, i32(params.width) - 1));
    let row = u32(clamp(y, 0, i32(params.height) - 1));
    return dot(abs(frame_level[row * params.width + column].rgb), LUMINANCE_WEIGHTS);
}

// The binomial kernel's weight `offset` fine pixels from its centre.
// Matches `pyramid_expand_add.wgsl`.
fn binomial(offset: i32) -> f32 {
    switch abs(offset) {
        case 0: { return 0.375; }
        case 1: { return 0.25; }
        case 2: { return 0.0625; }
        default: { return 0.0; }
    }
}

// The coarse level's luminance expanded to fine pixel (x, y), as EXPAND computes it
// in `pyramid_expand_add.wgsl`.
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

// How much the frame counts at pixel `index`, by how near it is focused to it.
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
    if strength > strongest[index] {
        strongest[index] = strength;
        let detail = frame_level[index];
        fused_level[index] = vec4<f32>(frame_gain * detail.rgb, detail.a);
    }
}
