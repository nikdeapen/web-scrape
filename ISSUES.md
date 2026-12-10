# Issues

This document lists the issues with code that already exists.

## Source

- Fix `Error::InvalidUrl` holding the URL as it was given, with its user info.
    - A rejected `https://user:secret@example.com/` prints the credentials in its `Display` &
      `Debug` output.
- Fix `WebSource::default` panicking inside an async runtime or when the TLS backend fails.
    - It calls the `Client::new` of `reqwest`, & there is no way to give the source a client.
    - A setter of the client would fix this & allow timeouts, proxies, & redirect policies.
- Mark the `Authorization` & `Cookie` header values as sensitive in `set_header`.
    - The `Debug` output of a `WebSource` shows them otherwise.
- Add the URL to `Error::InvalidResponseStatus`, so the error says which download failed.

## Scrape

- Loosen the `Fn` bounds of the scrape fns to `FnOnce` & `FnMut`, which accept more closures.
    - `only`, `optional`, & `WebSource::scrape` call it once & `all` calls it in a loop.

## Errors

- Keep the causes of `InvalidUrl`, `InvalidHeader`, & `InvalidExtension` as errors, not strings.
    - They cannot be matched & `source` returns `None` for them.
- Put `#[non_exhaustive]` before the derives on `Error`.
- Add `#[non_exhaustive]` to `ScrapeError`, so a new variant is not a breaking change.

## Docs

- Add `# Errors` sections to the fallible public fns.
- Move the inline `Note:` text of `get` into a `# Note` section without wrapped lines.
- Fix the docs of `set_user_agent` & `with_user_agent`, which name a `value` param.

## Cargo

- Turn off the default features of `scraper`, which build the `getopts` dep of its binary.

## Style

- Make `WebSource::parse_url` private, since it does not use the source.
