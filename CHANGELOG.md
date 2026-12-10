# Changelog

## Unreleased

### Breaking Changes: API

- Raised the dependencies that are re-exported with breaking changes, since their types are part of
  the public API:
    - `address` from 0.20 to 0.29.
    - `clerr` from 0.11 to 0.12.
    - `enc` from 0.20 to 0.22.
    - `file-storage` from 0.9 to 0.11.
    - `scraper` from 0.27 to 0.29.
    - `web-url` from 0.11 to 0.14.

### Breaking Changes: Parsing & Caching

- URLs are parsed by the rules of `web-url` 0.14:
    - A host whose last label is a number or a hex number is rejected, unless it is an IPv4 address.
    - A host with an underscore is accepted, like `http://my_service/`.
- URLs are normalized by the rules of `web-url` 0.14, so a URL with a percent-encoded octet in its
  path, query or fragment can have a new cache file name. Its old cache file is no longer read, so
  its data is downloaded again.

### Other Changes

- Raised the minimum versions of `http`, `reqwest`, `serde`, & `serde_json` to their latest.

- Turned on the `gzip` feature of `reqwest`, so gzip responses are decompressed.
- Moved the crate to the 2024 edition.
- Set the minimum Rust version to 1.89, which `file-storage` 0.11 needs through `uuid` 1.29.
  Raising it is a breaking change.
- Added `#[must_use]` to the getters & the builders that return `Self`.
- Made the README the crate docs & added the docs of the modules & the error fields.

## 0.11.0 & Earlier

- These releases predate this file. Their changes are in the git history.
