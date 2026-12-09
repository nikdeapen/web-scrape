use crate::Error;
use enc::base_64::Base64Encoder;
use file_storage::FolderPath;

/// Responsible for caching data from the web.
#[derive(Clone, Debug)]
pub struct WebCache {
    pub(super) local: Option<FolderPath>,
    pub(super) remote: Option<FolderPath>,
    pub(super) encoder: Base64Encoder,
    pub(super) extension: String,
}

impl WebCache {
    //! Constants

    /// The default file extension.
    const DEFAULT_FILE_EXTENSION: &'static str = "web-cache";
}

impl WebCache {
    //! Construction

    /// Creates a new [WebCache].
    ///
    /// The `local` cache is read first.
    /// The `remote` cache is only read if the item was not found in the `local` cache.
    /// A `remote` cache hit is written back to the `local` cache.
    #[must_use]
    pub fn new(local: Option<FolderPath>, remote: Option<FolderPath>) -> Self {
        Self {
            local,
            remote,
            encoder: Base64Encoder::url_safe_encoder(),
            extension: Self::DEFAULT_FILE_EXTENSION.to_string(),
        }
    }
}

impl Default for WebCache {
    fn default() -> Self {
        Self::new(None, None)
    }
}

impl WebCache {
    //! Caches

    /// Gets the local cache folder.
    #[must_use]
    pub fn local(&self) -> Option<&FolderPath> {
        self.local.as_ref()
    }

    /// Sets the `local` cache folder.
    pub fn set_local<F>(&mut self, local: F)
    where
        F: Into<Option<FolderPath>>,
    {
        self.local = local.into();
    }

    /// Sets the `local` cache folder.
    pub fn with_local<F>(mut self, local: F) -> Self
    where
        F: Into<Option<FolderPath>>,
    {
        self.set_local(local);
        self
    }

    /// Gets the remote cache folder.
    #[must_use]
    pub fn remote(&self) -> Option<&FolderPath> {
        self.remote.as_ref()
    }

    /// Sets the `remote` cache folder.
    pub fn set_remote<F>(&mut self, remote: F)
    where
        F: Into<Option<FolderPath>>,
    {
        self.remote = remote.into();
    }

    /// Sets the `remote` cache folder.
    pub fn with_remote<F>(mut self, remote: F) -> Self
    where
        F: Into<Option<FolderPath>>,
    {
        self.set_remote(remote);
        self
    }
}

impl WebCache {
    //! Roots

    /// Gets the configured cache root folders in read order. (`local` first, then `remote`)
    pub(super) fn roots(&self) -> impl Iterator<Item = &FolderPath> {
        self.local.iter().chain(self.remote.iter())
    }
}

impl WebCache {
    //! Encoder

    /// Gets the base-64 encoder.
    #[must_use]
    pub fn encoder(&self) -> &Base64Encoder {
        &self.encoder
    }

    /// Sets the base-64 `encoder`.
    pub fn set_encoder(&mut self, encoder: Base64Encoder) {
        self.encoder = encoder;
    }

    /// Sets the base-64 `encoder`.
    #[must_use]
    pub fn with_encoder(mut self, encoder: Base64Encoder) -> Self {
        self.set_encoder(encoder);
        self
    }
}

impl WebCache {
    //! Extension

    /// Gets the cache file extension. (without the leading '.')
    #[must_use]
    pub fn extension(&self) -> &str {
        self.extension.as_str()
    }

    /// Sets the cache file `extension`. (without the leading '.')
    pub fn set_extension<S>(&mut self, extension: S) -> Result<(), Error>
    where
        S: Into<String>,
    {
        let extension: String = extension.into();
        let error_message: Option<&str> = if extension.is_empty() {
            Some("the extension cannot be empty")
        } else if extension.starts_with('.') {
            Some("the extension cannot start with a '.'")
        } else if extension.contains('/') || extension.contains('\\') {
            Some("the extension cannot contain a path separator")
        } else {
            None
        };
        if let Some(error_message) = error_message {
            return Err(Error::InvalidExtension {
                extension,
                error_message: error_message.to_string(),
            });
        }
        self.extension = extension;
        Ok(())
    }

    /// Sets the cache file `extension`. (without the leading '.')
    pub fn with_extension<S>(mut self, extension: S) -> Result<Self, Error>
    where
        S: Into<String>,
    {
        self.set_extension(extension)?;
        Ok(self)
    }
}
