//! Tests for [`group_frames`], on frames built in code.

use std::path::PathBuf;

use super::*;
use crate::grouping::capture_info::CaptureInfo;
use crate::grouping::capture_time::CaptureTime;
use crate::raster::Orientation;

/// A frame named `name`, taken `second` seconds into the same minute.
fn frame(name: &str, second: u8, drive_mode: DriveMode) -> Frame {
    let capture_time = CaptureTime {
        year: 2026,
        month: 11,
        day: 15,
        hour: 9,
        minute: 0,
        second,
    };
    Frame {
        path: PathBuf::from(name),
        info: CaptureInfo {
            capture_time,
            exposure_time: None,
            f_number: None,
            iso: None,
            drive_mode,
            make: None,
            model: None,
            lens: None,
            focal_length_mm: None,
            orientation: Orientation::Upright,
        },
    }
}

fn bracketed(name: &str, second: u8, shot: u16) -> Frame {
    let shot = ShotNumber(shot);
    frame(name, second, DriveMode::FocusBracket { shot })
}

fn single(name: &str, second: u8) -> Frame {
    frame(name, second, DriveMode::Single)
}

fn names(frames: &[Frame]) -> Vec<&str> {
    frames
        .iter()
        .map(|frame| frame.path.to_str().expect("test paths are UTF-8"))
        .collect()
}

fn stack_names(groups: &FrameGroups) -> Vec<Vec<&str>> {
    groups
        .stacks
        .iter()
        .map(|stack| names(&stack.frames))
        .collect()
}

#[test]
fn splits_back_to_back_stacks_and_a_single_shot() {
    // Out of order on purpose: grouping sorts by capture time first.
    let frames = vec![
        bracketed("P0004", 2, 1),
        single("P0006", 5),
        bracketed("P0001", 0, 1),
        bracketed("P0003", 1, 3),
        bracketed("P0002", 0, 2),
        bracketed("P0005", 3, 2),
    ];

    let groups = group_frames(frames);

    let expected_stacks = [vec!["P0001", "P0002", "P0003"], vec!["P0004", "P0005"]];
    assert_eq!(stack_names(&groups), expected_stacks);
    assert_eq!(names(&groups.singles), ["P0006"]);
}

#[test]
fn gap_left_by_deleted_frames_keeps_the_stack_together() {
    let frames = vec![
        bracketed("P0001", 0, 1),
        bracketed("P0002", 0, 2),
        bracketed("P0005", 2, 5),
        bracketed("P0006", 2, 6),
    ];
    let groups = group_frames(frames);
    assert_eq!(
        stack_names(&groups),
        [vec!["P0001", "P0002", "P0005", "P0006"]]
    );
    assert!(groups.singles.is_empty());
}

#[test]
fn gap_too_long_for_the_missing_shots_splits_the_stack() {
    // The second sequence lost its first three frames.
    let frames = vec![
        bracketed("P0001", 0, 1),
        bracketed("P0002", 0, 2),
        bracketed("P0006", 30, 4),
        bracketed("P0007", 30, 5),
    ];
    let groups = group_frames(frames);
    assert_eq!(
        stack_names(&groups),
        [vec!["P0001", "P0002"], vec!["P0006", "P0007"]]
    );
}

#[test]
fn long_exposures_allow_a_longer_gap() {
    let mut frames = vec![
        bracketed("P0001", 0, 1),
        bracketed("P0002", 10, 2),
        bracketed("P0004", 30, 4),
    ];
    for frame in &mut frames {
        frame.info.exposure_time = Some(Duration::from_secs(9));
    }
    let groups = group_frames(frames);
    assert_eq!(stack_names(&groups), [vec!["P0001", "P0002", "P0004"]]);
}

#[test]
fn file_counter_wrapping_around_keeps_the_stack_together() {
    let frames = vec![
        bracketed("P0001", 1, 3),
        bracketed("P9998", 0, 1),
        bracketed("P9999", 0, 2),
    ];
    let groups = group_frames(frames);
    assert_eq!(stack_names(&groups), [vec!["P9998", "P9999", "P0001"]]);
    assert!(groups.singles.is_empty());
}
