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

#[cfg(test)]
mod tests {
    use super::*;
    use scraper::Html;

    /// The html of the tests.
    const HTML: &str =
        r#"<p class="one" id="a">One</p><p class="two">Two</p><p class="two">Three</p>"#;

    /// A selection, an attribute, & the expected value or the variant name of the error.
    type AttCase = (
        &'static str,
        &'static str,
        Result<Option<&'static str>, &'static str>,
    );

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
    fn optional_text() {
        let test_cases: &[(&str, Result<Option<&str>, &str>)] = &[
            ("#a", Ok(Some("One"))),
            (".none", Ok(None)),
            (".two", Err("ExpectedOptionalGotMultiple")),
            ("[", Err("InvalidSelection")),
        ];

        let html: Html = Html::parse_fragment(HTML);
        for (selection, expected) in test_cases {
            let scraper: WebScraper = WebScraper::from(html.root_element());
            let result: Result<Option<String>, String> = outcome(scraper.optional_text(selection));
            let expected: Result<Option<String>, String> = expected
                .map(|text| text.map(str::to_string))
                .map_err(str::to_string);
            assert_eq!(result, expected, "selection={selection}");
        }
    }

    #[test]
    fn optional_att() {
        let test_cases: &[AttCase] = &[
            ("#a", "id", Ok(Some("a"))),
            (".none", "id", Ok(None)),
            ("#a", "href", Err("MissingAttribute")),
        ];

        let html: Html = Html::parse_fragment(HTML);
        for (selection, att, expected) in test_cases {
            let scraper: WebScraper = WebScraper::from(html.root_element());
            let result: Result<Option<String>, String> =
                outcome(scraper.optional_att(selection, att));
            let expected: Result<Option<String>, String> = expected
                .map(|text| text.map(str::to_string))
                .map_err(str::to_string);
            assert_eq!(result, expected, "selection={selection} att={att}");
        }
    }

    #[test]
    fn optional() {
        let html: Html = Html::parse_fragment(HTML);
        let scraper: WebScraper = WebScraper::from(html.root_element());
        let expected: Option<String> = Some(r#"<p class="one" id="a">One</p>"#.to_string());
        assert_eq!(scraper.optional_html("#a").unwrap(), expected);

        let suffix: String = "!".to_string();
        let result: Option<String> = scraper
            .optional("#a", move |s| Ok([s.text(), suffix].concat()))
            .unwrap();
        assert_eq!(result.as_deref(), Some("One!"));
    }
}
