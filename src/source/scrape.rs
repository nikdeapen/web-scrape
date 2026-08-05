use crate::scrape::{ScrapeError, WebScraper};
use crate::source::WebSource;
use crate::Error;
use scraper::Html;
use web_url::WebUrl;

impl WebSource {
    //! Scrape

    /// Scrapes the content from the `url` with the `scrape` function.
    pub fn scrape<F, T>(&self, url: &WebUrl, scrape: F) -> Result<T, Error>
    where
        F: Fn(WebScraper) -> Result<T, ScrapeError>,
    {
        let content: String = self.get(url)?;
        let document: Html = Html::parse_document(content.as_str());
        let scraper: WebScraper = WebScraper::from(document.root_element());
        Ok(scrape(scraper)?)
    }

    /// Parses the `url` and scrapes the content with the `scrape` function.
    pub fn scrape_str<F, T>(&self, url: &str, scrape: F) -> Result<T, Error>
    where
        F: Fn(WebScraper) -> Result<T, ScrapeError>,
    {
        self.scrape(&Self::parse_url(url)?, scrape)
    }
}
