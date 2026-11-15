//! Progress reports sent by long-running work.

use std::fmt;

/// The pipeline step a job is currently in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    /// Listing files and reading their metadata.
    Scanning,
    /// Decoding RAW files into linear images.
    Decoding,
    /// Estimating and applying frame alignment.
    Aligning,
    /// Measuring focus and blending frames together.
    Stacking,
    /// Saving the result to the result cache.
    Saving,
    /// Writing the result to disk.
    Exporting,
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Scanning => "Scanning",
            Self::Decoding => "Decoding",
            Self::Aligning => "Aligning",
            Self::Stacking => "Stacking",
            Self::Saving => "Saving",
            Self::Exporting => "Exporting",
        };
        f.write_str(label)
    }
}

/// How far a job has got within its current stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// The step the job is in.
    pub stage: Stage,
    /// Items finished so far in this stage, e.g. frames decoded.
    pub completed: usize,
    /// Items in this stage. Can be 0 while the amount of work is still unknown.
    pub total: usize,
}

impl Progress {
    /// Creates a report saying `completed` of `total` items in `stage` are done.
    pub fn new(stage: Stage, completed: usize, total: usize) -> Self {
        Self {
            stage,
            completed,
            total,
        }
    }

    /// Share of the stage that is done, from 0.0 to 1.0.
    ///
    /// Returns 0.0 when `total` is 0, instead of dividing by zero.
    pub fn fraction(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        let fraction = self.completed as f32 / self.total as f32;
        fraction.min(1.0)
    }
}

impl fmt::Display for Progress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}/{}", self.stage, self.completed, self.total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_handles_empty_and_overfull_stages() {
        assert_eq!(Progress::new(Stage::Decoding, 0, 0).fraction(), 0.0);
        assert_eq!(Progress::new(Stage::Decoding, 5, 20).fraction(), 0.25);
        assert_eq!(Progress::new(Stage::Decoding, 30, 20).fraction(), 1.0);
    }
}
