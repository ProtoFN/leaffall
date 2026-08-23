# Changelog

I just wanted small utility crate, but to comfortly use it in projects, it should be on [crates.io](https://crates.io/).

Changelogs are useless.

## [Unreleased]

## [0.3.0] - 2026-08-09

### Added

- Documentation.

### Changed

- Reexport `guard::ShutdownGuard`.

## [0.2.0] - 2026-08-08

### Changed

- Renamed `async` feature to `event`.
- Rewrite to use `event-listener` crate.
- Now `event` feature works in `no_std`.
- Move `guard_future()` to work without `event` feature.
- This crate is always `no_std` now.
- `wait_complete()` no longer requires static lifetime.

### Fixed

- Scope language in README.md.

## [0.1.1] - 2026-08-06

### Added

- Link to crate in README.md.

## [0.1.0] - 2026-08-06

### Added

- `leaffall`.

[0.3.0]: https://github.com/ProtoFN/leaffall/tree/v0.3.0
[0.2.0]: https://github.com/ProtoFN/leaffall/tree/v0.2.0
[0.1.1]: https://github.com/ProtoFN/leaffall/tree/v0.1.1
[0.1.0]: https://github.com/ProtoFN/leaffall/tree/v0.1.0
[@ProtoFN]: https://github.com/ProtoFN
