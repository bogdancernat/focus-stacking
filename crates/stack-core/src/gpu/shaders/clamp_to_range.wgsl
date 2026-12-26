// Clamps the stacked image to the range of colours `track_range.wgsl` saw, in place:
// first each channel, then the tint, at the same overall brightness.

// Matches `ClampParams` in `color_range.rs`.
struct Params {
    full_width: u32,
    full_height: u32,
    // Width of the half-size range.
    width: u32,
    _padding: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> lowest: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> highest: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> lowest_share: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read> highest_share: array<vec4<f32>>;
@group(0) @binding(5) var<storage, read_write> image: array<vec4<f32>>;

// How far a channel's share of the colour may lie outside the range: room for tints
// finer than the blocks the range was measured in.
const SHARE_TOLERANCE = 0.01;

// Matches `track_range.wgsl`.
const MIN_SUM = 1e-6;

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.full_width || id.y >= params.full_height {
        return;
    }
    let cell = (id.y / 2u) * params.width + id.x / 2u;
    // No frame counted here, so there is nothing to compare with.
    if lowest[cell].a == 0.0 {
        return;
    }
    let index = id.y * params.full_width + id.x;
    let color = clamp(image[index].rgb, lowest[cell].rgb, highest[cell].rgb);
    let sum = max(color.r + color.g + color.b, MIN_SUM);
    let share = clamp(
        color / sum,
        lowest_share[cell].rgb - SHARE_TOLERANCE,
        highest_share[cell].rgb + SHARE_TOLERANCE,
    );
    // Clamped shares may no longer add up to 1.
    let tinted = share * sum / max(share.r + share.g + share.b, MIN_SUM);
    image[index] = vec4<f32>(tinted, image[index].a);
}
