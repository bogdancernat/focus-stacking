//! UI panels. Each panel lives in its own file and exposes a `show` function.
//!
//! Panels are added in order: edge panels first, the central preview last,
//! because the central panel takes whatever space is left.

pub mod file_list;
pub mod preview;
pub mod settings;
pub mod status_bar;
