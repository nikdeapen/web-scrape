use crate::scrape::{ScrapeError, WebScraper};
use scraper::Selector;

impl<'a> WebScraper<'a> {
    //! All

    /// Scrapes all the instances of the `selection`.
    pub fn all<T, F>(self, selection: &str, scrape: F) -> Result<Vec<T>, ScrapeError>
    where
        F: Fn(WebScraper) -> Result<T, ScrapeError>,
    {
        let selector: Selector = Self::selector(selection)?;
        let mut result: Vec<T> = Vec::default();
        for element in self.element.select(&selector) {
            let scraper: WebScraper = WebScraper::from(element);
            let element: T = scrape(scraper)?;
            result.push(element)
        }
        Ok(result)
    }

    /// Scrapes all the instances of the `selection` attribute.
    pub fn all_att(self, selection: &str, att: &str) -> Result<Vec<String>, ScrapeError> {
        self.all(selection, |s| s.att(selection, att))
    }

    /// Scrapes all the text from the `selection`.
    pub fn all_text(self, selection: &str) -> Result<Vec<String>, ScrapeError> {
        self.all(selection, |s| Ok(s.text()))
    }

    /// Scrapes all the html from the `selection`.
    pub fn all_html(self, selection: &str) -> Result<Vec<String>, ScrapeError> {
        self.all(selection, |s| Ok(s.html()))
    }

    /// Scrapes all the successful instances of the `selection`.
    pub fn all_flat<T, F>(self, selection: &str, scrape: F) -> Result<Vec<T>, ScrapeError>
    where
        F: Fn(WebScraper) -> Result<Option<T>, ScrapeError>,
    {
        let selector: Selector = Self::selector(selection)?;
        let mut result: Vec<T> = Vec::default();
        for element in self.element.select(&selector) {
            let scraper: WebScraper = WebScraper::from(element);
            if let Some(element) = scrape(scraper)? {
                result.push(element)
            }
        }
        Ok(result)
    }
}
