//! Musical intervals.

use serde::{Deserialize, Serialize};

/// A musical interval — the distance between two pitches in semitones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Interval(u8);

impl Interval {
    /// Unison (0 semitones).
    pub const UNISON: Interval = Interval(0);
    /// Minor second (1 semitone).
    pub const MINOR_SECOND: Interval = Interval(1);
    /// Major second (2 semitones).
    pub const MAJOR_SECOND: Interval = Interval(2);
    /// Minor third (3 semitones).
    pub const MINOR_THIRD: Interval = Interval(3);
    /// Major third (4 semitones).
    pub const MAJOR_THIRD: Interval = Interval(4);
    /// Perfect fourth (5 semitones).
    pub const PERFECT_FOURTH: Interval = Interval(5);
    /// Tritone (6 semitones).
    pub const TRITONE: Interval = Interval(6);
    /// Perfect fifth (7 semitones).
    pub const PERFECT_FIFTH: Interval = Interval(7);
    /// Minor sixth (8 semitones).
    pub const MINOR_SIXTH: Interval = Interval(8);
    /// Major sixth (9 semitones).
    pub const MAJOR_SIXTH: Interval = Interval(9);
    /// Minor seventh (10 semitones).
    pub const MINOR_SEVENTH: Interval = Interval(10);
    /// Major seventh (11 semitones).
    pub const MAJOR_SEVENTH: Interval = Interval(11);
    /// Octave (12 semitones).
    pub const OCTAVE: Interval = Interval(12);

    /// Create an interval from semitones.
    #[must_use]
    pub fn new(semitones: u8) -> Self {
        Self(semitones)
    }

    /// Get the number of semitones.
    #[must_use]
    pub fn semitones(&self) -> u8 {
        self.0
    }
}
