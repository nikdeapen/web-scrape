# Notes

## Project

- The dependencies in the public API are re-exported, so a client never has to sync their versions.
- `enc` & `sha2` are not re-exported, since they are only used for the cache file names.
- The `json` feature is optional, since only json content needs `serde` & `serde_json`.
- The `main` feature of `scraper` is off, since it only builds the `getopts` dep of its binary.
- The `gzip` feature of `reqwest` is on, so a server can send a page compressed.
- `Error` & `ScrapeError` are `#[non_exhaustive]`, so a new variant is not a breaking change.

## Source

- The client is blocking, so a download panics inside an async runtime.
- The default client is built at the first download, so making a source never panics.
- A client that cannot be built is an `Error::Source` at the first download.
- The client can be set, so its builder sets the timeouts, proxies, & redirect policy.
- Only `http` & `https` URLs are downloaded, since the client is an HTTP client.
- Another scheme is an `Error::UnsupportedScheme`, not an `InvalidUrl`, since the URL is valid.
- Only a `200` or `204` response is content, so an error page is never returned or cached.
- The error of any other status holds the response headers, so a client can read `Retry-After`.
- Those headers are boxed, so the error stays small in the errors of a client.
- A `204` response is not cached, so the next get asks the server again.
- The fragment is not sent, since a fragment is only for the client.
- The text is decoded as UTF-8 only. Decoding by the `Content-Type` charset is future work.
- A failed cache write is ignored by a get, since the data was downloaded.
- `parse_url` is private, since it does not use the source.

## Cache

- A file name is the SHA-256 of the URL as hex, so a URL of any length can be cached.
- The hex is lowercase, so two URLs never share a file on a case-insensitive file system.
- The key is the URL without its fragment, since the fragment is not sent.
- The key is only the URL, so a page is shared by sources with different headers.
- The shard folder is the first two hex chars of the hash, so a folder never holds too many files.
- A domain folder has its labels reversed, so the subdomains of a domain sort together.
- An IPv6 folder has its ':' chars as '_' chars, since ':' is not valid in a Windows file name.
- An IPv6 folder is in brackets, so it is never the folder of a domain like `__1`.
- An extension with a path separator is rejected, so a cache file stays in its shard folder.
- A write overwrites atomically, so a reader sees the old data or the new data, never part of one.
- A `remote` hit is written back to the `local` folder, so the next read of it is local.
- A failed write-back is ignored, since the data was read.
- An entry never expires. It is kept until it is overwritten or its host is purged.
- The cache layout of 0.11 was dropped rather than migrated, so its data is downloaded again.

## Scrape

- A selection selects from the descendants of an element, so it never selects the element itself.
- `only` fails on no element or more than one, so a changed page is an error, not a wrong value.
- `optional` fails on more than one element, for the same reason.
- A scrape fn returns a `Result`, so scrapes nest & an error is returned with `?`.
- The scrape fns take `FnOnce` & `FnMut`, which accept more closures than `Fn`.
- `WebScraper` is `Copy`, since it is a reference to an element.

## Security

- `Error::InvalidUrl` has no URL in its `Display` output & no user info in its `Debug` output.
- So a rejected URL with user info never shows its credentials.
- A parsed `WebUrl` never holds user info, so the URL of any other error has none either.
- The rest of the URL is still shown, so a secret in its path or query can leak.
- `set_header` marks the `Authorization`, `Proxy-Authorization`, & `Cookie` values as sensitive.
- So the `Debug` output of a source does not show them.
- The `Set-Cookie` values of a response are marked too, since an error holds its headers.
- A header inserted through `headers_mut` is not marked, so it must be marked by the caller.
- The cache is keyed by the URL only, so a page downloaded with credentials is in the cache.
- A source that shares the cache folder reads that page without the credentials.
