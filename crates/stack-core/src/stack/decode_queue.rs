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
    /// The decoded image.
    pub(crate) image: LinearImage,
    /// Time spent decoding, which overlapped earlier frames' processing.
    pub(crate) decode_time: Duration,
}

/// Hands out a stack's frames decoded and in shot order, while the next
/// [`DECODE_AHEAD`] frames decode in the background on rayon's thread pool.
pub(crate) struct DecodeQueue<'a> {
    frames: &'a [Frame],
    job: &'a JobContext,
    /// Decodes started but not handed out yet, in shot order.
    pending: VecDeque<Receiver<Result<DecodedFrame, DecodeError>>>,
    next_to_start: usize,
    next_to_hand_out: usize,
}

impl<'a> DecodeQueue<'a> {
    /// Prepares to decode `frames`. Nothing starts until the first [`DecodeQueue::next`].
    pub(crate) fn new(frames: &'a [Frame], job: &'a JobContext) -> Self {
        Self {
            frames,
            job,
            pending: VecDeque::new(),
            next_to_start: 0,
            next_to_hand_out: 0,
        }
    }

    /// Waits for the next frame's decode, after starting decodes of the frames after it.
    ///
    /// Returns `None` once every frame was handed out.
    ///
    /// # Errors
    ///
    /// Returns [`StackError::Decode`] when the frame cannot be decoded, and
    /// [`StackError::Cancelled`] when the job was cancelled before it was.
    pub(crate) fn next(&mut self) -> Option<Result<DecodedFrame, StackError>> {
        while self.pending.len() <= DECODE_AHEAD && self.next_to_start < self.frames.len() {
            self.start(self.next_to_start);
            self.next_to_start += 1;
        }
        let receiver = self.pending.pop_front()?;
        let frame = &self.frames[self.next_to_hand_out];
        self.next_to_hand_out += 1;
        // decode_raw catches decoder panics, so a worker only drops its sender
        // without sending when it skipped a cancelled job's decode.
        let Ok(result) = receiver.recv() else {
            return Some(Err(StackError::Cancelled(Cancelled)));
        };
        Some(result.map_err(|source| StackError::Decode {
            path: frame.path.clone(),
            source: Box::new(source),
        }))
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
            let _ = sender.send(decode_timed(&path));
        });
        self.pending.push_back(receiver);
    }
}

fn decode_timed(path: &Path) -> Result<DecodedFrame, DecodeError> {
    let started = Instant::now();
    let image = decode_raw(path)?;
    Ok(DecodedFrame {
        image,
        decode_time: started.elapsed(),
    })
}
