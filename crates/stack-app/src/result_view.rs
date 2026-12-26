//! What the viewer and the filmstrip show of the selected stack's result.

use crate::retouch_view::RetouchView;
use crate::texture_with_thumbnail::TextureWithThumbnail;

/// What the viewer's Result mode can show for the selected stack.
#[derive(Clone, Copy)]
pub enum ResultView<'a> {
    /// The stack is running: its latest live result, once one has arrived.
    Live(Option<&'a TextureWithThumbnail>),
    /// The stack finished, and its result is being loaded from the cache.
    Loading,
    /// The stack finished: its image and its depth map.
    Final {
        image: &'a TextureWithThumbnail,
        depth: &'a TextureWithThumbnail,
        /// Set while the result is being retouched.
        retouch: Option<RetouchView<'a>>,
    },
}
