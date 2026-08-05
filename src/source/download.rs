use crate::source::WebSource;
use crate::Error;
use http::StatusCode;
use reqwest::blocking::{Request, Response};
use reqwest::{Method, Url};
use web_url::WebUrl;

impl WebSource {
    //! Download

    /// Downloads the data from the `url`.
    ///
    /// Returns `Ok(None)` if the response had no content. (`204`)
    pub(super) fn download(&self, url: &WebUrl) -> Result<Option<Vec<u8>>, Error> {
        let response: Response = self.client.execute(self.create_request(url)?)?;
        match response.status() {
            StatusCode::OK => {
                let content: Vec<u8> = response.bytes()?.to_vec();
                Ok(Some(content))
            }
            StatusCode::NO_CONTENT => Ok(None),
            status => Err(Error::InvalidResponseStatus(status)),
        }
    }

    /// Creates the `GET` request for the `url`.
    fn create_request(&self, url: &WebUrl) -> Result<Request, Error> {
        if url.scheme().as_str() != "http" && url.scheme().as_str() != "https" {
            return Err(Error::InvalidUrl {
                url: url.to_string(),
                error_message: "the scheme must be 'http' or 'https'".to_string(),
            });
        }
        // clone to strip the fragment without modifying the caller's url
        let mut url: WebUrl = url.clone();
        url.set_fragment(None);
        let mut request: Request = Request::new(
            Method::GET,
            Url::parse(url.as_str()).map_err(|e| Error::InvalidUrl {
                url: url.to_string(),
                error_message: e.to_string(),
            })?,
        );
        *request.headers_mut() = self.headers.clone();
        Ok(request)
    }
}
