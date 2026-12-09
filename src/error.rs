use crate::scrape::ScrapeError;
use clerr::Report;
use http::StatusCode;
use std::fmt::{Display, Formatter};
use std::string::FromUtf8Error;

/// An error scraping data from the web.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// An uncategorized error.
    Other(Report),

    /// There was an error reading or writing the cache storage.
    Storage(file_storage::Error),

    /// There was an error encoding the cache file name.
    Encoding(enc::Error),

    /// The web data was not properly UTF-8 encoded.
    InvalidString(FromUtf8Error),

    /// The response status code was invalid.
    InvalidResponseStatus(StatusCode),

    /// The URL was invalid.
    InvalidUrl {
        /// The invalid URL.
        url: String,

        /// The reason the URL was invalid.
        error_message: String,
    },

    /// The http header name or value was invalid.
    InvalidHeader {
        /// The name of the invalid header.
        name: String,

        /// The reason the header was invalid.
        error_message: String,
    },

    /// The cache file extension was invalid.
    InvalidExtension {
        /// The invalid extension.
        extension: String,

        /// The reason the extension was invalid.
        error_message: String,
    },

    /// The json data from the URL was invalid.
    #[cfg(feature = "json")]
    InvalidJson {
        /// The URL of the json data.
        url: String,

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

impl From<enc::Error> for Error {
    fn from(error: enc::Error) -> Self {
        Self::Encoding(error)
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
            Self::Encoding(error) => write!(f, "encoding error: {}", error),
            Self::InvalidString(error) => write!(f, "invalid utf-8 string: {}", error),
            Self::InvalidResponseStatus(status) => {
                write!(f, "invalid response status: {}", status)
            }
            Self::InvalidUrl { url, error_message } => {
                write!(f, "invalid url '{}': {}", url, error_message)
            }
            Self::InvalidHeader {
                name,
                error_message,
            } => {
                write!(f, "invalid header '{}': {}", name, error_message)
            }
            Self::InvalidExtension {
                extension,
                error_message,
            } => {
                write!(f, "invalid extension '{}': {}", extension, error_message)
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
            Self::Encoding(error) => Some(error),
            Self::InvalidString(error) => Some(error),
            #[cfg(feature = "json")]
            Self::InvalidJson { error, .. } => Some(error),
            Self::Source(error) => Some(error),
            Self::Scrape(error) => Some(error),
            _ => None,
        }
    }
}
