use crate::scrape::ScrapeError::ExpectedOptionalGotMultiple;
use crate::scrape::{ScrapeError, WebScraper};
use scraper::Selector;
use scraper::element_ref::Select;

impl<'a> WebScraper<'a> {
    //! Optional

    /// Scrapes the optional instance of the `selection`.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - [ScrapeError::ExpectedOptionalGotMultiple] if more than one element is selected.
    /// - The error of the `scrape` fn.
    pub fn optional<T, F>(self, selection: &str, scrape: F) -> Result<Option<T>, ScrapeError>
    where
        F: FnOnce(WebScraper) -> Result<T, ScrapeError>,
    {
        let selector: Selector = Self::selector(selection)?;
        let mut select: Select = self.element.select(&selector);
        if let Some(first) = select.next() {
            let first: T = scrape(first.into())?;
            if select.next().is_some() {
                Err(ExpectedOptionalGotMultiple {
                    selection: selection.to_string(),
                })
            } else {
                Ok(Some(first))
            }
        } else {
            Ok(None)
        }
    }

    /// Scrapes the optional instance of the `selection` attribute.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - [ScrapeError::ExpectedOptionalGotMultiple] if more than one element is selected.
    /// - [ScrapeError::MissingAttribute] if a selected element does not have the `att`.
    pub fn optional_att(self, selection: &str, att: &str) -> Result<Option<String>, ScrapeError> {
        self.optional(selection, |s| s.att(selection, att))
    }

    /// Scrapes the optional instance of the `selection` text.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - [ScrapeError::ExpectedOptionalGotMultiple] if more than one element is selected.
    pub fn optional_text(self, selection: &str) -> Result<Option<String>, ScrapeError> {
        self.optional(selection, |s| Ok(s.text()))
    }

    /// Scrapes the optional instance of the `selection` html.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - [ScrapeError::ExpectedOptionalGotMultiple] if more than one element is selected.
    pub fn optional_html(self, selection: &str) -> Result<Option<String>, ScrapeError> {
        self.optional(selection, |s| Ok(s.html()))
    }
}
