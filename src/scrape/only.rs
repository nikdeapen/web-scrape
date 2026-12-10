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

#[cfg(test)]
mod tests {
    use super::*;
    use scraper::Html;

    /// The html of the tests.
    const HTML: &str =
        r#"<p class="one" id="a">One</p><p class="two">Two</p><p class="two">Three</p>"#;

    /// Gets the value of the `result`, or the variant name of its error.
    fn outcome<T>(result: Result<T, ScrapeError>) -> Result<T, String> {
        result.map_err(|e| {
            format!("{e:?}")
                .chars()
                .take_while(|c| c.is_alphanumeric())
                .collect()
        })
    }

    #[test]
    fn only_text() {
        let test_cases: &[(&str, Result<&str, &str>)] = &[
            ("#a", Ok("One")),
            (".two", Err("ExpectedOneGotMultiple")),
            (".none", Err("ExpectedOneGotNone")),
            ("[", Err("InvalidSelection")),
        ];

        let html: Html = Html::parse_fragment(HTML);
        for (selection, expected) in test_cases {
            let scraper: WebScraper = WebScraper::from(html.root_element());
            let result: Result<String, String> = outcome(scraper.only_text(selection));
            let expected: Result<String, String> =
                expected.map(str::to_string).map_err(str::to_string);
            assert_eq!(result, expected, "selection={selection}");
        }
    }

    #[test]
    fn only_att() {
        let test_cases: &[(&str, &str, Result<&str, &str>)] = &[
            ("#a", "class", Ok("one")),
            ("#a", "href", Err("MissingAttribute")),
            (".none", "class", Err("ExpectedOneGotNone")),
        ];

        let html: Html = Html::parse_fragment(HTML);
        for (selection, att, expected) in test_cases {
            let scraper: WebScraper = WebScraper::from(html.root_element());
            let result: Result<String, String> = outcome(scraper.only_att(selection, att));
            let expected: Result<String, String> =
                expected.map(str::to_string).map_err(str::to_string);
            assert_eq!(result, expected, "selection={selection} att={att}");
        }
    }

    #[test]
    fn only() {
        let html: Html = Html::parse_fragment(HTML);
        let scraper: WebScraper = WebScraper::from(html.root_element());
        assert_eq!(
            scraper.only_html("#a").unwrap(),
            r#"<p class="one" id="a">One</p>"#
        );

        let suffix: String = "!".to_string();
        let result: String = scraper
            .only("#a", move |s| Ok([s.text(), suffix].concat()))
            .unwrap();
        assert_eq!(result, "One!");
    }
}
