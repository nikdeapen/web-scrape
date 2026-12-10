# Issues

This document lists the issues with code that already exists.

## Cache

- Fix the cache file names on case-insensitive file systems, like the macOS & Windows defaults.
    - A file name is the base-64 of the URL, which is case-sensitive.
    - `https://example.com/paaaadl` & `https://example.com/paaGadR` share a file on macOS, so one
      reads the data of the other.
- Fix the cap on the URL length, which comes from the base-64 file name & the 255 byte `NAME_MAX`.
    - A URL of more than 183 chars fails the cache write with `File name too long`.
    - A hash of the URL as the file name would fix this & the case issue together.
- Remove the fragment from the cache key, since the download already removes it.
    - `/a#x` & `/a#y` are downloaded & cached twice for the same data.
- Replace the delete & write of a cache entry with an atomic overwrite.
    - A read between the two misses the entry.
    - `file-storage` 0.11 writes to a temp file first, so a crash no longer leaves a partial entry.
- Fix the folder of a host with an underscore, which can be the folder of an IPv6 host.
    - `http://__1/` & `http://[::1]/` share the `__1` folder, so a purge of one purges both.
- Decide if a failed cache write fails the get, since the data was already downloaded.
    - A URL that is too long to cache cannot be read at all while a cache is set.
    - A failed write-back of a remote hit to the local cache fails the read the same way.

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
- Move the inline `Note:` text of `file_name` & `get` into `# Note` sections without wrapped lines.
- Fix the docs of `set_user_agent` & `with_user_agent`, which name a `value` param.

## Cargo

- Turn off the default features of `scraper`, which build the `getopts` dep of its binary.

## Style

- Add the input to the assertion message in the loop of the `file_path` test.
- Decide if `WebSource::parse_url` stays a public fn of the source, since it does not use it.
