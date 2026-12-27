use crate::scrape::ScrapeError;
use clerr::Report;
use http::{HeaderMap, StatusCode};
use std::fmt::{Display, Formatter};
use std::string::FromUtf8Error;
use web_url::{ValueError, WebUrl};

/// An error scraping data from the web.
#[non_exhaustive]
#[derive(Debug)]
pub enum Error {
    /// An uncategorized error.
    Other(Report),

    /// There was an error reading or writing the cache storage.
    Storage(file_storage::Error),

    /// The web data was not properly UTF-8 encoded.
    InvalidString(FromUtf8Error),

    /// The response status code was not `200` or `204`.
    InvalidResponseStatus {
        /// The URL of the request.
        url: WebUrl,

        /// The status code of the response.
        status: StatusCode,

        /// The headers of the response, like `Retry-After`.
        ///
        /// # Note
        /// - The `Set-Cookie` values are marked as sensitive.
        /// - So the `Debug` output of the error does not show them.
        headers: Box<HeaderMap>,
    },

    /// The URL was invalid.
    ///
    /// # Note
    /// - The `Display` output has no URL & the `Debug` output has no user info.
    /// - So the error never shows the credentials of a URL with user info.
    InvalidUrl(ValueError<String>),

    /// The URL scheme was not `http` or `https`.
    UnsupportedScheme(WebUrl),

    /// The http header name or value was invalid.
    InvalidHeader {
        /// The name of the invalid header.
        name: String,

        /// The http error.
        error: http::Error,
    },

    /// The cache file extension was empty, started with a '.', or contained a path separator.
    InvalidExtension(String),

    /// The json data from the URL was invalid.
    #[cfg(feature = "json")]
    InvalidJson {
        /// The URL of the json data.
        url: WebUrl,

        /// The json deserialization error.
        error: serde_json::Error,
    },

    /// There was an error sourcing the data.
    Source(reqwest::Error),

    /// There was an error scraping the data.
    Scrape(ScrapeError),
}

impl From<Report> for Error {
    fn from(report: Report) -> Self {
        Self::Other(report)
    }
}

impl From<FromUtf8Error> for Error {
    fn from(error: FromUtf8Error) -> Self {
        Self::InvalidString(error)
    }
}

impl From<file_storage::Error> for Error {
    fn from(error: file_storage::Error) -> Self {
        Self::Storage(error)
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Source(error)
    }
}

impl From<ScrapeError> for Error {
    fn from(error: ScrapeError) -> Self {
        Self::Scrape(error)
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Other(report) => write!(f, "{}", report),
            Self::Storage(error) => write!(f, "storage error: {}", error),
            Self::InvalidString(error) => write!(f, "invalid utf-8 string: {}", error),
            Self::InvalidResponseStatus { url, status, .. } => {
                write!(f, "invalid response status {} from '{}'", status, url)
            }
            Self::InvalidUrl(error) => write!(f, "invalid url: {}", error),
            Self::UnsupportedScheme(url) => {
                write!(
                    f,
                    "unsupported url scheme, not 'http' or 'https': '{}'",
                    url
                )
            }
            Self::InvalidHeader { name, error } => {
                write!(f, "invalid header '{}': {}", name, error)
            }
            Self::InvalidExtension(extension) => {
                write!(f, "invalid cache file extension: '{}'", extension)
            }
            #[cfg(feature = "json")]
            Self::InvalidJson { url, error } => {
                write!(f, "invalid json from '{}': {}", url, error)
            }
            Self::Source(error) => write!(f, "source error: {}", error),
            Self::Scrape(error) => write!(f, "scrape error: {}", error),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Other(report) => Some(report),
            Self::Storage(error) => Some(error),
            Self::InvalidString(error) => Some(error),
            Self::InvalidUrl(error) => Some(error),
            Self::InvalidHeader { error, .. } => Some(error),
            #[cfg(feature = "json")]
            Self::InvalidJson { error, .. } => Some(error),
            Self::Source(error) => Some(error),
            Self::Scrape(error) => Some(error),
            Self::InvalidResponseStatus { .. } | Self::UnsupportedScheme(_) => None,
            Self::InvalidExtension(_) => None,
        }
    }
}
