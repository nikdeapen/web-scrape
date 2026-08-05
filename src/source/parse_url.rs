use crate::source::WebSource;
use crate::Error;
use web_url::WebUrl;

impl WebSource {
    //! Parse Url

    /// Parses the `url`.
    pub fn parse_url(url: &str) -> Result<WebUrl, Error> {
        url.parse::<WebUrl>().map_err(|e| Error::InvalidUrl {
            url: url.to_string(),
            error_message: e.to_string(),
        })
    }
}
