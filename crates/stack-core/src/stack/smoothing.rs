//! How much pyramid fusion averages the finest detail where frames are alike.

/// Soft-maximum power for [`Smoothing::Low`]: a frame with 10% more detail than
/// another outweighs it 4.6 times, so even noise nearly picks one frame.
const LOW_POWER: f32 = 16.0;

/// Soft-maximum power for [`Smoothing::Medium`], tuned on real stacks in task 6.3: a
/// frame with twice another's detail outweighs it 256 times, so in-focus edges stay as
/// crisp as with a hard pick, while noise, whose strength varies far less, averages.
const MEDIUM_POWER: f32 = 8.0;

/// Soft-maximum power for [`Smoothing::High`]: a frame with twice another's detail
/// outweighs it only 16 times, so frames close in focus blend their finest detail.
const HIGH_POWER: f32 = 4.0;

/// How much the finest detail is averaged across frames instead of picked.
///
/// The finest pyramid levels hold the sensor's noise. Where frames are alike, as in a
/// smooth background, averaging them lowers the noise; picking one would pick the
/// noisiest. Where one frame is clearly sharpest, it wins at every setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Smoothing {
    /// Nearly a hard pick: the crispest fine detail, with about a single frame's noise.
    Low,
    /// Crisp edges, with noise averaged where frames are alike.
    #[default]
    Medium,
    /// The most averaging, for noisy high-ISO stacks. The finest detail of frames
    /// close in focus blends, so it may soften slightly.
    High,
}

impl Smoothing {
    /// The power each frame's detail strength is raised to, to weight it in the soft
    /// maximum.
    pub(crate) fn soft_power(self) -> f32 {
        match self {
            Self::Low => LOW_POWER,
            Self::Medium => MEDIUM_POWER,
            Self::High => HIGH_POWER,
        }
    }
}
