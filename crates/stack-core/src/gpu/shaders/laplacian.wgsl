// Unblurred sharpness: the absolute 4-neighbour Laplacian of each pixel's luminance.
// Matches `abs_laplacian` in `stack/focus_measure.rs`, the CPU reference.
// Pixels past the edge repeat the edge pixel.

// Matches `LaplacianParams` in `laplacian_pass.rs`.
struct Params {
    width: u32,
    height: u32,
    _padding: vec2<u32>,
}

// ITU-R BT.709 luminance weights for linear RGB with sRGB primaries.
// Matches `LUMINANCE_WEIGHTS` in `raster/luminance.rs`.
const LUMINANCE_WEIGHTS = vec3<f32>(0.2126, 0.7152, 0.0722);

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> image: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> sharpness: array<f32>;

fn luminance(x: u32, y: u32) -> f32 {
    return dot(image[y * params.width + x].rgb, LUMINANCE_WEIGHTS);
}

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let x = id.x;
    let y = id.y;
    if x >= params.width || y >= params.height {
        return;
    }
    let left = max(x, 1u) - 1u;
    let right = min(x + 1u, params.width - 1u);
    let above = max(y, 1u) - 1u;
    let below = min(y + 1u, params.height - 1u);

    let centre = luminance(x, y);
    let laplacian = luminance(x, above) + luminance(x, below)
        + luminance(left, y) + luminance(right, y) - 4.0 * centre;
    sharpness[y * params.width + x] = abs(laplacian);
}
