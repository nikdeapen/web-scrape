# Changelog

## Unreleased

### Other Changes

- Turned on the `gzip` feature of `reqwest`, so gzip responses are decompressed.
- Moved the crate to the 2024 edition.
- Set the minimum Rust version to 1.88, which the dependencies already needed. Raising it is a
  breaking change.
- Added `#[must_use]` to the getters & the builders that return `Self`.
- Made the README the crate docs & added the docs of the modules & the error fields.

## 0.11.0 & Earlier

- These releases predate this file. Their changes are in the git history.
