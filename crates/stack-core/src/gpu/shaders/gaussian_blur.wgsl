// One direction of a separable Gaussian blur over a single-channel f32 image.
// Matches `blur_rows` and `blur_columns` in `stack/gaussian_blur.rs`, the CPU reference.
// Pixels past the edge repeat the edge pixel.

// Matches `BlurParams` in `blur_pass.rs`.
struct Params {
    width: u32,
    height: u32,
    // 0 blurs along rows, 1 along columns.
    axis: u32,
    _padding: u32,
}

const AXIS_ROWS = 0u;

@group(0) @binding(0) var<uniform> params: Params;
// `2 × radius + 1` normalized weights, centre in the middle.
@group(0) @binding(1) var<storage, read> weights: array<f32>;
@group(0) @binding(2) var<storage, read> source_map: array<f32>;
@group(0) @binding(3) var<storage, read_write> blurred_map: array<f32>;

// `position + index - radius`, clamped to `0..=last`, without going below zero in u32.
fn clamped(position: u32, index: u32, radius: u32, last: u32) -> u32 {
    return min(max(position + index, radius) - radius, last);
}

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let x = id.x;
    let y = id.y;
    if x >= params.width || y >= params.height {
        return;
    }
    let count = arrayLength(&weights);
    let radius = count / 2u;

    var sum = 0.0;
    for (var index = 0u; index < count; index++) {
        var source_x = x;
        var source_y = y;
        if params.axis == AXIS_ROWS {
            source_x = clamped(x, index, radius, params.width - 1u);
        } else {
            source_y = clamped(y, index, radius, params.height - 1u);
        }
        sum += weights[index] * source_map[source_y * params.width + source_x];
    }
    blurred_map[y * params.width + x] = sum;
}
