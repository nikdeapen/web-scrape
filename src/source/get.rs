use crate::Error;
use crate::source::WebSource;
use web_url::WebUrl;

impl WebSource {
    //! Get

    /// Gets the text content from the `url`.
    ///
    /// # Errors
    /// - [Error::InvalidString] if the content is not UTF-8.
    /// - The errors of [Self::get_data].
    pub fn get(&self, url: &WebUrl) -> Result<String, Error> {
        Ok(String::from_utf8(self.get_data(url)?)?)
    }

    /// Parses the `url` and gets the text content.
    ///
    /// # Errors
    /// - [Error::InvalidUrl] if the `url` is not valid.
    /// - The errors of [Self::get].
    pub fn get_str(&self, url: &str) -> Result<String, Error> {
        self.get(&self.parse_url(url)?)
    }

    /// Gets the data content from the `url`.
    ///
    /// # Note
    /// - A `204` response yields no data & is not cached.
    /// - A failed cache write is ignored, since the data was downloaded.
    ///
    /// # Errors
    /// - [Error::Storage] if the cache cannot be read.
    /// - [Error::UnsupportedScheme] if the scheme of the `url` is not `http` or `https`.
    /// - [Error::Source] if the client cannot be built or the download fails.
    /// - [Error::InvalidResponseStatus] if the response status is not `200` or `204`.
    pub fn get_data(&self, url: &WebUrl) -> Result<Vec<u8>, Error> {
        if let Some(cached) = self.cache.read(url)? {
            return Ok(cached);
        }
        match self.download(url)? {
            Some(data) => {
                let _ = self.cache.write(url, data.as_slice());
                Ok(data)
            }
            None => Ok(Vec::default()),
        }
    }

    /// Parses the `url` and gets the data content.
    ///
    /// # Errors
    /// - [Error::InvalidUrl] if the `url` is not valid.
    /// - The errors of [Self::get_data].
    pub fn get_data_str(&self, url: &str) -> Result<Vec<u8>, Error> {
        self.get_data(&self.parse_url(url)?)
    }
}
