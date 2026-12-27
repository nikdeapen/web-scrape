# web-scrape

[![Build](https://github.com/nikdeapen/web-scrape/actions/workflows/build.yml/badge.svg)](https://github.com/nikdeapen/web-scrape/actions/workflows/build.yml)
[![Crates.io](https://img.shields.io/crates/v/web-scrape.svg)](https://crates.io/crates/web-scrape)
[![Docs.rs](https://docs.rs/web-scrape/badge.svg)](https://docs.rs/web-scrape)
[![License](https://img.shields.io/crates/l/web-scrape.svg)](https://github.com/nikdeapen/web-scrape/blob/master/LICENSE)

This library aids in scraping data from the web. It downloads pages through a local & remote cache
& selects the data from their html elements.

## Usage

```toml
web-scrape = "0.12.0"
```

## Example

```rust,no_run
use web_scrape::file_storage::{FolderPath, StoragePath};
use web_scrape::source::WebSource;

/// A product on the page.
struct Product {
    name: String,
    price: String,
}

let cache: FolderPath = StoragePath::parse("/tmp/web-cache/").unwrap().make_folder();
let source: WebSource = WebSource::default()
    .with_user_agent("my-scraper/1.0")
    .unwrap()
    .with_local_cache(cache);

// The page is downloaded once & read from the cache after that.
let products: Vec<Product> = source
    .scrape_str("https://example.com/products", |s| {
        s.all(".product", |p| {
            Ok(Product {
                name: p.only_text(".name")?,
                price: p.only_text(".price")?,
            })
        })
    })
    .unwrap();
```

## Features

The dependencies in the public API are re-exported, like `web_scrape::http`, so they do not need
to be declared. They are [`address`](https://crates.io/crates/address),
[`clerr`](https://crates.io/crates/clerr), [`file-storage`](https://crates.io/crates/file-storage),
[`http`](https://crates.io/crates/http), [`reqwest`](https://crates.io/crates/reqwest),
[`scraper`](https://crates.io/crates/scraper), & [`web-url`](https://crates.io/crates/web-url).

The following optional feature adds dependencies:

- `json`: Adds `WebSource::get_json` & `get_json_str`, which deserialize the json content with
  `serde_json`. The `serde` & `serde_json` crates are re-exported too.

```toml
web-scrape = { version = "0.12.0", features = ["json"] }
```

## Rust Version

The minimum supported Rust version is the `rust-version` in `Cargo.toml`, which the build checks.
Raising it is a breaking change.

## Sourcing

The `source` module gets data from the web with a `WebSource`. Every get reads the cache first &
only downloads the data when it is not cached.

- `get` gets the content as text & `get_data` as bytes.
- `get_json` gets the content as a deserialized value, with the `json` feature.
- `scrape` gets the content & scrapes its html with a fn, which is given a `WebScraper`.
- The `_str` variants, like `get_str`, parse the URL first.
- Only `http` & `https` URLs are downloaded. Any other scheme is an `Error::UnsupportedScheme`.
- A `200` response is the content & a `204` response is empty content. Any other status is an
  `Error::InvalidResponseStatus`, which holds the URL, the status, & the response headers.
- The text is decoded as UTF-8, so text in another encoding is an `Error::InvalidString`.
- The fragment of the URL is not sent, since a fragment is only for the client.
- A gzip response is decompressed.

The client is a blocking `reqwest` client. It is built at the first download, unless one is set
with `set_client`. The client sets the timeouts, proxies, & redirect policy of the downloads. A
redirect is followed by default, so a `3xx` status is only seen with a policy that stops it.

```rust,no_run
use std::time::Duration;
use web_scrape::reqwest::blocking::Client;
use web_scrape::source::WebSource;

let client: Client = Client::builder().timeout(Duration::from_secs(30)).build().unwrap();
let source: WebSource = WebSource::default()
    .with_client(client)
    .with_header("accept-language", "en")
    .unwrap();

let text: String = source.get_str("https://example.com/").unwrap();
let data: Vec<u8> = source.get_data_str("https://example.com/logo.png").unwrap();
```

A download panics inside an async runtime, since the client is blocking.

## Caching

The `cache` module caches the downloaded data in files with a `WebCache`. A source has a cache,
which has no folders by default, so nothing is cached until a folder is set.

- The `local` folder is read first & the `remote` folder is only read when the data was not found.
- A `remote` hit is written back to the `local` folder.
- A write goes to every folder & replaces the entry atomically, so a reader never sees part of one.
- A source ignores a failed cache write, since the data was downloaded. A `204` is never cached.
- An entry is kept until it is overwritten or its host is purged with `purge`.

The cache file of a URL is at `{host}/{shard}/{hash}.{extension}` in a folder:

- The `host` is the host of the URL. A domain has its labels reversed, like `com.example.www`.
- The `hash` is the SHA-256 of the URL without its fragment, as lowercase hex.
- The `shard` is the first two chars of the `hash`, so a host folder holds at most 256 folders.
- The `extension` is `web-cache`, which can be changed with `set_extension`.

```rust
use web_scrape::cache::WebCache;
use web_scrape::file_storage::FolderPath;
use web_scrape::web_url::WebUrl;

let cache: WebCache = WebCache::default().with_local(FolderPath::temp().unwrap());
let url: WebUrl = "https://example.com/page".parse().unwrap();
assert_eq!(cache.read(&url).unwrap(), None);

cache.write(&url, b"data").unwrap();
assert_eq!(cache.read(&url).unwrap().as_deref(), Some(b"data".as_slice()));

// The fragment is not part of the cache key.
let url: WebUrl = "https://example.com/page#top".parse().unwrap();
assert_eq!(cache.read(&url).unwrap().as_deref(), Some(b"data".as_slice()));

cache.purge(url.host()).unwrap();
assert_eq!(cache.read(&url).unwrap(), None);
```

## Scraping

The `scrape` module selects data from html elements with a `WebScraper`. A selection is a CSS
selector, which selects from the descendants of the element.

- `only` scrapes the one selected element. No element or more than one is an error.
- `optional` scrapes the selected element, if there is one. More than one is an error.
- `all` scrapes every selected element & `all_flat` skips the elements scraped as `None`.
- Each has `_text`, `_att`, & `_html` variants that get the text, an attribute, or the html.

The scrape fns take a fn that is given a `WebScraper` for the selected element, so scrapes nest &
an error is returned with `?`. An element that is missing or repeated is an error, rather than a
value that is silently wrong.

```rust
use web_scrape::scrape::{ScrapeError, WebScraper};
use web_scrape::scraper::Html;

let html: Html = Html::parse_document(
    r#"<h1>Products</h1>
    <div class="product"><a href="/a">A</a><span class="sale">Sale</span></div>
    <div class="product"><a href="/b">B</a></div>"#,
);
let scraper: WebScraper = WebScraper::from(html.root_element());

assert_eq!(scraper.only_text("h1").unwrap(), "Products");
assert_eq!(scraper.all_att("a", "href").unwrap(), ["/a", "/b"]);
assert_eq!(scraper.optional_text("h2").unwrap(), None);

let sales: Vec<Option<String>> = scraper
    .all(".product", |p| p.optional_text(".sale"))
    .unwrap();
assert_eq!(sales, [Some("Sale".to_string()), None]);

let error: ScrapeError = scraper.only_text("a").unwrap_err();
assert!(matches!(error, ScrapeError::ExpectedOneGotMultiple { .. }));
```

## Errors

Every fallible fn of a source or a cache returns a `web_scrape::Error`. The scrape fns return a
`ScrapeError`, which a source returns as an `Error::Scrape`. Both are `#[non_exhaustive]`, so a new
variant is not a breaking change.

The errors avoid showing credentials:

- An `Error::InvalidUrl` has no URL in its `Display` output & no user info in its `Debug` output.
- A parsed URL never holds user info, so the URL of any other error has none either.
- The rest of the URL is still shown, so a secret in its path or query can leak.
- The `Authorization`, `Proxy-Authorization`, & `Cookie` headers are marked as sensitive by
  `set_header`, so the `Debug` output of a source does not show them.

## Issues & Contributing

See [ISSUES.md](https://github.com/nikdeapen/web-scrape/blob/master/ISSUES.md) for issues,
[FUTURE.md](https://github.com/nikdeapen/web-scrape/blob/master/FUTURE.md) for future work &
[CONTRIBUTING.md](https://github.com/nikdeapen/web-scrape/blob/master/CONTRIBUTING.md) for
guidelines.
