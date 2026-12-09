#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, doc(auto_cfg))]

// The dependencies exposed by the public API are re-exported.
// So clients do not have to declare them separately and keep the versions in sync.
pub use address;
pub use clerr;
pub use enc;
pub use file_storage;
pub use http;
pub use reqwest;
pub use scraper;
pub use web_url;

#[cfg(feature = "json")]
pub use serde;
#[cfg(feature = "json")]
pub use serde_json;

pub use error::*;

mod error;

/// The caching of web data in local & remote folders.
pub mod cache;

/// The scraping of data from html elements.
pub mod scrape;

/// The sourcing of data from the web, through the cache.
pub mod source;
