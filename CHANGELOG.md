# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Removed unused `TruncatedFormatter` struct
- Removed proc-macro-error2 crate
- Fully replaced bloated `windows` crate with `windows-sys`
- Enable `alloc` feature automatically with `std` feature

### Added

- Make sys implementations public and rearranged crate tree

### Fixed

- Feature flag related issues on windows with the windows-sys crate

For older version's changelogs, see the [releases](https://github.com/jewlexx/dirkill/releases) page.

[Unreleased]: https://github.com/jewlexx/quork/compare/v0.9.0...HEAD