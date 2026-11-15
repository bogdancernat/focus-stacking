//! The sRGB transfer curve, which turns linear light into display values.
//!
//! Constants come from the sRGB standard, IEC 61966-2-1.

/// Linear values at or below this use the straight segment near black.
const LINEAR_CUTOFF: f32 = 0.003_130_8;

/// Slope of the straight segment near black.
const LINEAR_SLOPE: f32 = 12.92;

/// Exponent of the power segment.
const GAMMA: f32 = 2.4;

/// Offset of the power segment, so it meets the straight segment.
const OFFSET: f32 = 0.055;

/// Largest 8-bit value, which encodes 1.0.
const BYTE_MAX: f32 = 255.0;

/// Encodes a linear value in `0.0..=1.0` with the sRGB curve.
fn encode(linear: f32) -> f32 {
    if linear <= LINEAR_CUTOFF {
        linear * LINEAR_SLOPE
    } else {
        (1.0 + OFFSET) * linear.powf(1.0 / GAMMA) - OFFSET
    }
}

/// Encodes a linear value as an 8-bit sRGB value.
///
/// Values outside `0.0..=1.0`, such as recovered highlights, are clipped. NaN becomes 0.
pub(crate) fn encode_byte(linear: f32) -> u8 {
    let display = encode(linear.clamp(0.0, 1.0)) * BYTE_MAX;
    // In 0.0..=255.0 after clamping; NaN saturates to 0 in the cast.
    display.round() as u8
}

/// Converts a linear alpha value to 8 bits. Alpha is not gamma-encoded.
pub(crate) fn alpha_byte(alpha: f32) -> u8 {
    (alpha.clamp(0.0, 1.0) * BYTE_MAX).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_matches_reference_values() {
        assert_eq!(encode_byte(0.0), 0);
        assert_eq!(encode_byte(0.001), 3);
        assert_eq!(encode_byte(0.18), 118);
        assert_eq!(encode_byte(0.5), 188);
        assert_eq!(encode_byte(1.0), 255);
    }

    #[test]
    fn segments_meet_at_the_cutoff() {
        let straight = LINEAR_CUTOFF * LINEAR_SLOPE;
        let power = (1.0 + OFFSET) * LINEAR_CUTOFF.powf(1.0 / GAMMA) - OFFSET;
        assert!((straight - power).abs() < 1e-5, "{straight} vs {power}");
    }

    #[test]
    fn out_of_range_values_are_clipped() {
        assert_eq!(encode_byte(-0.5), 0);
        assert_eq!(encode_byte(3.0), 255);
        assert_eq!(encode_byte(f32::NAN), 0);
        assert_eq!(alpha_byte(1.0), 255);
    }
}
