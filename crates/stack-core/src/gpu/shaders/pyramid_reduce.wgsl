// Burt and Adelson's REDUCE: blurs a pyramid level with the 5-tap binomial kernel
// [1 4 6 4 1] / 16 along both axes and keeps every second pixel, giving the next,
// half-size level. Pixels past the edge repeat the edge pixel.

// Matches `ReduceParams` in `pyramid_pass.rs`.
struct Params {
    fine_width: u32,
    fine_height: u32,
    coarse_width: u32,
    coarse_height: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> fine: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> coarse: array<vec4<f32>>;

// The binomial kernel's weight `offset` pixels from its centre.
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
    if id.x >= params.coarse_width || id.y >= params.coarse_height {
        return;
    }
    let last_x = i32(params.fine_width) - 1;
    let last_y = i32(params.fine_height) - 1;
    var sum = vec4<f32>(0.0);
    for (var dy = -2; dy <= 2; dy += 1) {
        let y = u32(clamp(i32(id.y) * 2 + dy, 0, last_y));
        var row = vec4<f32>(0.0);
        for (var dx = -2; dx <= 2; dx += 1) {
            let x = u32(clamp(i32(id.x) * 2 + dx, 0, last_x));
            row += binomial(dx) * fine[y * params.fine_width + x];
        }
        sum += binomial(dy) * row;
    }
    coarse[id.y * params.coarse_width + id.x] = sum;
}
