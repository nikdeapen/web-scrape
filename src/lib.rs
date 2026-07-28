// The dependencies exposed by the public API are re-exported so clients do not have to declare
// them separately and keep the versions in sync.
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

pub mod cache;
pub mod scrape;
pub mod source;
