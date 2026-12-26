//! A small single-channel image on the CPU, and the clean-up steps the focus guide
//! is made with.

use std::fmt;

use rayon::iter::{IndexedParallelIterator, ParallelIterator};
use rayon::slice::ParallelSliceMut;

use crate::raster::ImageSize;

/// The binomial kernel pyramids are built with. Matches `binomial` in `pyramid_reduce.wgsl`.
const BINOMIAL: [f32; 5] = [0.0625, 0.25, 0.375, 0.25, 0.0625];

/// One `f32` per pixel, row by row from the top-left.
pub(crate) struct ScalarMap {
    size: ImageSize,
    values: Vec<f32>,
}

impl ScalarMap {
    /// # Panics
    ///
    /// Panics if there isn't one value per pixel, which is a bug in the caller.
    pub(super) fn new(size: ImageSize, values: Vec<f32>) -> Self {
        assert_eq!(
            values.len(),
            size.pixel_count(),
            "a {size} map needs one value per pixel"
        );
        Self { size, values }
    }

    pub(super) fn size(&self) -> ImageSize {
        self.size
    }

    pub(crate) fn values(&self) -> &[f32] {
        &self.values
    }

    /// Computes every pixel from its column and row, in parallel.
    pub(super) fn from_fn(size: ImageSize, value: impl Fn(i64, i64) -> f32 + Sync) -> Self {
        let mut values = vec![0.0; size.pixel_count()];
        values
            .par_chunks_exact_mut(size.row_len().max(1))
            .enumerate()
            .for_each(|(y, row)| {
                // Far below `i64::MAX`: rows are counted in `u32`.
                let y = y as i64;
                for (pixel, x) in row.iter_mut().zip(0_i64..) {
                    *pixel = value(x, y);
                }
            });
        Self { size, values }
    }

    /// The value at column `x` and row `y`. Pixels past the edge repeat the edge pixel.
    pub(super) fn at(&self, x: i64, y: i64) -> f32 {
        let column = x.clamp(0, i64::from(self.size.width) - 1) as usize;
        let row = y.clamp(0, i64::from(self.size.height) - 1) as usize;
        self.values[row * self.size.row_len() + column]
    }

    /// Replaces values of low `trust`, from above 0 to 1, with an average of the trusted
    /// ones around them, looking as far as it takes to find some.
    ///
    /// Goes up a pyramid, averaging by trust, then back down, filling each level's
    /// doubtful pixels from the one above ("pull-push", Gortler et al., 1996).
    pub(super) fn filled_where_doubtful(&self, trust: &Self) -> Self {
        let weighted = Self::from_fn(self.size, |x, y| self.at(x, y) * trust.at(x, y));
        if self.size.width.min(self.size.height) <= 1 {
            return Self::from_fn(self.size, |x, y| weighted.at(x, y) / trust.at(x, y));
        }
        let coarse_trust = trust.reduced();
        let coarse_weighted = weighted.reduced();
        let coarse = Self::from_fn(coarse_trust.size, |x, y| {
            coarse_weighted.at(x, y) / coarse_trust.at(x, y)
        });
        let around = coarse.filled_where_doubtful(&coarse_trust);
        Self::from_fn(self.size, |x, y| {
            let share = trust.at(x, y).min(1.0);
            share * self.at(x, y) + (1.0 - share) * around.expanded_at(x, y)
        })
    }

    /// The median of each pixel and its 8 neighbours, which drops lone outliers.
    pub(super) fn median(&self) -> Self {
        Self::from_fn(self.size, |x, y| {
            let mut around = [0.0; 9];
            for (value, index) in around.iter_mut().zip(0_i64..) {
                *value = self.at(x + index % 3 - 1, y + index / 3 - 1);
            }
            around.sort_unstable_by(f32::total_cmp);
            around[4]
        })
    }

    /// Blurs and halves the map, as `pyramid_reduce.wgsl` does.
    fn reduced(&self) -> Self {
        let half = self.size.halved();
        Self::from_fn(half, |x, y| {
            let mut sum = 0.0;
            for (weight_y, dy) in BINOMIAL.iter().zip(-2..) {
                for (weight_x, dx) in BINOMIAL.iter().zip(-2..) {
                    sum += weight_x * weight_y * self.at(2 * x + dx, 2 * y + dy);
                }
            }
            sum
        })
    }

    /// The map at another pyramid level's `size`: halved or doubled as often as it takes.
    pub(super) fn resampled(&self, size: ImageSize) -> Self {
        let mut map = Self::from_fn(self.size, |x, y| self.at(x, y));
        while map.size.width > size.width || map.size.height > size.height {
            map = map.reduced();
        }
        if map.size == size {
            return map;
        }
        // Sizes round up when halved, so doubling must go through the sizes below `size`.
        let half = self.resampled(size.halved());
        Self::from_fn(size, |x, y| half.expanded_at(x, y))
    }

    /// The value at pixel (x, y) of a map twice this one's size, between this one's pixels.
    fn expanded_at(&self, x: i64, y: i64) -> f32 {
        let (left, above) = (x / 2, y / 2);
        let (right, below) = (left + x % 2, above + y % 2);
        let upper = self.at(left, above) + self.at(right, above);
        let lower = self.at(left, below) + self.at(right, below);
        (upper + lower) / 4.0
    }
}

// Hand-written so debug output never dumps pixel data.
impl fmt::Debug for ScalarMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScalarMap")
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}
