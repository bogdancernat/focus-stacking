//! A short message about something that just happened, such as a finished stack.
//! It shows for a few seconds, then fades out on its own.

use std::time::{Duration, Instant};

/// How long a notice shows before it starts to fade: long enough to read a sentence.
const STAY: Duration = Duration::from_secs(5);

/// How long a notice takes to fade out once its stay is over.
const FADE: Duration = Duration::from_millis(400);

/// A message shown for a while, then faded out.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    text: String,
    shown_at: Instant,
}

/// How a notice looks right now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NoticeLook {
    /// Fully visible, for this long more.
    Showing { fades_in: Duration },
    /// Fading out, at this opacity between 0 and 1.
    Fading { opacity: f32 },
    /// Faded out completely.
    Gone,
}

impl Notice {
    /// A notice that starts showing now.
    pub fn new(text: String) -> Self {
        Self {
            text,
            shown_at: Instant::now(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// How the notice looks now, given how long ago it was shown.
    pub fn look(&self) -> NoticeLook {
        let age = self.shown_at.elapsed();
        if let Some(fades_in) = STAY.checked_sub(age) {
            return NoticeLook::Showing { fades_in };
        }
        match (STAY + FADE).checked_sub(age) {
            Some(left) => NoticeLook::Fading {
                opacity: left.as_secs_f32() / FADE.as_secs_f32(),
            },
            None => NoticeLook::Gone,
        }
    }
}
