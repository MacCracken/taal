//! Chord types — combinations of intervals over a root.

use serde::{Deserialize, Serialize};
use crate::{PitchClass, Interval};

/// A chord — a root pitch class with a set of intervals above it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chord {
    root: PitchClass,
    quality: String,
    intervals: Vec<Interval>,
}

impl Chord {
    /// Create a chord from a root and intervals.
    #[must_use]
    pub fn new(root: PitchClass, quality: &str, intervals: Vec<Interval>) -> Self {
        Self {
            root,
            quality: quality.to_string(),
            intervals,
        }
    }

    /// Major triad (root + M3 + P5).
    #[must_use]
    pub fn major_triad(root: PitchClass) -> Self {
        Self::new(root, "major", vec![Interval::MAJOR_THIRD, Interval::PERFECT_FIFTH])
    }

    /// Minor triad (root + m3 + P5).
    #[must_use]
    pub fn minor_triad(root: PitchClass) -> Self {
        Self::new(root, "minor", vec![Interval::MINOR_THIRD, Interval::PERFECT_FIFTH])
    }

    /// Dominant seventh (root + M3 + P5 + m7).
    #[must_use]
    pub fn dominant_seventh(root: PitchClass) -> Self {
        Self::new(root, "dom7", vec![
            Interval::MAJOR_THIRD,
            Interval::PERFECT_FIFTH,
            Interval::MINOR_SEVENTH,
        ])
    }

    /// The root pitch class.
    #[must_use]
    pub fn root(&self) -> PitchClass {
        self.root
    }

    /// The chord quality name.
    #[must_use]
    pub fn quality(&self) -> &str {
        &self.quality
    }

    /// The intervals above the root.
    #[must_use]
    pub fn intervals(&self) -> &[Interval] {
        &self.intervals
    }
}
