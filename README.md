# Taal

**Taal** (Sanskrit: ताल — rhythmic cycle) — Music theory primitives for AGNOS.

Taal is the grammar of sound. Naad makes the sound. Svara shapes the voice. Taal organizes the music.

## Features

- **Pitch** — pitch classes (0-11) and concrete pitches (class + octave, MIDI-compatible)
- **Intervals** — all chromatic intervals with named constants
- **Scales** — major, minor, harmonic minor, pentatonic, chromatic (extensible)
- **Chords** — triads and seventh chords built from intervals over a root
- **Rhythm** — time signatures and tempo
- **Key signatures** — tonic + scale combinations

## Design Principles

- Theory-agnostic core — Western, Hindustani, and Carnatic systems are feature-gated specializations, not hardcoded assumptions
- All types are `Serialize` + `Deserialize`
- Zero `unwrap`/`panic` in library code
- `#[must_use]` on all pure functions

## Feature Flags

| Flag | Description |
|------|-------------|
| `western` | Western music theory extensions |
| `hindustani` | Hindustani (North Indian) raga/taal system |
| `carnatic` | Carnatic (South Indian) raga/tala system |
| `full` | All of the above |

## License

GPL-3.0-only
