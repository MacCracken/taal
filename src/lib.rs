//! # Taal — Music Theory Primitives
//!
//! Taal (Sanskrit: ताल — rhythmic cycle) provides the fundamental
//! types for representing music theory concepts: pitch, intervals,
//! scales, chords, rhythm, time signatures, and key signatures.
//!
//! Taal is the grammar of sound. Naad makes the sound. Svara shapes
//! the voice. Taal organizes the music.
//!
//! ## Design Principles
//!
//! - Theory-agnostic core — Western, Hindustani, and Carnatic systems
//!   are feature-gated specializations over shared primitives
//! - Pitch is represented as frequency ratios, not just MIDI numbers
//! - Rhythm is represented as rational subdivisions, not just floats
//! - All types are Serialize + Deserialize

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::panic)]
#![warn(missing_docs)]

mod pitch;
mod interval;
mod scale;
mod chord;
mod rhythm;
mod key;
mod error;

pub use pitch::*;
pub use interval::*;
pub use scale::*;
pub use chord::*;
pub use rhythm::*;
pub use key::*;
pub use error::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pitch_class_serde_roundtrip() {
        let pc = PitchClass::new(9); // A
        let json = serde_json::to_string(&pc).unwrap();
        let back: PitchClass = serde_json::from_str(&json).unwrap();
        assert_eq!(pc, back);
    }

    #[test]
    fn test_interval_semitones() {
        assert_eq!(Interval::PERFECT_FIFTH.semitones(), 7);
        assert_eq!(Interval::OCTAVE.semitones(), 12);
        assert_eq!(Interval::MINOR_THIRD.semitones(), 3);
    }

    #[test]
    fn test_time_signature_beats() {
        let ts = TimeSignature::new(4, 4);
        assert_eq!(ts.beats_per_measure(), 4);
        assert_eq!(ts.beat_unit(), 4);
    }

    #[test]
    fn test_scale_major_intervals() {
        let major = Scale::major();
        assert_eq!(major.intervals(), &[2, 2, 1, 2, 2, 2, 1]);
    }

    #[test]
    fn test_chord_major_triad() {
        let chord = Chord::major_triad(PitchClass::C);
        assert_eq!(chord.root(), PitchClass::C);
        assert_eq!(chord.intervals().len(), 2); // root is implicit
    }
}
