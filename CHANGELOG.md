# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres
to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.0.0] - 2026-12-29

First release.

### Added

- `infer`, which finds the formats that read all the values of a column.
- `Column`, to do it one value at a time, without the ones that are wrong, or with only some years.
- `Format`, with its text for `strptime`, its first and last dates, and if they are sorted.

[Unreleased]: https://github.com/fernandodilland/dateinfer/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/fernandodilland/dateinfer/releases/tag/v1.0.0
