//! Grouping frames into focus stacks, using the metadata the camera records.

mod capture_info;
mod capture_info_error;
mod capture_time;
mod drive_mode;
mod frame;
mod frame_groups;
mod frame_scan;
mod olympus_makernote;

pub use capture_info::{CaptureInfo, read_capture_info};
pub use capture_info_error::CaptureInfoError;
pub use capture_time::CaptureTime;
pub use drive_mode::{DriveMode, ShotNumber};
pub use frame::Frame;
pub use frame_groups::{FocusStack, FrameGroups, group_frames};
pub use frame_scan::{FrameScan, UnreadableFile, scan_frames};
