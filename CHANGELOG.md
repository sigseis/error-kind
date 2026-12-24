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
- Whether to `Arc`/`Box`/`Rc` is now a decision the end-user can make.
- `Described`, `Detailed`, `Diagnostics`, and `Enveloped` can be configured to
  capture location information now.
- Description data is now able to capture static strings if not configured to
  have the alloc feature.
- Errors now return error source by looking through the context information.
- Added `ContextEntry` type to grant access to context information.
- Context information can be asked to attempt to downcast to the underlying
  type (fallibly).
- You can now access information from an envelope if desired (`description()`,
  `location()`, `context()`, etc).
- There is now one envelope implementation, `ConfigurableEnvelope`. The other
  pre-existing envelopes are now type aliases to this one envelope.
- Added new `Options`, `Enabled`, and `Disabled` types for configuring the
  configurable envelope.
- Added `SourceError` context binding to suggest a piece of context should be
  considered a source error.

### Breaking Change

- Field binding in `#[error(...)]` on variants for `ErrorDomain` has changed.
- `StaticString` was renamed to `Description`.
- `Description` no longer requires `Send`, `Sync`, or `'static`.
- `Description::try_borrow` was removed, and `Description::into_borrowed` added.
- Renamed `envelopes` to `envelope` (singular).
- Removed `Located`, because it's the same as `Enveloped<K, Enabled>`.
- `Context` was changed to require the `Any` supertrait.
- `ErrorEnvelope` was renamed to `Envelope` to match other similar trait naming
  conventions in the crate.
- Changed `OptionExt` and `ResultExt` to be easier to use.
- Renamed `ErrorContext` to `WithContext`.

## [0.0.2] - 2026-11-20

### Added

- Fixed an issue where the `README` wasn't appearing on the crates registry.

## [0.0.1] - 2026-11-20

### Added

- Published the initial version of the crate.

[Unreleased]: https://github.com/sigseis/error-kind/compare/v0.0.1...HEAD
[0.0.2]: https://github.com/sigseis/error-kind/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/sigseis/error-kind/releases/tag/v0.0.1
