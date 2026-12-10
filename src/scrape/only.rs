use crate::scrape::ScrapeError::{ExpectedOneGotMultiple, ExpectedOneGotNone};
use crate::scrape::{ScrapeError, WebScraper};
use scraper::Selector;
use scraper::element_ref::Select;

impl<'a> WebScraper<'a> {
    //! Only

    /// Scrapes the only instance of the `selection`.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - [ScrapeError::ExpectedOneGotNone] if no element is selected.
    /// - [ScrapeError::ExpectedOneGotMultiple] if more than one element is selected.
    /// - The error of the `scrape` fn.
    pub fn only<T, F>(self, selection: &str, scrape: F) -> Result<T, ScrapeError>
    where
        F: FnOnce(WebScraper) -> Result<T, ScrapeError>,
    {
        let selector: Selector = Self::selector(selection)?;
        let mut select: Select = self.element.select(&selector);
        if let Some(first) = select.next() {
            let first: T = scrape(first.into())?;
            if select.next().is_some() {
                Err(ExpectedOneGotMultiple {
                    selection: selection.to_string(),
                })
            } else {
                Ok(first)
            }
        } else {
            Err(ExpectedOneGotNone {
                selection: selection.to_string(),
            })
        }
    }

    /// Scrapes the only instance of the `selection` attribute.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - [ScrapeError::ExpectedOneGotNone] if no element is selected.
    /// - [ScrapeError::ExpectedOneGotMultiple] if more than one element is selected.
    /// - [ScrapeError::MissingAttribute] if a selected element does not have the `att`.
    pub fn only_att(self, selection: &str, att: &str) -> Result<String, ScrapeError> {
        self.only(selection, |s| s.att(selection, att))
    }

    /// Scrapes the only instance of the `selection` text.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - [ScrapeError::ExpectedOneGotNone] if no element is selected.
    /// - [ScrapeError::ExpectedOneGotMultiple] if more than one element is selected.
    pub fn only_text(self, selection: &str) -> Result<String, ScrapeError> {
        self.only(selection, |s| Ok(s.text()))
    }

    /// Scrapes the only instance of the `selection` html.
    ///
    /// # Errors
    /// - [ScrapeError::InvalidSelection] if the `selection` is not valid.
    /// - [ScrapeError::ExpectedOneGotNone] if no element is selected.
    /// - [ScrapeError::ExpectedOneGotMultiple] if more than one element is selected.
    pub fn only_html(self, selection: &str) -> Result<String, ScrapeError> {
        self.only(selection, |s| Ok(s.html()))
    }
}
