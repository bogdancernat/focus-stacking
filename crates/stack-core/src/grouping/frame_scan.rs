//! Reads the capture info of many RAW files in parallel.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use super::capture_info::read_capture_info;
use super::capture_info_error::CaptureInfoError;
use super::frame::Frame;
use crate::job::{Cancelled, JobContext, Progress, Stage};

/// A RAW file whose capture info could not be read.
#[derive(Debug)]
pub struct UnreadableFile {
    /// The file.
    pub path: PathBuf,
    /// Why it could not be read.
    pub error: CaptureInfoError,
}

/// The capture info of a set of RAW files, split into readable and unreadable files.
#[derive(Debug, Default)]
pub struct FrameScan {
    /// Files whose capture info was read, in input order.
    pub frames: Vec<Frame>,
    /// Files whose capture info could not be read, in input order.
    pub unreadable: Vec<UnreadableFile>,
}

/// Reads the capture info of every file in `paths`, in parallel on rayon's thread pool.
///
/// A file that fails to read goes to [`FrameScan::unreadable`] without
/// stopping the others. Progress is reported once per file, as [`Stage::Scanning`].
///
/// # Errors
///
/// Returns [`Cancelled`] if the job is cancelled.
pub fn scan_frames(paths: Vec<PathBuf>, job: &JobContext) -> Result<FrameScan, Cancelled> {
    let total = paths.len();
    let completed = AtomicUsize::new(0);
    let results: Vec<Result<Frame, UnreadableFile>> = paths
        .into_par_iter()
        .map(|path| {
            job.check_cancelled()?;
            let result = read_frame(path);
            let done = completed.fetch_add(1, Ordering::Relaxed) + 1;
            job.report(Progress::new(Stage::Scanning, done, total));
            Ok(result)
        })
        .collect::<Result<_, Cancelled>>()?;
    Ok(split_results(results))
}

fn read_frame(path: PathBuf) -> Result<Frame, UnreadableFile> {
    match read_capture_info(&path) {
        Ok(info) => Ok(Frame { path, info }),
        Err(error) => Err(UnreadableFile { path, error }),
    }
}

fn split_results(results: Vec<Result<Frame, UnreadableFile>>) -> FrameScan {
    let mut scan = FrameScan::default();
    for result in results {
        match result {
            Ok(frame) => scan.frames.push(frame),
            Err(unreadable) => scan.unreadable.push(unreadable),
        }
    }
    scan
}
