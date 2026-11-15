//! Corner features for the coarse alignment of handheld frames: FAST corners with
//! BRIEF descriptors, matched between neighbouring frames.

use image::GrayImage as ByteImage;
use imageproc::binary_descriptors::brief::{BriefDescriptor, TestPair, brief};
use imageproc::binary_descriptors::{BinaryDescriptor, match_binary_descriptors};
use imageproc::corners::corners_fast9;
use imageproc::point::Point;
use imageproc::suppress::local_maxima;
use nalgebra::Point2;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use super::gray_image::GrayImage;
use super::gray_pyramid::GrayPyramid;
use crate::raster::srgb;

/// Features are found on the largest pyramid level whose longer edge fits this:
/// about a quarter of a 20 MP frame's width. Corners are plentiful there, and fast to find.
const MAX_FEATURE_EDGE: u32 = 1600;

/// How much brighter or darker than its ring a pixel must be to count as a FAST
/// corner, in 8-bit sRGB levels.
const FAST_THRESHOLD: u8 = 20;

/// A corner must be the strongest within this many pixels, so corners spread out
/// instead of bunching along strong edges.
const SUPPRESSION_RADIUS: u32 = 4;

/// The strongest corners kept per frame: plenty for a robust fit, quick to match.
const MAX_CORNERS: usize = 2000;

/// Length of a BRIEF descriptor, in bits. imageproc needs a multiple of 128.
const DESCRIPTOR_BITS: usize = 256;

/// Matches whose descriptors differ in more bits than this are rejected:
/// about a fifth of the bits, which unrelated patches easily exceed.
const MAX_HAMMING_DISTANCE: u32 = 48;

/// BRIEF compares pixels in a 31 × 31 patch, so corners must be this far from the edge.
const BRIEF_MARGIN: u32 = 17;

/// Seed of the matcher's random hashing, so runs give the same matches.
const MATCH_SEED: u64 = 0x5EED;

/// The same scene point in two frames, in level-0 coordinates of their alignment
/// pyramids, with pixel centres at `x + 0.5`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PointMatch {
    pub(crate) from: Point2<f64>,
    pub(crate) to: Point2<f64>,
}

/// A frame's corners and their descriptors.
pub(crate) struct FrameFeatures {
    descriptors: Vec<BriefDescriptor>,
    /// Level-0 pixels per pixel of the level the features were found on.
    scale: f64,
}

/// Finds and matches corner features.
///
/// Every frame is described with the same BRIEF tests, drawn for the first frame,
/// because descriptors only compare when they come from the same tests.
pub(crate) struct FeatureMatcher {
    test_pairs: Option<Vec<TestPair>>,
}

impl FeatureMatcher {
    /// A matcher that draws its BRIEF tests on the first frame it sees.
    pub(crate) fn new() -> Self {
        Self { test_pairs: None }
    }

    /// Finds the strongest corners of `pyramid`'s largest level that fits
    /// [`MAX_FEATURE_EDGE`], and describes them.
    pub(crate) fn detect(&mut self, pyramid: &GrayPyramid) -> FrameFeatures {
        let levels = pyramid.levels();
        let fitting = levels.iter().position(|level| {
            let size = level.size();
            size.width.max(size.height) <= MAX_FEATURE_EDGE
        });
        let level = fitting.unwrap_or(levels.len() - 1);
        let bytes = to_bytes(&levels[level]);
        let keypoints = strongest_corners(&bytes);
        let descriptors = match brief(
            &bytes,
            &keypoints,
            DESCRIPTOR_BITS,
            self.test_pairs.as_ref(),
        ) {
            Ok((descriptors, test_pairs)) => {
                self.test_pairs.get_or_insert(test_pairs);
                descriptors
            }
            Err(error) => {
                tracing::warn!("cannot describe the frame's corners: {error}");
                Vec::new()
            }
        };
        FrameFeatures {
            descriptors,
            scale: f64::from(1_u32 << level),
        }
    }

    /// Pairs each feature of `from` with the most similar feature of `to`, when
    /// similar enough. Many pairs are wrong, so fit transforms to them robustly.
    pub(crate) fn match_features(from: &FrameFeatures, to: &FrameFeatures) -> Vec<PointMatch> {
        match_binary_descriptors(
            &from.descriptors,
            &to.descriptors,
            MAX_HAMMING_DISTANCE,
            Some(MATCH_SEED),
        )
        .into_iter()
        .map(|(from_descriptor, to_descriptor)| PointMatch {
            from: from.level_point(from_descriptor.position()),
            to: to.level_point(to_descriptor.position()),
        })
        .collect()
    }
}

impl FrameFeatures {
    /// How many corners were described.
    pub(crate) fn len(&self) -> usize {
        self.descriptors.len()
    }

    /// The level-0 point at the centre of pixel `pixel` of the feature level.
    fn level_point(&self, pixel: Point<u32>) -> Point2<f64> {
        Point2::new(
            (f64::from(pixel.x) + 0.5) * self.scale,
            (f64::from(pixel.y) + 0.5) * self.scale,
        )
    }
}

/// The image in 8-bit sRGB, whose even steps in perceived brightness suit FAST's
/// fixed threshold in shadows and highlights alike.
fn to_bytes(image: &GrayImage) -> ByteImage {
    let size = image.size();
    let bytes = image
        .values()
        .par_iter()
        .map(|&value| srgb::encode_byte(value))
        .collect();
    ByteImage::from_raw(size.width, size.height, bytes)
        .expect("one byte per pixel of the image's size")
}

/// The strongest FAST corners, spread out and far enough from the edge for BRIEF.
fn strongest_corners(image: &ByteImage) -> Vec<Point<u32>> {
    let (width, height) = image.dimensions();
    let inside = |at: u32, len: u32| at >= BRIEF_MARGIN && at + BRIEF_MARGIN < len;
    let mut corners = local_maxima(&corners_fast9(image, FAST_THRESHOLD), SUPPRESSION_RADIUS);
    corners.retain(|corner| inside(corner.x, width) && inside(corner.y, height));
    corners.sort_by(|a, b| b.score.total_cmp(&a.score));
    corners.truncate(MAX_CORNERS);
    corners
        .into_iter()
        .map(|corner| Point::new(corner.x, corner.y))
        .collect()
}
