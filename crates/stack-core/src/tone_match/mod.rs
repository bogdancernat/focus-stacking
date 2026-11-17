//! Giving a linear image the tones of a camera-rendered one, for display only.

mod channel_curve;
mod quantiles;
mod tone_curves;
mod tone_target;

pub use tone_curves::ToneCurves;
pub use tone_target::ToneTarget;
