// Fuses one frame's detail level into the stack's: at each pixel, keeps the frame
// whose detail around it is strongest so far.
//
// Detail strength is the absolute detail of the pixel and its 8 neighbours, with the
// channels weighted like luminance. Summing a neighbourhood keeps a single noisy pixel
// from winning on its own; weighting channels instead of taking luminance first keeps
// edges between colours of equal brightness.

// Matches `SelectParams` in `pyramid_fusion.rs`.
struct Params {
    width: u32,
    height: u32,
    _padding0: u32,
    _padding1: u32,
}

// ITU-R BT.709 luminance weights for linear RGB with sRGB primaries.
// Matches `LUMINANCE_WEIGHTS` in `raster/luminance.rs`.
const LUMINANCE_WEIGHTS = vec3<f32>(0.2126, 0.7152, 0.0722);

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> frame_level: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> fused_level: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> strongest: array<f32>;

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
    let index = id.y * params.width + id.x;
    // False for NaN too, so a broken frame never wins.
    if strength > strongest[index] {
        strongest[index] = strength;
        fused_level[index] = frame_level[index];
    }
}
