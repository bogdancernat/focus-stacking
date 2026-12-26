// Keeps, per pixel, the frame with the highest focus score so far, that score, and the
// sum of all scores, which shows how clearly the frame stands out from the others.

// Matches `TrackParams` in `focus_survey.rs`.
struct Params {
    width: u32,
    height: u32,
    frame_index: f32,
    _padding: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> scores: array<f32>;
// Frame index, its score, the sum of all scores, and an unused zero.
@group(0) @binding(2) var<storage, read_write> best: array<vec4<f32>>;

// Matches `WORKGROUP_SIDE` in `workgroups.rs`.
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= params.width || id.y >= params.height {
        return;
    }
    let index = id.y * params.width + id.x;
    let score = scores[index];
    // False for NaN too, so a broken frame never counts.
    if !(score > 0.0) {
        return;
    }
    let so_far = best[index];
    if score > so_far.y {
        best[index] = vec4<f32>(params.frame_index, score, so_far.z + score, 0.0);
    } else {
        best[index].z = so_far.z + score;
    }
}
