//! Rhythm and time signature primitives.

use serde::{Deserialize, Serialize};

/// A time signature — beats per measure and beat unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeSignature {
    numerator: u8,
    denominator: u8,
}

impl TimeSignature {
    /// Create a time signature.
    #[must_use]
    pub fn new(numerator: u8, denominator: u8) -> Self {
        Self { numerator, denominator }
    }

    /// Common time (4/4).
    pub const COMMON: TimeSignature = TimeSignature { numerator: 4, denominator: 4 };
    /// Cut time (2/2).
    pub const CUT: TimeSignature = TimeSignature { numerator: 2, denominator: 2 };
    /// Waltz time (3/4).
    pub const WALTZ: TimeSignature = TimeSignature { numerator: 3, denominator: 4 };

    /// Number of beats per measure.
    #[must_use]
    pub fn beats_per_measure(&self) -> u8 {
        self.numerator
    }

    /// The note value that gets one beat (4 = quarter, 8 = eighth, etc.).
    #[must_use]
    pub fn beat_unit(&self) -> u8 {
        self.denominator
    }
}

/// A tempo marking in beats per minute.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Tempo(f64);

impl Tempo {
    /// Create a tempo from BPM.
    #[must_use]
    pub fn bpm(value: f64) -> Self {
        Self(value)
    }

    /// Get the BPM value.
    #[must_use]
    pub fn value(&self) -> f64 {
        self.0
    }

    /// Duration of one beat in seconds.
    #[must_use]
    pub fn beat_duration_secs(&self) -> f64 {
        60.0 / self.0
    }
}
