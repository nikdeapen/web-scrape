# web-scrape

This library aids in scraping data from the web.

## Features & Dependencies

    web-scrape = "0.11.0-rc.3"

### Features

    json            # for deserializing json responses with `serde_json`

### Dependencies

    address         # for host representation
    bytes           # for downloading data
    clerr           # for error reporting
    enc             # for web-cache file-name encoding
    file-storage    # for web-caching
    http            # for header & status representation
    web-url         # for url representation
    reqwest         # for data sourcing
    scraper         # for scraping
    serde           # for json deserialization        (feature: json)
    serde_json      # for json deserialization        (feature: json)

The dependencies exposed by the public API are re-exported, so clients do not need to declare them
separately. Use `web_scrape::http::HeaderMap` rather than adding `http` to your own manifest.
