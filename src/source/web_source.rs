use crate::Error;
use crate::cache::WebCache;
use file_storage::FolderPath;
use http::header::{HeaderMap, HeaderName, HeaderValue};
use http::header::{InvalidHeaderName, InvalidHeaderValue};
use reqwest::blocking::Client;

/// Responsible for sourcing data from the web.
#[derive(Clone, Debug, Default)]
pub struct WebSource {
    pub(super) client: Client,
    pub(super) headers: HeaderMap,
    pub(super) cache: WebCache,
}

impl WebSource {
    //! Headers

    /// Gets the headers sent with each request.
    #[must_use]
    pub fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    /// Gets the mutable headers sent with each request.
    pub fn headers_mut(&mut self) -> &mut HeaderMap {
        &mut self.headers
    }

    /// Sets the header with the `name` and `value`.
    pub fn set_header(&mut self, name: &str, value: &str) -> Result<(), Error> {
        let header_name: HeaderName =
            name.parse()
                .map_err(|e: InvalidHeaderName| Error::InvalidHeader {
                    name: name.to_string(),
                    error_message: e.to_string(),
                })?;
        let header_value: HeaderValue =
            value
                .parse()
                .map_err(|e: InvalidHeaderValue| Error::InvalidHeader {
                    name: name.to_string(),
                    error_message: e.to_string(),
                })?;
        self.headers.insert(header_name, header_value);
        Ok(())
    }

    /// Sets the header with the `name` and `value`.
    pub fn with_header(mut self, name: &str, value: &str) -> Result<Self, Error> {
        self.set_header(name, value)?;
        Ok(self)
    }

    /// Sets the 'User Agent' header `value`.
    pub fn set_user_agent(&mut self, user_agent: &str) -> Result<(), Error> {
        self.set_header("user-agent", user_agent)
    }

    /// Sets the 'User Agent' header `value`.
    pub fn with_user_agent(mut self, user_agent: &str) -> Result<Self, Error> {
        self.set_user_agent(user_agent)?;
        Ok(self)
    }
}

impl WebSource {
    //! Cache

    /// Gets the web cache.
    #[must_use]
    pub fn cache(&self) -> &WebCache {
        &self.cache
    }

    /// Sets the web `cache`.
    pub fn set_cache(&mut self, cache: WebCache) {
        self.cache = cache;
    }

    /// Sets the web `cache`.
    #[must_use]
    pub fn with_cache(mut self, cache: WebCache) -> Self {
        self.set_cache(cache);
        self
    }
}

impl WebSource {
    //! Local Cache

    /// Gets the local cache folder.
    #[must_use]
    pub fn local_cache(&self) -> Option<&FolderPath> {
        self.cache.local()
    }

    /// Sets the `local` cache folder.
    pub fn set_local_cache<F>(&mut self, local: F)
    where
        F: Into<Option<FolderPath>>,
    {
        self.cache.set_local(local);
    }

    /// Sets the `local` cache folder.
    pub fn with_local_cache<F>(mut self, local: F) -> Self
    where
        F: Into<Option<FolderPath>>,
    {
        self.set_local_cache(local);
        self
    }
}

impl WebSource {
    //! Remote Cache

    /// Gets the remote cache folder.
    #[must_use]
    pub fn remote_cache(&self) -> Option<&FolderPath> {
        self.cache.remote()
    }

    /// Sets the `remote` cache folder.
    pub fn set_remote_cache<F>(&mut self, remote: F)
    where
        F: Into<Option<FolderPath>>,
    {
        self.cache.set_remote(remote);
    }

    /// Sets the `remote` cache folder.
    pub fn with_remote_cache<F>(mut self, remote: F) -> Self
    where
        F: Into<Option<FolderPath>>,
    {
        self.set_remote_cache(remote);
        self
    }
}
