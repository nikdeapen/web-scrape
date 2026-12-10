# web-scrape

This library aids in scraping data from the web.

## Features & Dependencies

```toml
web-scrape = "0.11.1"
```

### Features

```text
json            # for deserializing json responses with `serde_json`
```

### Dependencies

```text
address         # for host representation
clerr           # for error reporting
enc             # for web-cache file-name encoding
file-storage    # for web-caching
http            # for header & status representation
web-url         # for url representation
reqwest         # for data sourcing, with gzip responses
scraper         # for scraping
serde           # for json deserialization        (feature: json)
serde_json      # for json deserialization        (feature: json)
sha2            # for web-cache file-name hashing
```

The dependencies exposed by the public API are re-exported, so clients do not need to declare them
separately. Use `web_scrape::http::HeaderMap` rather than adding `http` to your own manifest.
