//! Aligning a stack's frames to its reference frame, one frame at a time.

use super::common_area::CommonArea;
use super::gray_image::GrayImage;
use super::gray_pyramid::GrayPyramid;
use super::middle_out::toward_reference;
use super::motion::{Motion, estimate_motion};
use super::similarity::Similarity;
use super::similarity_estimation::estimate_similarity;
use crate::raster::{LinearImage, PixelRect};

/// Frames are halved until their longer edge is at most this long before alignment.
/// A 20 MP frame then aligns at 5 MP, four times faster, and ECC's sub-pixel fit
/// there is still about 0.1 px at full size.
const MAX_ALIGNMENT_EDGE: u32 = 3000;

/// The smallest pyramid level keeps its shorter edge at least this long, so it still
/// has enough pixels for a stable fit.
const MIN_LEVEL_EDGE: u32 = 96;

/// The last frame aligned: the starting point for its neighbour away from the reference.
struct AlignedFrame {
    index: usize,
    pyramid: GrayPyramid,
    /// Maps reference points onto this frame's, in alignment-size coordinates.
    reference_to_frame: Motion,
}

/// Aligns a stack's frames to its reference frame, one frame at a time, and tracks
/// the area that all of them cover.
///
/// Frames should come in [`middle_out_order`](super::middle_out_order), so each
/// frame's neighbour toward the reference was aligned just before it. Neighbours
/// are focused close together and look alike, so the neighbour's transform chained
/// with the small step between them is a reliable starting guess. Each frame is then
/// refined directly against the reference, so errors don't add up along the chain.
pub(crate) struct StackAligner {
    reference_index: usize,
    reference: GrayPyramid,
    /// Full-size pixels per pixel of the alignment pyramids' level 0: a power of two.
    downscale: f64,
    previous: Option<AlignedFrame>,
    common_area: CommonArea,
}

impl StackAligner {
    /// Makes `image`, frame `index` of the stack, the reference for every other frame.
    pub(crate) fn new(index: usize, image: &LinearImage) -> Self {
        let (reference, downscale) = alignment_pyramid(image);
        Self {
            reference_index: index,
            reference,
            downscale,
            previous: None,
            common_area: CommonArea::new(image.size()),
        }
    }

    /// How frame `index` sits relative to the reference, in full-size coordinates:
    /// a similarity for a tripod, a homography for a clear tilt. None for the reference.
    ///
    /// When a fit fails, e.g. on a featureless frame, this keeps the best guess so far
    /// and logs a warning, so one hard frame doesn't stop the stack.
    pub(crate) fn align(&mut self, index: usize, image: &LinearImage) -> Motion {
        if index == self.reference_index {
            return Motion::NONE;
        }
        let (pyramid, _) = alignment_pyramid(image);
        let guess = self.chained_guess(index, &pyramid);
        let reference_to_frame = estimate_motion(&self.reference, &pyramid, &guess)
            .unwrap_or_else(|error| {
                tracing::warn!(
                    "frame {}: cannot refine against the reference ({error}), keeping the chained estimate",
                    index + 1
                );
                guess
            });
        self.previous = Some(AlignedFrame {
            index,
            pyramid,
            reference_to_frame,
        });
        let full_size = reference_to_frame.rescaled(self.downscale);
        self.common_area.include(&full_size.to_homography());
        full_size
    }

    /// The reference's pixels that every frame aligned so far covers, or `None` if none.
    pub(crate) fn common_pixels(&self) -> Option<PixelRect> {
        self.common_area.pixels()
    }

    /// The neighbour's transform, followed by the step from the neighbour to this frame.
    fn chained_guess(&self, index: usize, pyramid: &GrayPyramid) -> Motion {
        let neighbour = toward_reference(index, self.reference_index);
        let Some(previous) = self
            .previous
            .as_ref()
            .filter(|previous| Some(previous.index) == neighbour)
        else {
            // The neighbour is the reference itself, which doesn't move.
            return Motion::NONE;
        };
        match estimate_similarity(&previous.pyramid, pyramid, &Similarity::IDENTITY) {
            Ok(step) => previous.reference_to_frame.then(&step),
            Err(error) => {
                tracing::warn!(
                    "frame {}: cannot align to frame {} ({error}), starting from its transform",
                    index + 1,
                    previous.index + 1
                );
                previous.reference_to_frame
            }
        }
    }
}

/// The frame's luminance, halved until it fits [`MAX_ALIGNMENT_EDGE`], as a pyramid;
/// and how many full-size pixels one pixel of its level 0 spans.
fn alignment_pyramid(image: &LinearImage) -> (GrayPyramid, f64) {
    let mut base = GrayImage::from_linear(image);
    let mut downscale = 1.0;
    while base.size().width.max(base.size().height) > MAX_ALIGNMENT_EDGE {
        base = base.half_size();
        downscale *= 2.0;
    }
    (GrayPyramid::new(base, MIN_LEVEL_EDGE), downscale)
}
