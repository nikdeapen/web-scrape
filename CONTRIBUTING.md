# Contributing

This guide outlines how contributions should be made to the codebase.

## Pull Requests

The `master` branch is protected, so every change is made on a branch & merged with a pull request.

- Each pull request is one coherent change.
- The build workflow must pass. Its checks include:

```sh
cargo fmt --all -- --check
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps
```

## Commits

A commit message is a tag & one sentence, with no description.

```text
[cache] Added the purge of a host.
```

The tag is the area of the change, like `[cache]`, `[scrape]` or `[source]`. It is `[cargo]` for the
project outside of `src/` & `[*]` for a change across many areas.
