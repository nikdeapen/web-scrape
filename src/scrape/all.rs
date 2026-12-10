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

#[cfg(test)]
mod tests {
    use super::*;
    use scraper::Html;

    /// The html of the tests.
    const HTML: &str =
        r#"<p class="one" id="a">One</p><p class="two">Two</p><p class="two">Three</p>"#;

    /// A selection, an attribute, & the expected values or the variant name of the error.
    type AttCase = (
        &'static str,
        &'static str,
        Result<&'static [&'static str], &'static str>,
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
    fn all_text() {
        let test_cases: &[(&str, Result<&[&str], &str>)] = &[
            ("p", Ok(&["One", "Two", "Three"])),
            (".two", Ok(&["Two", "Three"])),
            (".none", Ok(&[])),
            ("[", Err("InvalidSelection")),
        ];

        let html: Html = Html::parse_fragment(HTML);
        for (selection, expected) in test_cases {
            let scraper: WebScraper = WebScraper::from(html.root_element());
            let result: Result<Vec<String>, String> = outcome(scraper.all_text(selection));
            let expected: Result<Vec<String>, String> = expected
                .map(|texts| texts.iter().map(|text| text.to_string()).collect())
                .map_err(str::to_string);
            assert_eq!(result, expected, "selection={selection}");
        }
    }

    #[test]
    fn all_att() {
        let test_cases: &[AttCase] = &[
            ("p", "class", Ok(&["one", "two", "two"])),
            ("p", "id", Err("MissingAttribute")),
        ];

        let html: Html = Html::parse_fragment(HTML);
        for (selection, att, expected) in test_cases {
            let scraper: WebScraper = WebScraper::from(html.root_element());
            let result: Result<Vec<String>, String> = outcome(scraper.all_att(selection, att));
            let expected: Result<Vec<String>, String> = expected
                .map(|texts| texts.iter().map(|text| text.to_string()).collect())
                .map_err(str::to_string);
            assert_eq!(result, expected, "selection={selection} att={att}");
        }
    }

    #[test]
    fn all() {
        let html: Html = Html::parse_fragment(HTML);
        let scraper: WebScraper = WebScraper::from(html.root_element());
        assert_eq!(scraper.all_html(".two").unwrap().len(), 2);

        let mut count: usize = 0;
        let texts: Vec<String> = scraper
            .all("p", |s| {
                count += 1;
                Ok(s.text())
            })
            .unwrap();
        assert_eq!(texts, ["One", "Two", "Three"]);
        assert_eq!(count, 3);

        let ids: Vec<String> = scraper
            .all_flat("p", |s| Ok(s.element().attr("id").map(str::to_string)))
            .unwrap();
        assert_eq!(ids, ["a"]);
    }
}
