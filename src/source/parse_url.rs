use crate::Error;
use crate::source::WebSource;
use web_url::WebUrl;

impl WebSource {
    //! Parse Url

    /// Parses the `url`.
    pub(super) fn parse_url(&self, url: &str) -> Result<WebUrl, Error> {
        WebUrl::try_from(url.to_string()).map_err(Error::InvalidUrl)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_url() {
        let source: WebSource = WebSource::default();

        let url: WebUrl = source.parse_url("HTTPS://Example.com").unwrap();
        assert_eq!(url.as_str(), "https://example.com/");

        let error: Error = source
            .parse_url("https://user:secret@example.com/")
            .unwrap_err();
        let display: String = error.to_string();
        let debug: String = format!("{error:?}");
        assert!(!display.contains("secret"), "display={display}");
        assert!(!debug.contains("secret"), "debug={debug}");
    }
}
