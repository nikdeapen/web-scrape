use crate::scrape::{ScrapeError, WebScraper};
use scraper::Selector;

impl<'a> WebScraper<'a> {
    //! All

    /// Scrapes all the instances of the `selection`.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - The error of the `scrape` fn.
    pub fn all<T, F>(self, selection: &str, mut scrape: F) -> Result<Vec<T>, ScrapeError>
    where
        F: FnMut(WebScraper) -> Result<T, ScrapeError>,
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
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - [ScrapeError::MissingAttribute] if a selected element does not have the `att`.
    pub fn all_att(self, selection: &str, att: &str) -> Result<Vec<String>, ScrapeError> {
        self.all(selection, |s| s.att(selection, att))
    }

    /// Scrapes all the text from the `selection`.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    pub fn all_text(self, selection: &str) -> Result<Vec<String>, ScrapeError> {
        self.all(selection, |s| Ok(s.text()))
    }

    /// Scrapes all the html from the `selection`.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    pub fn all_html(self, selection: &str) -> Result<Vec<String>, ScrapeError> {
        self.all(selection, |s| Ok(s.html()))
    }

    /// Scrapes all the successful instances of the `selection`.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - The error of the `scrape` fn.
    pub fn all_flat<T, F>(self, selection: &str, mut scrape: F) -> Result<Vec<T>, ScrapeError>
    where
        F: FnMut(WebScraper) -> Result<Option<T>, ScrapeError>,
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
