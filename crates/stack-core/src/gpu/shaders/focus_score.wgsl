// How much in focus a frame is at each pixel of its quarter-size pyramid level: the
// contrast of its half-size level's detail, squared.
//
// Contrast is measured against brightness, for two reasons. The light a blurred
// highlight spreads carries its own detail and noise, which in absolute terms can
// exceed the texture of the dark surface it falls on. And noise grows with brightness.
// Relative to brightness, a surface scores highest where it is itself in focus.

// Matches `ScoreParams` in `focus_survey.rs`.
struct Params {
    // Size of the half-size level.
    fine_width: u32,
    fine_height: u32,
    // Size of the quarter-size level, and of the scores.
    width: u32,
    height: u32,
}

// ITU-R BT.709 luminance weights for linear RGB with sRGB primaries.
// Matches `LUMINANCE_WEIGHTS` in `raster/luminance.rs`.
const LUMINANCE_WEIGHTS = vec3<f32>(0.2126, 0.7152, 0.0722);

// Together, these keep noise from scoring as contrast in shadows: noise variance is
// partly in proportion to brightness, and partly constant. Tuned on real stacks.
const SHOT_NOISE = 0.02;
const READ_NOISE = 1e-5;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> fine: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> coarse: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> scores: array<f32>;

// The binomial kernel's weight `offset` pixels from its centre.
// Matches `pyramid_reduce.wgsl`.
fn binomial(offset: i32) -> f32 {
    switch abs(offset) {
        case 0: { return 0.375; }
        case 1: { return 0.25; }
        case 2: { return 0.0625; }
        default: { return 0.0; }
    }
}

// The coarse level's luminance expanded to fine pixel (x, y), as in
// `pyramid_expand_add.wgsl`.
fn local_brightness(x: i32, y: i32) -> f32 {
    var sum = 0.0;
    for (var j = -1; j <= 1; j += 1) {
        let coarse_y = y / 2 + j;
        let weight_y = 2.0 * binomial(y - 2 * coarse_y);
        let row = u32(clamp(coarse_y, 0, i32(params.height) - 1)) * params.width;
        for (var i = -1; i <= 1; i += 1) {
            let coarse_x = x / 2 + i;
            let weight_x = 2.0 * binomial(x - 2 * coarse_x);
            let column = u32(clamp(coarse_x, 0, i32(params.width) - 1));
            sum += weight_x * weight_y * dot(coarse[row + column].rgb, LUMINANCE_WEIGHTS);
        }
    }
    return sum;
}

fn squared_contrast(x: i32, y: i32) -> f32 {
    let brightness = local_brightness(x, y);
    let color = fine[u32(y) * params.fine_width + u32(x)].rgb;
    let detail = dot(color, LUMINANCE_WEIGHTS) - brightness;
    return detail * detail / (brightness * brightness + SHOT_NOISE * brightness + READ_NOISE);
}

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.width || id.y >= params.height {
        return;
    }
    let last_x = i32(params.fine_width) - 1;
    let last_y = i32(params.fine_height) - 1;
    var sum = 0.0;
    for (var dy = -2; dy <= 2; dy += 1) {
        let y = clamp(i32(id.y) * 2 + dy, 0, last_y);
        for (var dx = -2; dx <= 2; dx += 1) {
            let x = clamp(i32(id.x) * 2 + dx, 0, last_x);
            sum += binomial(dx) * binomial(dy) * squared_contrast(x, y);
        }
    }
    scores[id.y * params.width + id.x] = sum;
}
