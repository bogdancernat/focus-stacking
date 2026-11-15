//! Grouping frames into focus stacks, using the metadata the camera records.

mod capture_info;
mod capture_info_error;
mod capture_time;
mod drive_mode;
mod olympus_makernote;

pub use capture_info::{CaptureInfo, read_capture_info};
pub use capture_info_error::CaptureInfoError;
pub use capture_time::CaptureTime;
pub use drive_mode::{DriveMode, ShotNumber};
