//! Tests the sourcing of json data from a local HTTP server.

#![cfg(feature = "json")]

use tiny_http::{Response, Server};
use web_scrape::Error;
use web_scrape::serde::Deserialize;
use web_scrape::source::WebSource;
use web_scrape::web_url::WebUrl;

/// The json of the `/json` route.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(crate = "web_scrape::serde")]
struct Value {
    name: String,
    count: u32,
}

/// Starts a test server on a thread, which runs until the test process ends.
///
/// # Note
/// - The `/json` route answers with the json of a [Value].
/// - Every other route answers with text that is not json.
fn start() -> String {
    let server: Server = Server::http("127.0.0.1:0").unwrap();
    let base: String = format!("http://{}", server.server_addr().to_ip().unwrap());
    std::thread::spawn(move || {
        for request in server.incoming_requests() {
            let body: &str = match request.url() {
                "/json" => r#"{"name":"web-scrape","count":2}"#,
                _ => "not json",
            };
            let _ = request.respond(Response::from_string(body));
        }
    });
    base
}

#[test]
fn get_json() {
    let base: String = start();
    let source: WebSource = WebSource::default();

    let url: WebUrl = format!("{base}/json").parse().unwrap();
    let value: Value = source.get_json(&url).unwrap();
    let expected: Value = Value {
        name: "web-scrape".to_string(),
        count: 2,
    };
    assert_eq!(value, expected);
    assert_eq!(
        source.get_json_str::<Value>(url.as_str()).unwrap(),
        expected
    );

    let url: WebUrl = format!("{base}/text").parse().unwrap();
    let error: Error = source.get_json::<Value>(&url).unwrap_err();
    assert!(
        matches!(error, Error::InvalidJson { .. }),
        "error={error:?}"
    );
}
