//! Where the viewer draws the image: fitted to its area, or zoomed and panned.

use eframe::egui;
use egui::{Pos2, Rect, Vec2};

use crate::ui::thumbnail_view;

/// Zooming in stops at this many screen pixels per image pixel: single pixels are
/// plain to see well before it.
const MAX_SCREEN_PIXELS_PER_IMAGE_PIXEL: f32 = 16.0;

/// The middle of the image, in texture coordinates.
const IMAGE_CENTRE: Pos2 = Pos2::new(0.5, 0.5);

/// How the viewer places the image in its area.
///
/// Kept in texture coordinates, not pixels, so the view holds when the embedded
/// JPEG gives way to the larger RAW, and when switching between frame and result.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Viewport {
    /// The whole image, as large as fits.
    #[default]
    Fit,
    /// Zoomed in or out, and panned.
    Zoomed {
        /// Width the image is drawn at, in points.
        width: f32,
        /// The image point at the middle of the area, in texture coordinates:
        /// (0, 0) is the top-left corner, (1, 1) the bottom-right.
        centre: Pos2,
    },
}

impl Viewport {
    /// The image point at the middle of the area, in texture coordinates.
    pub fn centre(self) -> Pos2 {
        match self {
            Self::Fit => IMAGE_CENTRE,
            Self::Zoomed { centre, .. } => centre,
        }
    }

    /// Where to draw an image of `image_size` pixels in `area`.
    pub fn image_rect(self, image_size: Vec2, area: Rect) -> Rect {
        match self {
            Self::Fit => thumbnail_view::fit_within(image_size, area),
            Self::Zoomed { width, centre } => {
                let size = Vec2::new(width, width * image_size.y / image_size.x);
                Rect::from_min_size(area.center() - centre.to_vec2() * size, size)
            }
        }
    }

    /// Zoomed by `factor` about the screen point `anchor`, which stays over the same
    /// image point. Zooming out past the fitted size returns to [`Viewport::Fit`].
    pub fn zoomed(
        self,
        factor: f32,
        anchor: Pos2,
        image_size: Vec2,
        area: Rect,
        pixels_per_point: f32,
    ) -> Self {
        let rect = self.image_rect(image_size, area);
        let fit_width = thumbnail_view::fit_within(image_size, area).width();
        let max_width = image_size.x * MAX_SCREEN_PIXELS_PER_IMAGE_PIXEL / pixels_per_point;
        let width = (rect.width() * factor).min(max_width.max(fit_width));
        if factor < 1.0 && width <= fit_width {
            return Self::Fit;
        }
        let anchor_on_image = (anchor - rect.min) / rect.size();
        let size = rect.size() * (width / rect.width());
        let min = anchor - anchor_on_image * size;
        Self::showing(Rect::from_min_size(min, size), area)
    }

    /// Moved by `delta` points. A fitted image stays put.
    pub fn panned(self, delta: Vec2, image_size: Vec2, area: Rect) -> Self {
        match self {
            Self::Fit => Self::Fit,
            Self::Zoomed { .. } => {
                let rect = self.image_rect(image_size, area);
                Self::showing(rect.translate(delta), area)
            }
        }
    }

    /// At 100%: one image pixel per screen pixel, about the same centre.
    pub fn actual_pixels(self, image_size: Vec2, pixels_per_point: f32) -> Self {
        Self::Zoomed {
            width: image_size.x / pixels_per_point,
            centre: self.centre(),
        }
    }

    /// The zoomed view that draws the image at `rect`, kept so the image always
    /// covers the middle of `area`.
    fn showing(rect: Rect, area: Rect) -> Self {
        let centre = ((area.center() - rect.min) / rect.size()).to_pos2();
        Self::Zoomed {
            width: rect.width(),
            centre: centre.clamp(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        }
    }
}
