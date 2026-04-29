//! Musical scales — patterns of intervals.

use serde::{Deserialize, Serialize};

/// A scale — a sequence of intervals that defines a set of pitches.
///
/// Stored as step sizes in semitones. A major scale is [2, 2, 1, 2, 2, 2, 1].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scale {
    name: String,
    intervals: Vec<u8>,
}

impl Scale {
    /// Create a named scale from interval steps.
    #[must_use]
    pub fn new(name: &str, intervals: Vec<u8>) -> Self {
        Self {
            name: name.to_string(),
            intervals,
        }
    }

    /// Major scale (Ionian mode).
    #[must_use]
    pub fn major() -> Self {
        Self::new("Major", vec![2, 2, 1, 2, 2, 2, 1])
    }

    /// Natural minor scale (Aeolian mode).
    #[must_use]
    pub fn natural_minor() -> Self {
        Self::new("Natural Minor", vec![2, 1, 2, 2, 1, 2, 2])
    }

    /// Harmonic minor scale.
    #[must_use]
    pub fn harmonic_minor() -> Self {
        Self::new("Harmonic Minor", vec![2, 1, 2, 2, 1, 3, 1])
    }

    /// Pentatonic major scale.
    #[must_use]
    pub fn pentatonic_major() -> Self {
        Self::new("Pentatonic Major", vec![2, 2, 3, 2, 3])
    }

    /// Chromatic scale.
    #[must_use]
    pub fn chromatic() -> Self {
        Self::new("Chromatic", vec![1; 12])
    }

    /// The scale name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The interval steps.
    #[must_use]
    pub fn intervals(&self) -> &[u8] {
        &self.intervals
    }

    /// Total semitones in the scale (should be 12 for standard scales).
    #[must_use]
    pub fn total_semitones(&self) -> u8 {
        self.intervals.iter().sum()
    }
}
