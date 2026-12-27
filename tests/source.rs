//! Tests the sourcing of data from a local HTTP server, through the cache.

use std::io::Cursor;
use std::sync::{Arc, Mutex, MutexGuard};
use tiny_http::{Header, Request, Response, Server};
use web_scrape::Error;
use web_scrape::cache::WebCache;
use web_scrape::file_storage::FolderPath;
use web_scrape::http::StatusCode;
use web_scrape::reqwest::blocking::Client;
use web_scrape::reqwest::redirect::Policy;
use web_scrape::source::WebSource;
use web_scrape::web_url::WebUrl;

/// The body of the `/gzip` route, which is `hello gzip` compressed with gzip.
const GZIP_BODY: &[u8] = &[
    0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0xff, 0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x57,
    0x48, 0xaf, 0xca, 0x2c, 0x00, 0x00, 0x19, 0x6a, 0xd2, 0xdf, 0x0a, 0x00, 0x00, 0x00,
];

/// The html of the `/html` route.
const HTML_BODY: &str =
    r#"<html><body><h1>Title</h1><a href="/a">A</a><a href="/b">B</a></body></html>"#;

/// A request the test server received, as its path & its headers.
#[derive(Clone, Debug)]
struct Received {
    path: String,
    headers: Vec<(String, String)>,
}

/// A test server on a free local port. It answers each request by the routes of `respond`.
struct TestServer {
    base: String,
    received: Arc<Mutex<Vec<Received>>>,
}

impl TestServer {
    /// Starts a test server on a thread, which runs until the test process ends.
    fn start() -> Self {
        let server: Server = Server::http("127.0.0.1:0").unwrap();
        let base: String = format!("http://{}", server.server_addr().to_ip().unwrap());
        let received: Arc<Mutex<Vec<Received>>> = Arc::default();
        let log: Arc<Mutex<Vec<Received>>> = received.clone();
        std::thread::spawn(move || {
            for request in server.incoming_requests() {
                log.lock().unwrap().push(Self::received(&request));
                let response: Response<Cursor<Vec<u8>>> = Self::respond(request.url());
                let _ = request.respond(response);
            }
        });
        Self { base, received }
    }

    /// Gets the [Received] request of the `request`.
    fn received(request: &Request) -> Received {
        let headers: Vec<(String, String)> = request
            .headers()
            .iter()
            .map(|h| (h.field.as_str().to_string(), h.value.as_str().to_string()))
            .collect();
        Received {
            path: request.url().to_string(),
            headers,
        }
    }

    /// Creates the response of the route with the `path`.
    fn respond(path: &str) -> Response<Cursor<Vec<u8>>> {
        match path {
            "/text" => Response::from_string("hello"),
            "/html" => Response::from_string(HTML_BODY),
            "/bytes" => Response::from_data(vec![0xff, 0xfe]),
            "/empty" => Response::from_data(Vec::default()).with_status_code(204),
            "/redirect" => Response::from_data(Vec::default())
                .with_status_code(302)
                .with_header(Self::header("Location", "/text")),
            "/gzip" => Response::from_data(GZIP_BODY.to_vec())
                .with_header(Self::header("Content-Encoding", "gzip")),
            "/busy" => Response::from_string("busy")
                .with_status_code(429)
                .with_header(Self::header("Retry-After", "30"))
                .with_header(Self::header("Set-Cookie", "a=secret-1"))
                .with_header(Self::header("Set-Cookie", "b=secret-2")),
            _ => Response::from_string("not found").with_status_code(404),
        }
    }

    /// Creates the header with the `name` & `value`.
    fn header(name: &str, value: &str) -> Header {
        Header::from_bytes(name.as_bytes(), value.as_bytes()).unwrap()
    }

    /// Gets the URL of the `path` on the server.
    fn url(&self, path: &str) -> WebUrl {
        format!("{}{}", self.base, path).parse().unwrap()
    }

