# Changelog

## 0.12.0

### Breaking Changes: API

- Raised the dependencies that are re-exported with breaking changes, since their types are part of
  the public API:
    - `address` from 0.20 to 0.29.
    - `clerr` from 0.11 to 0.12.
    - `file-storage` from 0.9 to 0.11.
    - `scraper` from 0.27 to 0.29.
    - `web-url` from 0.11 to 0.14.
- Removed `WebCache::encoder`, `set_encoder`, & `with_encoder`, since a file name is now a hash.
- Removed `Error::Encoding` & the `enc` re-export, since `enc` is no longer part of the public API.
- Changed `Error::InvalidUrl` to hold the `ValueError<String>` of `web-url`:
    - Its `Display` output has no URL & its `Debug` output has no user info.
    - So a rejected `https://user:secret@example.com/` no longer shows its credentials.
- Added `Error::UnsupportedScheme` for a URL whose scheme is not `http` or `https`, which was an
  `InvalidUrl` error.
- Changed `Error::InvalidHeader` to hold the `http::Error`, rather than its message.
- Changed `Error::InvalidExtension` to hold only the extension, rather than a message.
- Changed `Error::InvalidResponseStatus` to hold the URL of the request, the status, & the headers
  of the response:
    - So a client can wait as long as a `Retry-After` header says.
    - The `Set-Cookie` values are marked as sensitive, so its `Debug` output does not show them.
- Changed the URL of `Error::InvalidJson` from a `String` to a `WebUrl`.
- Made `WebSource::parse_url` private, since it does not use the source.
- Added `#[non_exhaustive]` to `ScrapeError`, so a new variant is not a breaking change.

### Breaking Changes: Parsing

- URLs are parsed by the rules of `web-url` 0.14:
    - A host whose last label is a number or a hex number is rejected, unless it is an IPv4 address.
    - A host with an underscore is accepted, like `http://my_service/`.
    - The percent-encoding of the path is normalized & the hex digits of the query & fragment are
      uppercased.

### Breaking Changes: Caching

- Changed the cache layout, so the data cached by an earlier version is not read & is downloaded
  again:
    - A file name is the SHA-256 of the URL as lowercase hex, rather than the base-64 of the URL.
    - The shard folder is the first two hex chars of the hash, rather than an FNV-1a hash.
    - The folder of an IPv6 host is in brackets, like `[__1]`, so it is never the folder of a
      domain like `__1`.
- Fixed two URLs sharing a cache file on a case-insensitive file system, like the macOS default.
- Fixed a URL of more than 183 chars failing the cache write, since a file name has a fixed length.
- Removed the fragment from the cache key, so URLs that differ by their fragment share an entry.
- Changed a cache write to replace the entry atomically, rather than to delete it first.
- Changed `WebSource::get_data` & the fns that use it to ignore a failed cache write, since the
  data was downloaded.
- Changed `WebCache::read` to ignore a failed write-back of a remote hit, since the data was read.

### Added

- Added `WebSource::set_client` & `with_client`, for the timeouts, proxies, & redirect policy of
  the downloads.

### Other Changes

- Loosened the `Fn` bounds of the scrape fns to `FnOnce` & `FnMut`, which accept more closures.
- Turned off the `main` feature of `scraper`, which builds the `getopts` dep of its binary.
- Added the `# Errors` sections to the docs of the fallible fns.
- Fixed `WebSource::default` panicking when the TLS backend fails. The default client is built at
  the first download & a failure is an `Error::Source`.
- Marked the `Authorization`, `Proxy-Authorization`, & `Cookie` header values as sensitive in
  `WebSource::set_header`, so the `Debug` output of a source does not show them.
- Turned on the `gzip` feature of `reqwest`, so gzip responses are decompressed.
- Raised the `enc` dependency from 0.20 to 0.22 & turned off its default features.
- Raised the minimum versions of `http`, `reqwest`, `serde`, & `serde_json` to their latest.
- Added the `sha2` dependency for the cache file names.
- Moved the crate to the 2024 edition.
- Set the minimum Rust version to 1.89, which `file-storage` 0.11 needs through `uuid` 1.29.
  Raising it is a breaking change.
- Added `#[must_use]` to the getters & the builders that return `Self`.
- Made the README the crate docs & added the docs of the modules & the error fields.

## 0.11.0 & Earlier

- These releases predate this file. Their changes are in the git history.
