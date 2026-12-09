use crate::scrape::ScrapeError;
use crate::scrape::ScrapeError::{InvalidSelection, MissingAttribute};
use scraper::{ElementRef, Selector};

/// Responsible for scraping data from html elements.
#[derive(Copy, Clone, Debug)]
pub struct WebScraper<'a> {
    pub(super) element: ElementRef<'a>,
}

impl<'a> From<ElementRef<'a>> for WebScraper<'a> {
    fn from(element: ElementRef<'a>) -> Self {
        Self { element }
    }
}

impl<'a> WebScraper<'a> {
    //! Properties

    /// Gets the element.
    #[must_use]
    pub fn element(self) -> ElementRef<'a> {
        self.element
    }

    /// Gets the text of the element.
    #[must_use]
    pub fn text(self) -> String {
        self.element.text().collect()
    }

    /// Gets the html of the element.
    #[must_use]
    pub fn html(self) -> String {
        self.element.html()
    }
}

impl<'a> WebScraper<'a> {
    //! Utils

    /// Creates the [Selector] for the `selection`.
    pub(super) fn selector(selection: &str) -> Result<Selector, ScrapeError> {
        Selector::parse(selection).map_err(|e| InvalidSelection {
            selection: selection.to_string(),
            message: e.to_string(),
        })
    }

    /// Gets the `att` value of the element selected by the `selection`.
    pub(super) fn att(self, selection: &str, att: &str) -> Result<String, ScrapeError> {
        if let Some(value) = self.element.attr(att) {
            Ok(value.to_string())
        } else {
            Err(MissingAttribute {
                selection: selection.to_string(),
                att: att.to_string(),
            })
        }
    }
}