    /// Gets the requests the server received for the `path`.
    fn requests(&self, path: &str) -> Vec<Received> {
        let received: MutexGuard<Vec<Received>> = self.received.lock().unwrap();
        received
            .iter()
            .filter(|r| r.path == path)
            .cloned()
            .collect()
    }
}

/// Creates a source with a new local cache in a temp folder.
fn cached_source() -> (WebSource, FolderPath) {
    let local: FolderPath = FolderPath::temp().unwrap();
    let source: WebSource = WebSource::default().with_local_cache(local.clone());
    (source, local)
}

/// Removes the temp `folder` & everything in it.
fn remove(folder: &FolderPath) {
    let _ = std::fs::remove_dir_all(folder.as_str());
}

#[test]
fn get() {
    let server: TestServer = TestServer::start();
    let source: WebSource = WebSource::default();

    assert_eq!(source.get(&server.url("/text")).unwrap(), "hello");
    assert_eq!(
        source.get_str(server.url("/text").as_str()).unwrap(),
        "hello"
    );
    assert_eq!(
        source.get_data(&server.url("/bytes")).unwrap(),
        [0xff, 0xfe]
    );
}

#[test]
fn get_errors() {
    let server: TestServer = TestServer::start();
    let source: WebSource = WebSource::default();

    let error: Error = source.get(&server.url("/missing")).unwrap_err();
    assert!(
        matches!(&error, Error::InvalidResponseStatus { url, status, .. }
            if *status == StatusCode::NOT_FOUND && url.path().as_str() == "/missing"),
        "error={error:?}"
    );

    let error: Error = source.get(&server.url("/bytes")).unwrap_err();
    assert!(matches!(error, Error::InvalidString(_)), "error={error:?}");

    let error: Error = source.get_str("ftp://example.com/").unwrap_err();
    assert!(
        matches!(error, Error::UnsupportedScheme(_)),
        "error={error:?}"
    );

    let error: Error = source
        .get_str("https://user:secret@example.com/")
        .unwrap_err();
    assert!(matches!(error, Error::InvalidUrl(_)), "error={error:?}");
    assert!(
        !format!("{error} {error:?}").contains("secret"),
        "error={error:?}"
    );
}

#[test]
fn get_error_headers() {
    let server: TestServer = TestServer::start();
    let source: WebSource = WebSource::default();

    let error: Error = source.get(&server.url("/busy")).unwrap_err();
    let debug: String = format!("{error:?}");
    let Error::InvalidResponseStatus {
        status, headers, ..
    } = error
    else {
        panic!("error={debug}");
    };
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(headers["retry-after"], "30");
    assert_eq!(headers.get_all("set-cookie").iter().count(), 2);
    assert!(!debug.contains("secret"), "error={debug}");
}

#[test]
fn get_no_content() {
    let server: TestServer = TestServer::start();
    let (source, local): (WebSource, FolderPath) = cached_source();

    assert!(source.get_data(&server.url("/empty")).unwrap().is_empty());
    assert!(source.get_data(&server.url("/empty")).unwrap().is_empty());
    assert_eq!(
        server.requests("/empty").len(),
        2,
        "a 204 response is not cached"
    );

    remove(&local);
}

#[test]
fn get_gzip() {
    let server: TestServer = TestServer::start();
    let source: WebSource = WebSource::default();

    assert_eq!(source.get(&server.url("/gzip")).unwrap(), "hello gzip");
    let request: Received = server.requests("/gzip").remove(0);
    let accept: Option<&(String, String)> = request
        .headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("accept-encoding"));
    assert!(
        accept.is_some_and(|(_, value)| value.contains("gzip")),
        "request={request:?}"
    );
}

#[test]
fn get_redirect() {
    let server: TestServer = TestServer::start();

    let source: WebSource = WebSource::default();
    assert_eq!(source.get(&server.url("/redirect")).unwrap(), "hello");

    let client: Client = Client::builder().redirect(Policy::none()).build().unwrap();
    let source: WebSource = WebSource::default().with_client(client);
    let error: Error = source.get(&server.url("/redirect")).unwrap_err();
    assert!(
        matches!(&error, Error::InvalidResponseStatus { status, .. } if *status == StatusCode::FOUND),
        "error={error:?}"
    );
}

