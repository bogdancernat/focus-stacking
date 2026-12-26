//! The app's look: a palette of colors per theme, and the sizes all themes share.
//!
//! Every color and spacing value the panels use is named here, so the whole look can
//! be tuned in one place. Panels look colors up with [`palette`], for the current theme.

use eframe::egui;
use egui::{Color32, CornerRadius, Margin, Vec2};

mod dark;
mod egui_style;
mod light;
mod palette;

pub use egui_style::{apply, menu_style};
pub use palette::{GridLines, Palette, palette};

// Overlays drawn over the photo stay dark in every theme: the photo is what they must
// read against, not the panels.

/// Dims the window while a folder is dragged over it.
pub const DROP_OVERLAY: Color32 = Color32::from_black_alpha(170);
/// Dims the thumbnail of a frame left out of stacking. Dark enough to tell at a glance,
/// light enough to still recognise the frame.
pub const EXCLUDED_DIM: Color32 = Color32::from_black_alpha(160);
/// Behind a small tag drawn over a thumbnail, so it reads over any image.
pub const TAG_BACKGROUND: Color32 = Color32::from_black_alpha(190);
/// Text and icons over [`DROP_OVERLAY`] and [`EXCLUDED_DIM`]: the dark theme's text.
pub const OVERLAY_TEXT: Color32 = Color32::from_gray(220);
/// A warning over [`TAG_BACKGROUND`]: the dark theme's orange, bright on the dark tag.
pub const OVERLAY_WARNING: Color32 = Color32::from_rgb(242, 116, 50);

/// Distance between neighbouring lines of the graph-paper canvas, in points: close to
/// the squares of printed graph paper on a laptop display.
pub const GRID_SPACING: f32 = 16.0;
/// Every this many lines, the graph paper rules a stronger one, as printed paper does.
pub const GRID_MAJOR_EVERY: usize = 5;

/// Body and button text size, in points.
pub const BODY_SIZE: f32 = 13.0;
/// Captions and section headings.
pub const SMALL_SIZE: f32 = 11.0;
/// Panel titles.
const HEADING_SIZE: f32 = 15.0;
/// Monospace text (not used by the panels yet, but egui needs a size).
const MONOSPACE_SIZE: f32 = 12.0;
/// Large decorative icons in empty states.
pub const EMPTY_STATE_ICON_SIZE: f32 = 64.0;
/// Icons next to body text. Phosphor glyphs leave padding inside their em box,
/// so at the text's own size they look too small beside it.
pub const ICON_SIZE: f32 = 16.0;
/// Icons drawn over a filmstrip thumbnail: big enough to read over the image.
pub const OVERLAY_ICON_SIZE: f32 = 24.0;

/// Gap between neighbouring widgets.
const ITEM_SPACING: Vec2 = Vec2::new(8.0, 6.0);
/// Space between a menu item's highlight and its contents, on the left and right.
/// egui's menus leave only 2 points, crowding the text against the highlight's end.
const MENU_ITEM_PADDING_X: f32 = 8.0;
/// Space between a button's label and its edge.
const BUTTON_PADDING: Vec2 = Vec2::new(10.0, 5.0);
/// Rounding of buttons and other controls.
const CORNER_RADIUS: CornerRadius = CornerRadius::same(4);
/// Space between a panel's edge and its contents.
pub const PANEL_PADDING: i8 = 12;
/// [`PANEL_PADDING`] on every side of a panel.
pub const PANEL_MARGIN: Margin = Margin::same(PANEL_PADDING);
/// Space inside the viewer toolbar: even on all sides, since its buttons carry their own padding.
pub const TOOLBAR_MARGIN: Margin = Margin::same(5);

/// Starting width of the library and inspector panels.
pub const SIDE_PANEL_WIDTH: f32 = 260.0;
/// Narrowest and widest the user can drag the side panels.
pub const SIDE_PANEL_WIDTH_RANGE: std::ops::RangeInclusive<f32> = 200.0..=420.0;
/// Height of the filmstrip, sized for one row of thumbnails with room for
/// [`SELECTION_MARGIN`] around them.
pub const FILMSTRIP_HEIGHT: f32 = 121.0;
/// Width-to-height ratio of a thumbnail slot: the 4:3 Micro Four Thirds sensor.
pub const THUMBNAIL_ASPECT: f32 = 4.0 / 3.0;
/// Height of the contribution bar under a filmstrip thumbnail, in points: thin, so the
/// thumbnail keeps nearly all of the strip's height.
pub const CONTRIBUTION_BAR_HEIGHT: f32 = 3.0;
/// Gap between the room for a filmstrip thumbnail's selection ring and its contribution
/// bar, in points.
pub const CONTRIBUTION_BAR_GAP: f32 = 2.0;
/// Rounding of thumbnails and the slots they lie in.
pub const THUMBNAIL_CORNER_RADIUS: CornerRadius = CornerRadius::same(5);
/// Rounding of library entries' highlights and of cards: rounder than controls,
/// echoing the glass panels' corners.
pub const ROW_CORNER_RADIUS: CornerRadius = CornerRadius::same(6);
/// Width of the accent ring around the filmstrip thumbnail shown in the viewer.
pub const SELECTION_STROKE_WIDTH: f32 = 3.0;
/// Room around each filmstrip thumbnail for the ring and a gap inside it, which keeps
/// the ring apart from photos of its own color.
pub const SELECTION_MARGIN: f32 = 5.0;
/// Rounding of the ring's outer edge: [`THUMBNAIL_CORNER_RADIUS`] and
/// [`SELECTION_MARGIN`] together, so both curves share a centre.
pub const SELECTION_CORNER_RADIUS: CornerRadius = CornerRadius::same(10);
/// Space around each floating panel. The panels sit in a window inset by the same
/// amount, so neighbours and the window's edges are all two of these apart.
pub const FLOAT_MARGIN: i8 = 6;
/// Rounding of the floating glass panels.
pub const GLASS_CORNER_RADIUS: CornerRadius = CornerRadius::same(10);
/// Height of a panel's main buttons, such as Stack and Export.
pub const PRIMARY_BUTTON_HEIGHT: f32 = 32.0;
