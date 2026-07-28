use crate::scrape::ScrapeError::{ExpectedOneGotMultiple, ExpectedOneGotNone, MissingAttribute};
use crate::scrape::{ScrapeError, WebScraper};
use scraper::element_ref::Select;
use scraper::Selector;

impl<'a> WebScraper<'a> {
    //! Only

    /// Scrapes the only instance of the `selection`.
    pub fn only<T, F>(self, selection: &str, scrape: F) -> Result<T, ScrapeError>
    where
        F: Fn(WebScraper) -> Result<T, ScrapeError>,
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
    pub fn only_att(self, selection: &str, att: &str) -> Result<String, ScrapeError> {
        self.only(selection, |s| {
            if let Some(value) = s.element().attr(att) {
                Ok(value.to_string())
            } else {
                Err(MissingAttribute {
                    selection: selection.to_string(),
                    att: att.to_string(),
                })
            }
        })
    }

    /// Scrapes the only instance of the `selection` text.
    pub fn only_text(self, selection: &str) -> Result<String, ScrapeError> {
        self.only(selection, |s| Ok(s.text()))
    }

    /// Scrapes the only instance of the `selection` html.
    pub fn only_html(self, selection: &str) -> Result<String, ScrapeError> {
        self.only(selection, |s| Ok(s.html()))
    }
}