#[test]
fn headers() {
    let server: TestServer = TestServer::start();
    let source: WebSource = WebSource::default()
        .with_user_agent("test-agent")
        .unwrap()
        .with_header("x-test", "value")
        .unwrap();

    source.get(&server.url("/text")).unwrap();
    let request: Received = server.requests("/text").remove(0);
    for (name, value) in [("user-agent", "test-agent"), ("x-test", "value")] {
        let found: bool = request
            .headers
            .iter()
            .any(|(n, v)| n.eq_ignore_ascii_case(name) && v == value);
        assert!(found, "name={name} request={request:?}");
    }
}

#[test]
fn cache() {
    let server: TestServer = TestServer::start();
    let (source, local): (WebSource, FolderPath) = cached_source();

    assert_eq!(source.get(&server.url("/text")).unwrap(), "hello");
    assert_eq!(source.get(&server.url("/text")).unwrap(), "hello");
    assert_eq!(source.get(&server.url("/text#a")).unwrap(), "hello");
    assert_eq!(
        server.requests("/text").len(),
        1,
        "the cache & fragments share one download"
    );

    let cache: WebCache = WebCache::default().with_local(local.clone());
    let cached: Option<Vec<u8>> = cache.read(&server.url("/text#b")).unwrap();
    assert_eq!(cached.as_deref(), Some(b"hello".as_slice()));

    remove(&local);
}

#[test]
fn cache_write_failure() {
    let server: TestServer = TestServer::start();
    let file: FolderPath = FolderPath::temp().unwrap();
    std::fs::write(file.as_str().trim_end_matches('/'), b"not a folder").unwrap();
    let source: WebSource = WebSource::default().with_local_cache(file.clone());

    assert_eq!(source.get(&server.url("/text")).unwrap(), "hello");
    assert_eq!(source.get(&server.url("/text")).unwrap(), "hello");
    assert_eq!(
        server.requests("/text").len(),
        2,
        "the failed cache write is ignored"
    );

    let _ = std::fs::remove_file(file.as_str().trim_end_matches('/'));
}

#[test]
fn remote_cache() {
    let server: TestServer = TestServer::start();
    let local: FolderPath = FolderPath::temp().unwrap();
    let remote: FolderPath = FolderPath::temp().unwrap();
    let url: WebUrl = server.url("/text");
    WebCache::default()
        .with_remote(remote.clone())
        .write(&url, b"remote")
        .unwrap();

    let source: WebSource = WebSource::default()
        .with_local_cache(local.clone())
        .with_remote_cache(remote.clone());
    assert_eq!(source.get(&url).unwrap(), "remote");
    assert!(
        server.requests("/text").is_empty(),
        "the remote hit is not downloaded"
    );

    let cache: WebCache = WebCache::default().with_local(local.clone());
    let cached: Option<Vec<u8>> = cache.read(&url).unwrap();
    assert_eq!(
        cached.as_deref(),
        Some(b"remote".as_slice()),
        "the hit is written back"
    );

    remove(&local);
    remove(&remote);
}

#[test]
fn scrape() {
    let server: TestServer = TestServer::start();
    let source: WebSource = WebSource::default();
    let url: WebUrl = server.url("/html");

    let title: String = source.scrape(&url, |s| s.only_text("h1")).unwrap();
    assert_eq!(title, "Title");

    let links: Vec<String> = source.scrape(&url, |s| s.all_att("a", "href")).unwrap();
    assert_eq!(links, ["/a", "/b"]);

    let error: Error = source.scrape(&url, |s| s.only_text("a")).unwrap_err();
    assert!(matches!(error, Error::Scrape(_)), "error={error:?}");
}
