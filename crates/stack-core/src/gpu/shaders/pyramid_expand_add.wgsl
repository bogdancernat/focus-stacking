// Burt and Adelson's EXPAND, combined into the level below in place: upsamples a
// coarse pyramid level to the size of the finer level with the same binomial kernel
// as REDUCE, then adds it, times `scale`, to the finer level.
//
// A scale of -1 turns a Gaussian level into its detail (Laplacian) level; +1 undoes
// that and rebuilds the image. Both use this one shader, so rebuilding is exact.
// Coarse pixels past the edge repeat the edge pixel.

// Matches `ExpandParams` in `pyramid_pass.rs`.
struct Params {
    fine_width: u32,
    fine_height: u32,
    coarse_width: u32,
    coarse_height: u32,
    scale: f32,
    _padding0: u32,
    _padding1: u32,
    _padding2: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> coarse: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> fine: array<vec4<f32>>;

// The binomial kernel's weight `offset` fine pixels from its centre.
fn binomial(offset: i32) -> f32 {
    switch abs(offset) {
        case 0: { return 0.375; }
        case 1: { return 0.25; }
        case 2: { return 0.0625; }
        default: { return 0.0; }
    }
}

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.fine_width || id.y >= params.fine_height {
        return;
    }
    let x = i32(id.x);
    let y = i32(id.y);
    let last_x = i32(params.coarse_width) - 1;
    let last_y = i32(params.coarse_height) - 1;
    // Coarse pixel c sits on fine pixel 2c. An even fine pixel takes 1/8, 6/8 and 1/8
    // of the three coarse pixels around it; an odd one, half of each of its two
    // neighbours. Doubling the kernel's weights gives exactly that, per axis.
    var sum = vec4<f32>(0.0);
    for (var j = -1; j <= 1; j += 1) {
        let coarse_y = y / 2 + j;
        let weight_y = 2.0 * binomial(y - 2 * coarse_y);
        let row = u32(clamp(coarse_y, 0, last_y)) * params.coarse_width;
        for (var i = -1; i <= 1; i += 1) {
            let coarse_x = x / 2 + i;
            let weight_x = 2.0 * binomial(x - 2 * coarse_x);
            sum += weight_x * weight_y * coarse[row + u32(clamp(coarse_x, 0, last_x))];
        }
    }
    let index = id.y * params.fine_width + id.x;
    fine[index] += params.scale * sum;
}
