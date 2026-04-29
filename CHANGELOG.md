# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-04-03

### Added
- Initial scaffold
- `PitchClass` — 12-tone equal temperament pitch classes (0-11)
- `Pitch` — concrete pitch (class + octave), MIDI and frequency conversion
- `Interval` — chromatic intervals with named constants (unison through octave)
- `Scale` — interval-step patterns (major, natural minor, harmonic minor, pentatonic, chromatic)
- `Chord` — root + intervals (major triad, minor triad, dominant seventh)
- `TimeSignature` — beats per measure and beat unit
- `Tempo` — BPM with beat duration calculation
- `KeySignature` — tonic + scale combinations
- `TaalError` — error types for invalid inputs
- Feature gates: `western`, `hindustani`, `carnatic`, `full`
- Serde support for all types
