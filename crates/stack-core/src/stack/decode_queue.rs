//! Decoding a stack's frames ahead of time on rayon, so decoding overlaps other work.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use crate::grouping::Frame;
use crate::job::{Cancelled, JobContext};
use crate::raster::LinearImage;
use crate::raw::{DecodeError, decode_raw};

use super::pipeline::StackError;

/// Frames decoded ahead of the one being processed. Each 20 MP frame holds 320 MB,
/// so this bounds memory to the current frame plus this many.
const DECODE_AHEAD: usize = 2;

/// A frame's decoded image, and how long decoding it took on its worker.
pub(crate) struct DecodedFrame {
    /// The frame's position in the stack.
    pub(crate) index: usize,
    /// The decoded image.
    pub(crate) image: LinearImage,
    /// Time spent decoding, which overlapped earlier frames' processing.
    pub(crate) decode_time: Duration,
}

/// Hands out a stack's frames decoded, in a given order, while the next
/// [`DECODE_AHEAD`] frames decode in the background on rayon's thread pool.
pub(crate) struct DecodeQueue<'a> {
    frames: &'a [Frame],
    job: &'a JobContext,
    /// Indices into `frames`, in the order to hand them out.
    order: Vec<usize>,
    /// Decodes started but not handed out yet, in order, with their frame's index.
    pending: VecDeque<(usize, Receiver<Result<DecodedFrame, DecodeError>>)>,
    /// The position in `order` of the next frame to start decoding.
    next_to_start: usize,
}

impl<'a> DecodeQueue<'a> {
    /// Prepares to decode `frames` in `order`, a list of indices into `frames`.
    /// Nothing starts until the first [`DecodeQueue::next`].
    ///
    /// # Panics
    ///
    /// [`DecodeQueue::next`] panics if `order` holds an index outside `frames`.
    pub(crate) fn new(frames: &'a [Frame], order: Vec<usize>, job: &'a JobContext) -> Self {
        Self {
            frames,
            job,
            order,
            pending: VecDeque::new(),
            next_to_start: 0,
        }
    }

    fn start(&mut self, index: usize) {
        let (sender, receiver) = mpsc::channel();
        let path = self.frames[index].path.clone();
        let job = self.job.clone();
        rayon::spawn(move || {
            // A cancelled stack's queued decodes are skipped; the receiver is gone anyway.
            if job.check_cancelled().is_err() {
                return;
            }
            // A send error means stacking stopped early, so nobody needs this frame.
            let _ = sender.send(decode_timed(index, &path));
        });
        self.pending.push_back((index, receiver));
    }
}

impl Iterator for DecodeQueue<'_> {
    type Item = Result<DecodedFrame, StackError>;

    /// Waits for the next frame's decode, after starting decodes of the frames after it.
    ///
    /// Returns `None` once every frame was handed out.
    ///
    /// # Errors
    ///
    /// Returns [`StackError::Decode`] when the frame cannot be decoded, and
    /// [`StackError::Cancelled`] when the job was cancelled before it was.
    fn next(&mut self) -> Option<Self::Item> {
        while self.pending.len() <= DECODE_AHEAD
            && let Some(&index) = self.order.get(self.next_to_start)
        {
            self.start(index);
            self.next_to_start += 1;
        }
        let (index, receiver) = self.pending.pop_front()?;
        // decode_raw catches decoder panics, so a worker only drops its sender
        // without sending when it skipped a cancelled job's decode.
        let Ok(result) = receiver.recv() else {
            return Some(Err(StackError::Cancelled(Cancelled)));
        };
        Some(result.map_err(|source| StackError::Decode {
            path: self.frames[index].path.clone(),
            source: Box::new(source),
        }))
    }
}

fn decode_timed(index: usize, path: &Path) -> Result<DecodedFrame, DecodeError> {
    let started = Instant::now();
    let image = decode_raw(path)?;
    Ok(DecodedFrame {
        index,
        image,
        decode_time: started.elapsed(),
    })
}
