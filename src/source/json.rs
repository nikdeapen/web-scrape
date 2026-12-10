use crate::Error;
use crate::source::WebSource;
use serde::de::DeserializeOwned;
use web_url::WebUrl;

impl WebSource {
    //! Json

    /// Gets the json content from the `url` and deserializes the value.
    ///
    /// # Errors
    /// - [Error::InvalidJson] if the content is not the json of a `T`.
    /// - The errors of [Self::get].
    pub fn get_json<T>(&self, url: &WebUrl) -> Result<T, Error>
    where
        T: DeserializeOwned,
    {
        let content: String = self.get(url)?;
        serde_json::from_str(content.as_str()).map_err(|error| Error::InvalidJson {
            url: url.clone(),
            error,
        })
    }

    /// Parses the `url`, gets the json content and deserializes the value.
    ///
    /// # Errors
    /// - [Error::InvalidUrl] if the `url` is not valid.
    /// - The errors of [Self::get_json].
    pub fn get_json_str<T>(&self, url: &str) -> Result<T, Error>
    where
        T: DeserializeOwned,
    {
        self.get_json(&self.parse_url(url)?)
    }
}
