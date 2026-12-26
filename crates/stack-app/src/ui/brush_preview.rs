//! The source frame shown inside the brush, as painting there would copy it.

use std::f32::consts::TAU;

use eframe::egui;
use egui::epaint::{Mesh, Vertex};
use egui::{Color32, Painter, Pos2, Rect, Shape, TextureId, Vec2};
use stack_core::Brush;

/// Corners of each ring: enough for a large brush to look round.
const SEGMENTS: u32 = 64;

/// Rings across the brush's soft edge, which follow its fade closely.
const EDGE_RINGS: u32 = 8;

/// Paints `texture`, which covers `image`, inside `brush` around `center`, as strongly
/// as the brush would copy it. `scale` is screen points per image pixel.
pub fn paint(
    painter: &Painter,
    texture: TextureId,
    image: Rect,
    center: Pos2,
    brush: Brush,
    scale: f32,
) {
    let mut mesh = Mesh::with_texture(texture);
    let mut add = |position: Pos2, strength: f32| {
        let uv = ((position - image.min) / image.size()).to_pos2();
        // Premultiplied, so this fades the frame out evenly.
        let color = Color32::from_white_alpha((strength * 255.0).round() as u8);
        mesh.vertices.push(Vertex {
            pos: position,
            uv,
            color,
        });
    };
    add(center, 1.0);
    let core = (brush.radius - brush.edge_width()).max(0.0);
    for ring in 0..=EDGE_RINGS {
        let distance = core + (brush.radius - core) * ring as f32 / EDGE_RINGS as f32;
        for corner in 0..SEGMENTS {
            let angle = corner as f32 / SEGMENTS as f32 * TAU;
            let position = center + Vec2::angled(angle) * distance * scale;
            add(position, brush.coverage(distance));
        }
    }
    let at = |ring: u32, corner: u32| 1 + ring * SEGMENTS + corner % SEGMENTS;
    for corner in 0..SEGMENTS {
        mesh.add_triangle(0, at(0, corner), at(0, corner + 1));
        for ring in 0..EDGE_RINGS {
            let (inner, outer) = (at(ring, corner), at(ring + 1, corner));
            let (next_inner, next_outer) = (at(ring, corner + 1), at(ring + 1, corner + 1));
            mesh.add_triangle(inner, outer, next_outer);
            mesh.add_triangle(inner, next_outer, next_inner);
        }
    }
    // Past the image's edge the texture would only repeat its last pixels.
    painter
        .with_clip_rect(painter.clip_rect().intersect(image))
        .add(Shape::mesh(mesh));
}
