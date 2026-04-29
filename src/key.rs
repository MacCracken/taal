//! Key signatures.

use serde::{Deserialize, Serialize};
use crate::{PitchClass, Scale};

/// A key signature — a root pitch class and a scale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeySignature {
    /// The tonic (root note).
    pub tonic: PitchClass,
    /// The scale type.
    pub scale: Scale,
}

impl KeySignature {
    /// Create a key signature.
    #[must_use]
    pub fn new(tonic: PitchClass, scale: Scale) -> Self {
        Self { tonic, scale }
    }

    /// C major.
    #[must_use]
    pub fn c_major() -> Self {
        Self::new(PitchClass::C, Scale::major())
    }

    /// A minor.
    #[must_use]
    pub fn a_minor() -> Self {
        Self::new(PitchClass::A, Scale::natural_minor())
    }
}
