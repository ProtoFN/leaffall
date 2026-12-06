# Changelog

I just wanted small utility crate, but to comfortly use it in projects, it should be on [crates.io](https://crates.io/).

Changelogs are useless.

## [Unreleased]

### Added

- Add docs link to `README.md`.

### Fixed

- Reorder `pub use`.

## [0.4.1] - 2026-11-24

### Fixed

- Use `std::mem::take()` instead of `std::mem::replace()`.

## [0.4.0] - 2026-11-24

### Added

- Add `add_hook()` under `std` feature.
- Add `add_hook()` to example.

### Changed

- Make this crate not always `no_std`.
- Rename function in `ShutdownStageEvent` from `notify()` to `shutdown()`.
- Update `README.md`.

## [0.3.0] - 2026-08-09

### Added

- Add documentation.

### Changed

- Reexport `guard::ShutdownGuard`.

## [0.2.0] - 2026-08-08

### Changed

- Rename `async` feature to `event`.
- Rewrite to use `event-listener` crate.
- Make `event` feature works in `no_std`.
- Move `guard_future()` to work without `event` feature.
- Make this crate always `no_std`.
- Make `wait_complete()` not require static lifetime.

### Fixed

- Scope language in `README.md`.

## [0.1.1] - 2026-08-06

### Added

- Link to crate in `README.md`.

## [0.1.0] - 2026-08-06

### Added

- Add `leaffall`.

[0.4.1]: https://github.com/ProtoFN/leaffall/tree/v0.4.1
[0.4.0]: https://github.com/ProtoFN/leaffall/tree/v0.4.0
[0.3.0]: https://github.com/ProtoFN/leaffall/tree/v0.3.0
[0.2.0]: https://github.com/ProtoFN/leaffall/tree/v0.2.0
[0.1.1]: https://github.com/ProtoFN/leaffall/tree/v0.1.1
[0.1.0]: https://github.com/ProtoFN/leaffall/tree/v0.1.0
[@ProtoFN]: https://github.com/ProtoFN
