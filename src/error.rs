//! Error types for taal.

use thiserror::Error;

/// Errors that can occur in taal operations.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum TaalError {
    /// Invalid pitch class value.
    #[error("invalid pitch class: {0} (must be 0-11)")]
    InvalidPitchClass(u8),

    /// Invalid time signature.
    #[error("invalid time signature: {numerator}/{denominator}")]
    InvalidTimeSignature {
        /// Numerator.
        numerator: u8,
        /// Denominator.
        denominator: u8,
    },

    /// Invalid tempo.
    #[error("invalid tempo: {0} BPM")]
    InvalidTempo(f64),
}
