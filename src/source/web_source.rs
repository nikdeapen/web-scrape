use crate::Error;
use crate::cache::WebCache;
use file_storage::FolderPath;
use http::header::{AUTHORIZATION, COOKIE, PROXY_AUTHORIZATION};
use http::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::blocking::Client;
use std::sync::OnceLock;

/// Responsible for sourcing data from the web.
///
/// # Note
/// - The default client is built at the first download, so making a source never panics.
/// - The client is blocking, so a download panics inside an async runtime.
#[derive(Clone, Debug, Default)]
pub struct WebSource {
    pub(super) client: OnceLock<Client>,
    pub(super) headers: HeaderMap,
    pub(super) cache: WebCache,
}

impl WebSource {
    //! Client

    /// Gets the client, which is built the first time if it was not set.
    pub(super) fn client(&self) -> Result<&Client, Error> {
        if let Some(client) = self.client.get() {
            return Ok(client);
        }
        let client: Client = Client::builder().build()?;
        Ok(self.client.get_or_init(|| client))
    }

    /// Sets the `client`.
    ///
    /// # Note
    /// - The client sets the timeouts, proxies, & redirect policy of the downloads.
    pub fn set_client(&mut self, client: Client) {
        self.client = OnceLock::from(client);
    }

    /// Sets the `client`.
    #[must_use]
    pub fn with_client(mut self, client: Client) -> Self {
        self.set_client(client);
        self
    }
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
    ///
    /// # Note
    /// - The `Authorization`, `Proxy-Authorization`, & `Cookie` values are marked as sensitive.
    /// - So the `Debug` output of the source does not show them.
    ///
    /// # Errors
    /// - [Error::InvalidHeader] if the `name` or `value` is not valid.
    pub fn set_header(&mut self, name: &str, value: &str) -> Result<(), Error> {
        let header_name: HeaderName =
            HeaderName::try_from(name).map_err(|error| self.header_error(name, error))?;
        let mut header_value: HeaderValue =
            HeaderValue::try_from(value).map_err(|error| self.header_error(name, error))?;
        header_value.set_sensitive(self.is_sensitive(&header_name));
        self.headers.insert(header_name, header_value);
        Ok(())
    }

    /// Sets the header with the `name` and `value`.
    ///
    /// # Errors
    /// - [Error::InvalidHeader] if the `name` or `value` is not valid.
    pub fn with_header(mut self, name: &str, value: &str) -> Result<Self, Error> {
        self.set_header(name, value)?;
        Ok(self)
    }

    /// Checks if the values of the header with the `name` are sensitive, like credentials.
    fn is_sensitive(&self, name: &HeaderName) -> bool {
        *name == AUTHORIZATION || *name == PROXY_AUTHORIZATION || *name == COOKIE
    }

    /// Creates the [Error::InvalidHeader] for the header with the `name`.
    fn header_error<E>(&self, name: &str, error: E) -> Error
    where
        E: Into<http::Error>,
    {
        Error::InvalidHeader {
            name: name.to_string(),
            error: error.into(),
        }
    }

    /// Sets the 'User-Agent' header to the `user_agent`.
    ///
    /// # Errors
    /// - [Error::InvalidHeader] if the `user_agent` is not a valid header value.
    pub fn set_user_agent(&mut self, user_agent: &str) -> Result<(), Error> {
        self.set_header("user-agent", user_agent)
    }

    /// Sets the 'User-Agent' header to the `user_agent`.
    ///
    /// # Errors
    /// - [Error::InvalidHeader] if the `user_agent` is not a valid header value.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_header() {
        let test_cases: &[(&str, bool)] = &[
            ("Authorization", true),
            ("Proxy-Authorization", true),
            ("Cookie", true),
            ("X-Custom", false),
        ];

        for (name, sensitive) in test_cases {
            let source: WebSource = WebSource::default().with_header(name, "secret").unwrap();
            let debug: String = format!("{source:?}");
            assert_eq!(!debug.contains("secret"), *sensitive, "name={name}");
        }
    }
}
