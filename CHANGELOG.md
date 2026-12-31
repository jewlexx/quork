# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.11.0]

### Changed

- Reworked flip traits

## [0.10.0]

### Changed

- Removed unused `TruncatedFormatter` struct
- Removed proc-macro-error2 crate
- Fully replaced bloated `windows` crate with `windows-sys`
- Removed `std` and `alloc` crates when not needed

### Added

- Make sys implementations public and rearranged crate tree

### Fixed

- Feature flag related issues on windows with the windows-sys crate

For older version's changelogs, see the [releases](https://github.com/jewlexx/dirkill/releases) page.

[Unreleased]: https://github.com/jewlexx/quork/compare/v0.11.0...HEAD
[0.11.0]: https://github.com/jewlexx/quork/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/jewlexx/quork/compare/v0.9.1...v0.10.0