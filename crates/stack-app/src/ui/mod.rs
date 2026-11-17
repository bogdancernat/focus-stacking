//! UI panels. Each panel lives in its own file and exposes a `show` function.
//!
//! Panels are added in order: edge panels first, the central viewer last,
//! because the central panel takes whatever space is left.

pub mod drop_overlay;
pub mod filmstrip;
mod fonts;
mod frame_thumbnail;
pub mod glass;
pub mod inspector;
pub mod library;
mod library_groups;
mod library_row;
mod result_badge;
pub mod selection_details;
mod side_grip;
mod slider;
pub mod stack_controls;
mod stack_row;
pub mod status_bar;
pub mod theme;
mod thumbnail_view;
pub mod viewer;
mod viewer_toolbar;
pub mod viewport;
mod widgets;
