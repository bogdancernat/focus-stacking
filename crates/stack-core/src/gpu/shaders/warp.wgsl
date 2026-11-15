// Warps a frame onto the reference's pixel grid. For each output pixel, a homography
// gives the matching point in the frame, which is sampled bilinearly. Coordinates are
// continuous, with pixel (x, y) centred at (x + 0.5, y + 0.5).
//
// Points outside the frame repeat its edge pixels. The stack is cropped to the area
// every frame covers, which is computed from the transforms on the CPU.

// Matches `WarpParams` in `warp_pass.rs`.
struct Params {
    // Maps reference points to frame points, as homogeneous coordinates.
    reference_to_frame: mat3x3<f32>,
    width: u32,
    height: u32,
    _padding: vec2<u32>,
}

// Below this, a homogeneous w counts as zero: the point maps to infinity.
const MIN_HOMOGENEOUS_W = 1e-6;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> frame: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> warped: array<vec4<f32>>;

fn frame_pixel(x: u32, y: u32) -> vec4<f32> {
    return frame[y * params.width + x];
}

// Bilinear sample at pixel-index coordinates, clamped to the frame. Outside the
// frame this repeats edge pixels rather than black, so no fake edges appear.
fn sample_clamped(position: vec2<f32>) -> vec4<f32> {
    let last = vec2<f32>(f32(params.width - 1u), f32(params.height - 1u));
    let clamped = clamp(position, vec2<f32>(0.0), last);
    let top_left = vec2<u32>(floor(clamped));
    let bottom_right = min(top_left + 1u, vec2<u32>(params.width - 1u, params.height - 1u));
    let weight = clamped - floor(clamped);

    let upper = mix(frame_pixel(top_left.x, top_left.y), frame_pixel(bottom_right.x, top_left.y), weight.x);
    let lower = mix(frame_pixel(top_left.x, bottom_right.y), frame_pixel(bottom_right.x, bottom_right.y), weight.x);
    return mix(upper, lower, weight.y);
}

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.width || id.y >= params.height {
        return;
    }
    let index = id.y * params.width + id.x;
    let mapped = params.reference_to_frame * vec3<f32>(f32(id.x) + 0.5, f32(id.y) + 0.5, 1.0);
    if abs(mapped.z) < MIN_HOMOGENEOUS_W {
        warped[index] = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        return;
    }
    // Pixel-index coordinates in the frame: pixel centres at integers.
    let position = mapped.xy / mapped.z - vec2<f32>(0.5);
    warped[index] = sample_clamped(position);
}
