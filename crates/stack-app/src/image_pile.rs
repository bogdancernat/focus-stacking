//! The pile of prints that stands for several selected stacks or images: thrown on the
//! table one by one, each staying where it landed.

use std::f32::consts::PI;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use eframe::egui::Vec2;

/// Most prints in the pile. More would hide each other, and the caption tells how many
/// entries are selected.
const MAX_PRINTS: usize = 7;
/// How far from the middle a print can land, in print heights: wider than tall, as the
/// viewer is.
const SPREAD: Vec2 = Vec2::new(0.8, 0.36);
/// The most a print is turned either way once it lies, in radians: 28°.
const MAX_TILT: f32 = 28.0 * PI / 180.0;
/// How many random places are tried for a print, to take the one most apart from the
/// others. One would often hide prints under each other; many would look laid out.
const TRIED_PLACES: u32 = 5;
/// Where prints are thrown from, in print heights from the middle: below the viewer's
/// lower edge, where someone at the table stands, up to this far to either side.
const THROWN_FROM: Vec2 = Vec2::new(1.4, 2.4);
/// The most a print spins either way while it flies, in radians: 80°.
const MAX_SPIN: f32 = 80.0 * PI / 180.0;
/// How long a throw takes until the print lies still, in seconds.
const THROW_TIME: f64 = 0.7;
/// Time between two prints thrown together, in seconds.
const THROW_INTERVAL: f64 = 0.08;

/// Where a print is, on the table or on its way there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// From the middle of the pile, in print heights.
    pub offset: Vec2,
    /// Clockwise, in radians.
    pub tilt: f32,
    /// How high it is above the table: 1 when thrown, 0 once it touches down.
    pub lift: f32,
}

/// One image's print.
#[derive(Debug, Clone, PartialEq)]
pub struct Print {
    pub path: PathBuf,
    /// When it is thrown, in egui's time.
    thrown_at: f64,
    from: Pose,
    rest: Pose,
}

impl Print {
    /// Throws the print of `path` at `thrown_at`, to land apart from `others`.
    fn throw(path: &Path, thrown_at: f64, others: &[Self]) -> Self {
        // The time makes each throw of the same image land differently.
        let random = |what: &str, attempt: u32| scatter((path, thrown_at.to_bits(), what, attempt));
        // The mean of two numbers is more often near the middle, as aimed throws are.
        let aimed = |what: &str, attempt: u32| {
            f32::midpoint(random(what, attempt), random(what, attempt + TRIED_PLACES))
        };
        let places = (0..TRIED_PLACES).map(|attempt| Pose {
            offset: Vec2::new(aimed("x", attempt), aimed("y", attempt)) * SPREAD,
            tilt: aimed("tilt", attempt) * MAX_TILT,
            lift: 0.0,
        });
        let rest = places
            .max_by(|one, other| clearance(one, others).total_cmp(&clearance(other, others)))
            .expect("at least one place is tried");
        let from = Pose {
            offset: Vec2::new(random("from", 0), 1.0) * THROWN_FROM,
            tilt: rest.tilt + random("spin", 0) * MAX_SPIN,
            lift: 1.0,
        };
        Self {
            path: path.to_owned(),
            thrown_at,
            from,
            rest,
        }
    }

    /// Where the print is at `now`, or `None` before it is thrown.
    pub fn pose(&self, now: f64) -> Option<Pose> {
        if now < self.thrown_at {
            return None;
        }
        let progress = ((now - self.thrown_at) / THROW_TIME).min(1.0) as f32;
        // Fast at first, then slowed by friction until it lies still.
        let left = (1.0 - progress).powi(4);
        let between = self.from.offset - self.rest.offset;
        Some(Pose {
            offset: self.rest.offset + between * left,
            tilt: self.rest.tilt + (self.from.tilt - self.rest.tilt) * left,
            // It touches down halfway, and slides from there.
            lift: (1.0 - 2.0 * progress).max(0.0),
        })
    }
}

/// The prints, from the bottom one up.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImagePile(Vec<Print>);

impl ImagePile {
    /// Makes the pile one of the `selected` images, at `now`. Prints of images still
    /// selected stay where they lie. New ones are thrown on top, `shown` last.
    pub fn follow(&mut self, selected: &[&Path], shown: &Path, now: f64) {
        self.0
            .retain(|print| selected.contains(&print.path.as_path()));
        let shown_is_new = !self.contains(shown);
        let room = MAX_PRINTS - usize::from(shown_is_new);
        let mut throw_at = now;
        for path in selected {
            if self.0.len() >= room {
                break;
            }
            if *path != shown && !self.contains(path) {
                self.throw(path, throw_at);
                throw_at += THROW_INTERVAL;
            }
        }
        if shown_is_new {
            if self.0.len() >= MAX_PRINTS {
                self.0.remove(0);
            }
            self.throw(shown, throw_at);
        }
    }

    /// Takes every print away.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// The prints, from the bottom one up.
    pub fn prints(&self) -> &[Print] {
        &self.0
    }

    /// Whether a print is still waiting to be thrown or moving at `now`.
    pub fn is_moving(&self, now: f64) -> bool {
        self.0
            .iter()
            .any(|print| now < print.thrown_at + THROW_TIME)
    }

    /// Whether the print of `path` is in the pile.
    pub fn contains(&self, path: &Path) -> bool {
        self.0.iter().any(|print| print.path == path)
    }

    fn throw(&mut self, path: &Path, thrown_at: f64) {
        let print = Print::throw(path, thrown_at, &self.0);
        self.0.push(print);
    }
}

/// How far `place` is from the closest of `others`. A different tilt counts as distance
/// too: prints that lie parallel look laid out by hand.
fn clearance(place: &Pose, others: &[Print]) -> f32 {
    others
        .iter()
        .map(|other| {
            let distance = (place.offset - other.rest.offset).length();
            distance + (place.tilt - other.rest.tilt).abs()
        })
        .fold(f32::INFINITY, f32::min)
}

/// A number from -1 to 1 that looks random, but is always the same for the same `seed`.
fn scatter(seed: impl Hash) -> f32 {
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    let unit = hasher.finish() as f64 / u64::MAX as f64;
    (unit * 2.0 - 1.0) as f32
}
