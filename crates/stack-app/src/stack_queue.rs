//! A batch of stacks, stacked one after another, each saved as a TIFF.

use std::collections::VecDeque;
use std::fmt;
use std::path::PathBuf;

use crate::display_text::display_name;
use crate::selection::stack_index_after_removal;

/// Where the running stack stands in its batch, such as "Stack 3 of 7".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuePosition {
    /// The running stack's place in the batch, counting from 1.
    pub current: usize,
    /// How many stacks the batch holds.
    pub total: usize,
}

impl fmt::Display for QueuePosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Stack {} of {}", self.current, self.total)
    }
}

/// How one stack of a batch ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunEnd {
    /// Stacked, and saved if the run was asked to save.
    Stacked,
    /// Stacking or saving failed. The batch goes on with the next stack.
    Failed,
    /// The user stopped it. The batch stops too.
    Cancelled,
}

/// The stacks of a batch still waiting, and how the batch has gone so far.
pub struct StackQueue {
    /// Where each result is saved as a TIFF.
    pub output_folder: PathBuf,
    /// The stacks still to stack, by index into the folder's stacks, in order.
    waiting: VecDeque<usize>,
    total: usize,
    stacked: usize,
    failed: usize,
    /// The user stopped the batch; the stacks that were waiting are dropped.
    cancelled: bool,
}

impl StackQueue {
    /// A batch that stacks `stacks`, by index, in order, saving each result in `output_folder`.
    pub fn new(stacks: Vec<usize>, output_folder: PathBuf) -> Self {
        Self {
            output_folder,
            total: stacks.len(),
            waiting: stacks.into(),
            stacked: 0,
            failed: 0,
            cancelled: false,
        }
    }

    /// Takes the next stack to stack, or `None` once the batch is done or cancelled.
    pub fn next_stack(&mut self) -> Option<usize> {
        self.waiting.pop_front()
    }

    /// Counts how the current stack's run ended.
    pub fn record(&mut self, end: RunEnd) {
        match end {
            RunEnd::Stacked => self.stacked += 1,
            RunEnd::Failed => self.failed += 1,
            RunEnd::Cancelled => self.cancel(),
        }
    }

    /// Drops the stacks still waiting. The running one is cancelled by its owner.
    pub fn cancel(&mut self) {
        self.waiting.clear();
        self.cancelled = true;
    }

    /// Where the running stack stands in the batch.
    pub fn position(&self) -> QueuePosition {
        QueuePosition {
            current: (self.stacked + self.failed + 1).min(self.total),
            total: self.total,
        }
    }

    /// Follows the removal of the stack at `removed` from the folder: a waiting stack
    /// that was removed leaves the batch, and the stacks after it move up by one.
    pub fn after_stack_removed(&mut self, removed: usize) {
        let before = self.waiting.len();
        self.waiting = self
            .waiting
            .iter()
            .filter_map(|&stack| stack_index_after_removal(stack, removed))
            .collect();
        self.total -= before - self.waiting.len();
    }

    /// Takes the running stack out of the batch, e.g. because it was removed.
    pub fn forget_running(&mut self) {
        self.total = self.total.saturating_sub(1);
    }

    /// One line on how the batch went, such as "Stack All: 6 stacked into Stacked, 1 failed".
    pub fn summary(&self) -> String {
        let folder = display_name(&self.output_folder);
        let mut summary = format!("Stack All: {} stacked into {folder}", self.stacked);
        if self.failed > 0 {
            summary.push_str(&format!(", {} failed", self.failed));
        }
        if self.cancelled {
            let skipped = self.total.saturating_sub(self.stacked + self.failed);
            summary.push_str(&format!(", cancelled with {skipped} left"));
        }
        summary
    }
}
