use crate::Error;
use crate::source::WebSource;
use http::StatusCode;
use http::header::{Entry, HeaderMap, SET_COOKIE};
use reqwest::blocking::{Request, Response};
use web_url::{Scheme, WebUrl};

impl WebSource {
    //! Download

    /// Downloads the data from the `url`.
    ///
    /// Returns `Ok(None)` if the response had no content. (`204`)
    pub(super) fn download(&self, url: &WebUrl) -> Result<Option<Vec<u8>>, Error> {
        let response: Response = self.client()?.execute(self.create_request(url)?)?;
        match response.status() {
            StatusCode::OK => {
                let content: Vec<u8> = response.bytes()?.to_vec();
                Ok(Some(content))
            }
            StatusCode::NO_CONTENT => Ok(None),
            status => Err(Error::InvalidResponseStatus {
                url: url.clone(),
                status,
                headers: Box::new(self.error_headers(response.headers())),
            }),
        }
    }

    /// Gets the response `headers` for an error, with the `Set-Cookie` values marked as sensitive.
    fn error_headers(&self, headers: &HeaderMap) -> HeaderMap {
        let mut headers: HeaderMap = headers.clone();
        if let Entry::Occupied(mut cookies) = headers.entry(SET_COOKIE) {
            cookies
                .iter_mut()
                .for_each(|cookie| cookie.set_sensitive(true));
        }
        headers
    }

    /// Creates the `GET` request for the `url`, without its fragment.
    fn create_request(&self, url: &WebUrl) -> Result<Request, Error> {
        if url.scheme() != Scheme::HTTP && url.scheme() != Scheme::HTTPS {
            return Err(Error::UnsupportedScheme(url.clone()));
        }
        let mut url: WebUrl = url.clone();
        url.set_fragment(None);
        let request: Request = self
            .client()?
            .get(url.as_str())
            .headers(self.headers.clone())
            .build()?;
        Ok(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_request() {
        let test_cases: &[(&str, Option<&str>)] = &[
            ("https://example.com/a", Some("https://example.com/a")),
            ("http://example.com/a?b#c", Some("http://example.com/a?b")),
            ("ftp://example.com/a", None),
        ];

        let source: WebSource = WebSource::default().with_header("x-a", "1").unwrap();
        for (url, expected) in test_cases {
            let web_url: WebUrl = url.parse().unwrap();
            let result: Result<Request, Error> = source.create_request(&web_url);
            match (result, expected) {
                (Ok(request), Some(expected)) => {
                    assert_eq!(request.url().as_str(), *expected, "url={url}");
                    assert_eq!(request.headers()["x-a"], "1", "url={url}");
                }
                (Err(Error::UnsupportedScheme(_)), None) => {}
                (result, _) => panic!("url={url} result={result:?}"),
            }
        }
    }
}
