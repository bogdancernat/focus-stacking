// Widens the range of colours seen at each pixel by one frame's, where the frame is
// focused near it. Works at half size: each pixel covers the 4 × 4 full-size pixels
// around it, so the range allows for slight misalignment.
//
// Besides each channel's values, keeps the range of its share of the colour, which is
// the tint. Channels that are each in range can still mix to a tint no frame has.

// Matches `TrackParams` in `color_range.rs`.
struct Params {
    full_width: u32,
    full_height: u32,
    // Size of the half-size range.
    width: u32,
    height: u32,
    frame_index: f32,
    _padding0: u32,
    _padding1: u32,
    _padding2: u32,
}

// How far from the frame in focus a frame still counts: as far as it can add any detail.
// The sum of `FULL_DISTANCE` and `FADE_DISTANCE` in `pyramid_select.wgsl`.
const MAX_DISTANCE = 5.0;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> frame: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> gain: array<f32>;
// The index of the frame in focus at each half-size pixel.
@group(0) @binding(3) var<storage, read> guide: array<f32>;
// Alpha is 1 once a frame has counted, and 0 before.
@group(0) @binding(4) var<storage, read_write> lowest: array<vec4<f32>>;
@group(0) @binding(5) var<storage, read_write> highest: array<vec4<f32>>;
@group(0) @binding(6) var<storage, read_write> lowest_share: array<vec4<f32>>;
@group(0) @binding(7) var<storage, read_write> highest_share: array<vec4<f32>>;

// Keeps shares finite where a colour is black.
const MIN_SUM = 1e-6;

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.width || id.y >= params.height {
        return;
    }
    let index = id.y * params.width + id.x;
    if abs(params.frame_index - guide[index]) >= MAX_DISTANCE {
        return;
    }
    let last = vec2<i32>(i32(params.full_width) - 1, i32(params.full_height) - 1);
    let corner = 2 * vec2<i32>(id.xy) - 1;
    var low = vec3<f32>(1e30);
    var high = vec3<f32>(0.0);
    var low_share = vec3<f32>(1.0);
    var high_share = vec3<f32>(0.0);
    // Four blocks of 2 × 2. A single pixel's tint is mostly noise in the shadows, so
    // shares are taken of each block's sum.
    for (var block = 0; block < 4; block += 1) {
        var sum = vec3<f32>(0.0);
        for (var pixel = 0; pixel < 4; pixel += 1) {
            let offset = 2 * vec2<i32>(block % 2, block / 2) + vec2<i32>(pixel % 2, pixel / 2);
            let at = vec2<u32>(clamp(corner + offset, vec2<i32>(0), last));
            let color = gain[0] * frame[at.y * params.full_width + at.x].rgb;
            low = min(low, color);
            high = max(high, color);
            sum += color;
        }
        let share = sum / max(sum.r + sum.g + sum.b, MIN_SUM);
        low_share = min(low_share, share);
        high_share = max(high_share, share);
    }
    if lowest[index].a > 0.0 {
        low = min(low, lowest[index].rgb);
        high = max(high, highest[index].rgb);
        low_share = min(low_share, lowest_share[index].rgb);
        high_share = max(high_share, highest_share[index].rgb);
    }
    lowest_share[index] = vec4<f32>(low_share, 0.0);
    highest_share[index] = vec4<f32>(high_share, 0.0);
    lowest[index] = vec4<f32>(low, 1.0);
    highest[index] = vec4<f32>(high, 1.0);
}
