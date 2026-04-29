//! Pitch representation — pitch classes and concrete pitches.

use serde::{Deserialize, Serialize};

/// A pitch class — one of 12 semitones in equal temperament (0-11).
///
/// Pitch classes are octave-independent. C = 0, C# = 1, ..., B = 11.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PitchClass(u8);

impl PitchClass {
    /// C natural.
    pub const C: PitchClass = PitchClass(0);
    /// D natural.
    pub const D: PitchClass = PitchClass(2);
    /// E natural.
    pub const E: PitchClass = PitchClass(4);
    /// F natural.
    pub const F: PitchClass = PitchClass(5);
    /// G natural.
    pub const G: PitchClass = PitchClass(7);
    /// A natural.
    pub const A: PitchClass = PitchClass(9);
    /// B natural.
    pub const B: PitchClass = PitchClass(11);

    /// Create a pitch class from a semitone value (mod 12).
    #[must_use]
    pub fn new(semitone: u8) -> Self {
        Self(semitone % 12)
    }

    /// Get the semitone value (0-11).
    #[must_use]
    pub fn semitone(&self) -> u8 {
        self.0
    }

    /// Transpose by an interval (in semitones).
    #[must_use]
    pub fn transpose(&self, semitones: i8) -> Self {
        Self(((self.0 as i8 + semitones).rem_euclid(12)) as u8)
    }
}

/// A concrete pitch — pitch class + octave (MIDI-compatible).
///
/// Middle C = Pitch { class: C, octave: 4 } = MIDI 60.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pitch {
    /// The pitch class.
    pub class: PitchClass,
    /// The octave (MIDI convention: middle C = octave 4).
    pub octave: i8,
}

impl Pitch {
    /// Create a new pitch.
    #[must_use]
    pub fn new(class: PitchClass, octave: i8) -> Self {
        Self { class, octave }
    }

    /// Convert to MIDI note number.
    #[must_use]
    pub fn to_midi(&self) -> u8 {
        ((self.octave + 1) as u8 * 12) + self.class.semitone()
    }

    /// Convert to frequency in Hz (A4 = 440 Hz, equal temperament).
    #[must_use]
    pub fn to_frequency(&self) -> f64 {
        440.0 * 2.0_f64.powf((self.to_midi() as f64 - 69.0) / 12.0)
    }
}
