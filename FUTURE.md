# Future

This document lists the planned work that is not started yet.

## Project

- Add a `cargo semver-checks` CI job after 1.0.

## Docs

- Rewrite the README in the style of `web-url`, with an example of each module.
- Add a `NOTES.md` file with the design decisions.

## Tests

- Add the unit tests of the scrape fns, which have none.
- Add the integration tests of the source & the cache, with a local HTTP server.

## Cache

- Add an `r2` feature that turns on the `r2` feature of `file-storage`, for a remote cache in R2.

## Source

- Add the decoding of text by its `Content-Type` charset, rather than only as UTF-8.
