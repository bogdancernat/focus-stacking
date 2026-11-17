//! Whether the viewer shows images with the camera's look or as they will be exported.

/// How the viewer renders decoded frames and results. Exported TIFFs are always neutral.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewerLook {
    /// Matched to the camera's own JPEG, as the thumbnails look.
    #[default]
    Camera,
    /// The neutral rendering the exported TIFF has.
    AsExported,
}

/// How [`ViewerLook::AsExported`] is stored; anything else reads as the camera look.
const AS_EXPORTED_TEXT: &str = "as_exported";

/// How [`ViewerLook::Camera`] is stored.
const CAMERA_TEXT: &str = "camera";

impl ViewerLook {
    /// The other look.
    pub fn toggled(self) -> Self {
        match self {
            Self::Camera => Self::AsExported,
            Self::AsExported => Self::Camera,
        }
    }

    /// The look as stored between runs.
    pub fn to_text(self) -> &'static str {
        match self {
            Self::Camera => CAMERA_TEXT,
            Self::AsExported => AS_EXPORTED_TEXT,
        }
    }

    /// Reads a look stored by [`Self::to_text`]. Unknown text gives the default.
    pub fn from_text(text: &str) -> Self {
        match text {
            AS_EXPORTED_TEXT => Self::AsExported,
            _ => Self::Camera,
        }
    }
}
