pub use web_source::*;

mod web_source;

mod download;
mod get;
mod parse_url;
mod scrape;

#[cfg(feature = "json")]
mod json;
