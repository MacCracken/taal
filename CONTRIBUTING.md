# Contributing to Taal

Thank you for your interest in contributing to Taal.

## Getting Started

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run `cargo fmt --check`, `cargo clippy --all-features --all-targets -- -D warnings`, and `cargo test`
5. Submit a pull request

## Guidelines

- All types must implement `Serialize` + `Deserialize`
- Use `#[must_use]` on all pure functions
- Use `#[non_exhaustive]` on all public enums
- Zero `unwrap`/`panic` in library code
- Include serde roundtrip tests for new types
- Cite sources for any music theory algorithms, formulas, or constants

## License

By contributing, you agree that your contributions will be licensed under GPL-3.0-only.
