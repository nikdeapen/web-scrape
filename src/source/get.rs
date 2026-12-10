use crate::Error;
use crate::source::WebSource;
use web_url::WebUrl;

impl WebSource {
    //! Get

    /// Gets the text content from the `url`.
    ///
    /// Note: The content must be UTF-8, otherwise this returns [Error::InvalidString]. We could
    /// improve this by honouring the 'Content-Type' charset or falling back to a lossy conversion.
    pub fn get(&self, url: &WebUrl) -> Result<String, Error> {
        Ok(String::from_utf8(self.get_data(url)?)?)
    }

    /// Parses the `url` and gets the text content.
    pub fn get_str(&self, url: &str) -> Result<String, Error> {
        self.get(&Self::parse_url(url)?)
    }

    /// Gets the data content from the `url`.
    ///
    /// # Note
    /// - A `204` response yields no data & is not cached.
    /// - A failed cache write is ignored, since the data was downloaded.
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
    pub fn get_data_str(&self, url: &str) -> Result<Vec<u8>, Error> {
        self.get_data(&Self::parse_url(url)?)
    }
}
