// Works out how much to scale a frame so its overall brightness matches the
// reference frame's: the ratio of their top pyramid levels' total luminance.
//
// Frames of a focus bracket differ slightly in brightness: the effective aperture
// changes as focus moves, and flash or LED light flickers. Fusion takes detail from
// many frames, so uneven brightness would show as blotchy tones. The top level is
// blurred far beyond any defocus, so only brightness differs there, not sharpness.
//
// The outermost ring of top pixels is left out: there, alignment repeats edge pixels,
// and focus breathing moves content in and out of the frame, which isn't exposure.
//
// One invocation does all the work: the top level holds a few hundred pixels at most.

// Matches `GainParams` in `frame_gain.rs`.
struct Params {
    // Size of the top level.
    width: u32,
    height: u32,
    _padding0: u32,
    _padding1: u32,
}

// ITU-R BT.709 luminance weights for linear RGB with sRGB primaries.
// Matches `LUMINANCE_WEIGHTS` in `raster/luminance.rs`.
const LUMINANCE_WEIGHTS = vec3<f32>(0.2126, 0.7152, 0.0722);

// The gain stays within this range, a stop either way. A frame further off, such as
// a flash misfire, is better excluded than brightened into noise.
const MIN_GAIN = 0.5;
const MAX_GAIN = 2.0;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> frame_top: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> reference_top: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> gain: array<f32>;

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x != 0u || id.y != 0u {
        return;
    }
    // A top too small to have an inside is used whole.
    var border = 1u;
    if params.width <= 2u || params.height <= 2u {
        border = 0u;
    }
    var frame_sum = 0.0;
    var reference_sum = 0.0;
    for (var y = border; y < params.height - border; y += 1u) {
        for (var x = border; x < params.width - border; x += 1u) {
            let index = y * params.width + x;
            frame_sum += dot(frame_top[index].rgb, LUMINANCE_WEIGHTS);
            reference_sum += dot(reference_top[index].rgb, LUMINANCE_WEIGHTS);
        }
    }
    var ratio = 1.0;
    // False for NaN too, so a broken frame keeps its brightness.
    if frame_sum > 0.0 && reference_sum > 0.0 {
        ratio = reference_sum / frame_sum;
    }
    // `clamp` also keeps an infinite ratio in range.
    gain[0] = clamp(ratio, MIN_GAIN, MAX_GAIN);
}
