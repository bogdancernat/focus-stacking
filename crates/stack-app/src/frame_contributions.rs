//! How much each frame of a stack added to its result.

use stack_core::FrameShares;

/// How much one frame added to its stack's result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Contribution {
    /// Sharpest in this share of the result, from 0 to 1.
    Used(f32),
    /// Sharpest in this share of the result: too little to matter.
    Unused(f32),
}

/// A result's frame shares, looked up by the stack's own frame indices.
#[derive(Debug, Clone, Copy)]
pub struct Contributions<'a> {
    /// The frames the result was stacked from, by index into the stack's frames, sorted.
    stacked_frames: &'a [usize],
    /// One share per stacked frame, in the same order.
    shares: &'a FrameShares,
}

impl<'a> Contributions<'a> {
    /// The `shares` of a result stacked from `stacked_frames`.
    pub fn new(stacked_frames: &'a [usize], shares: &'a FrameShares) -> Self {
        Self {
            stacked_frames,
            shares,
        }
    }

    /// How much the stack's frame at `frame` added, or `None` if it wasn't stacked.
    pub fn of_frame(&self, frame: usize) -> Option<Contribution> {
        let index = self.stacked_frames.binary_search(&frame).ok()?;
        let share = self.shares.get(index)?;
        if self.shares.is_unused(index) {
            Some(Contribution::Unused(share))
        } else {
            Some(Contribution::Used(share))
        }
    }

    /// The largest share of any frame, which fills a whole bar in the filmstrip.
    pub fn max_share(&self) -> f32 {
        self.shares.max_share()
    }

    /// The stack's unused frames, by index into its frames.
    pub fn unused_frames(&self) -> Vec<usize> {
        unused_frames(self.stacked_frames, self.shares)
    }
}

/// Logs how much each frame of the stack at `stack` added to its result, so the user
/// can paste it into a bug report.
pub fn log(stack: usize, stacked_frames: &[usize], shares: &FrameShares) {
    // Numbered from 1, as the filmstrip's tooltips number frames.
    let unused: Vec<usize> = unused_frames(stacked_frames, shares)
        .into_iter()
        .map(|frame| frame + 1)
        .collect();
    tracing::info!(
        "Stack {}: {} of {} stacked frames unused: {unused:?}",
        stack + 1,
        unused.len(),
        stacked_frames.len()
    );
    tracing::debug!("Stack {}: frame shares {shares:?}", stack + 1);
}

fn unused_frames(stacked_frames: &[usize], shares: &FrameShares) -> Vec<usize> {
    shares
        .unused()
        .filter_map(|index| stacked_frames.get(index).copied())
        .collect()
}
