# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Versions `0.0.x` are considered early alpha. Breaking changes may occur in any
release during this time, including patch releases.

## [Unreleased]

### Added

- `ErrorKind` now supports having attached associated data.
- `Description` now supports `FnOnce() -> D`, to allow for lazy descriptions.

### Breaking Change

- Field binding in `#[error(...)]` on variants for `ErrorDomain` has changed.
- `StaticString` was renamed to `Description`.
- `Description` no longer requires `Send`, `Sync`, or `'static`.
- `Description::try_borrow` was removed, and `Description::into_borrowed` added.

## [0.0.2] - 2026-11-20

### Added

- Fixed an issue where the `README` wasn't appearing on the crates registry.

## [0.0.1] - 2026-11-20

### Added

- Published the initial version of the crate.

[Unreleased]: https://github.com/sigseis/error-kind/compare/v0.0.1...HEAD
[0.0.2]: https://github.com/sigseis/error-kind/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/sigseis/error-kind/releases/tag/v0.0.1
