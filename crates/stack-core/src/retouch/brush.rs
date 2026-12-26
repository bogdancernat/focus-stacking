//! A round brush: how strongly it covers a pixel, by distance from its centre.

/// The narrowest a brush's edge can be, in pixels, so hard edges aren't jagged.
const MIN_EDGE_WIDTH: f32 = 1.0;

/// A round brush, sized in pixels of the result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Brush {
    /// Distance from the centre at which the brush stops covering, in pixels.
    pub radius: f32,
    /// How much of the radius fades out, from 0, a hard edge, to 1, fading from the
    /// centre on.
    pub softness: f32,
}

impl Brush {
    /// How far inside its radius the brush starts to fade, in pixels.
    pub fn edge_width(&self) -> f32 {
        (self.radius * self.softness.clamp(0.0, 1.0)).max(MIN_EDGE_WIDTH)
    }

    /// How much the brush covers a point `distance` pixels from its centre, from 0, not
    /// at all, to 1, fully.
    pub fn coverage(&self, distance: f32) -> f32 {
        if distance >= self.radius {
            return 0.0;
        }
        let inside = ((self.radius - distance) / self.edge_width()).min(1.0);
        // Smoothstep: starts and ends level, so neither end of the fade shows as a ring.
        inside * inside * (3.0 - 2.0 * inside)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_soft_edge_fades_from_the_core_to_the_radius() {
        let brush = Brush {
            radius: 10.0,
            softness: 0.5,
        };
        assert_eq!(brush.coverage(0.0), 1.0);
        assert_eq!(brush.coverage(5.0), 1.0);
        assert_eq!(brush.coverage(7.5), 0.5);
        assert!(brush.coverage(6.0) > brush.coverage(9.0));
        assert_eq!(brush.coverage(10.0), 0.0);
        assert_eq!(brush.coverage(50.0), 0.0);
    }

    #[test]
    fn a_hard_edge_still_fades_over_one_pixel() {
        let brush = Brush {
            radius: 10.0,
            softness: 0.0,
        };
        assert_eq!(brush.coverage(9.0), 1.0);
        assert_eq!(brush.coverage(9.5), 0.5);
    }
}
