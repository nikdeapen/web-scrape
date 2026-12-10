use crate::Error;
use crate::scrape::{ScrapeError, WebScraper};
use crate::source::WebSource;
use scraper::Html;
use web_url::WebUrl;

impl WebSource {
    //! Scrape

    /// Scrapes the content from the `url` with the `scrape` function.
    ///
    /// # Errors
    /// - [Error::Scrape] if the `scrape` fn fails.
    /// - The errors of [Self::get].
    pub fn scrape<F, T>(&self, url: &WebUrl, scrape: F) -> Result<T, Error>
    where
        F: FnOnce(WebScraper) -> Result<T, ScrapeError>,
    {
        let content: String = self.get(url)?;
        let document: Html = Html::parse_document(content.as_str());
        let scraper: WebScraper = WebScraper::from(document.root_element());
        Ok(scrape(scraper)?)
    }

    /// Parses the `url` and scrapes the content with the `scrape` function.
    ///
    /// # Errors
    /// - [Error::InvalidUrl] if the `url` is not valid.
    /// - The errors of [Self::scrape].
    pub fn scrape_str<F, T>(&self, url: &str, scrape: F) -> Result<T, Error>
    where
        F: FnOnce(WebScraper) -> Result<T, ScrapeError>,
    {
        self.scrape(&self.parse_url(url)?, scrape)
    }
}
