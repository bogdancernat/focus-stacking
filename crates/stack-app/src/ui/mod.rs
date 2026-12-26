//! UI panels. Each panel lives in its own file and exposes a `show` function.
//!
//! Panels are added in order: edge panels first, the central viewer last,
//! because the central panel takes whatever space is left.

mod about_icon;
pub mod action_row;
mod canvas;
pub mod drop_overlay;
mod entry_thumbnails;
pub mod filmstrip;
mod folder_list;
mod folder_switcher;
mod fonts;
mod frame_thumbnail;
pub mod glass;
mod grid_keys;
mod headings;
mod info_card;
pub mod inspector;
pub mod library;
mod library_empty;
mod library_groups;
mod library_header;
mod library_row;
mod look_toggle;
mod other_groups;
mod output_section;
mod pinned_footer;
mod progress_line;
pub mod result_badge;
pub mod result_rows;
mod result_tiles;
pub mod retouch_bar;
mod retouch_toggle;
mod segmented;
pub mod selection_details;
mod side_grip;
mod single_row;
pub mod stack_controls;
mod stack_filter_chips;
mod stack_grid;
mod stack_rename;
mod stack_row;
mod stack_settings;
mod stack_tile;
mod stacks_heading;
pub mod theme;
mod theme_menu;
mod thumbnail_view;
pub mod toast;
mod toggle;
mod two_line_text;
pub mod viewer;
pub mod viewer_canvas;
mod viewer_image;
mod viewer_toolbar;
pub mod viewport;
mod widgets;
