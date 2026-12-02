//! Which web pages may call the server. The API has no accounts, so a page
//! of any website the user visits must not be able to call it: a request a
//! browser sends for a page says where that page comes from (`Origin`),
//! and the server refuses the ones it does not know.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN,
    ACCESS_CONTROL_MAX_AGE, ACCESS_CONTROL_REQUEST_METHOD, HOST, ORIGIN, VARY,
};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use super::error::HttpError;
use super::is_of_the_api;

/// The pages that may always call the server: the desktop app's window
/// (`tauri://localhost` on macOS and Linux, `tauri.localhost` on Windows)
/// and the front end's development server.
const ALWAYS_ALLOWED: [&str; 5] = [
    "tauri://localhost",
    "http://tauri.localhost",
    "https://tauri.localhost",
    "http://localhost:1420",
    "http://127.0.0.1:1420",
];

const SEC_FETCH_SITE: &str = "sec-fetch-site";
const METHODS: HeaderValue = HeaderValue::from_static("GET, POST, DELETE");
const HEADERS: HeaderValue = HeaderValue::from_static("content-type");
/// How long a browser may remember the answer to a preflight, in seconds.
const REMEMBERED: HeaderValue = HeaderValue::from_static("600");

/// The origins whose pages may call the server, beyond the pages the
/// server serves itself.
#[derive(Debug, Clone)]
pub struct AllowedOrigins {
    origins: Arc<Vec<String>>,
}

impl AllowedOrigins {
    /// The origins that are always allowed and the ones `configured` adds,
    /// each as a browser writes it: `scheme://host[:port]`. A `/` at the
    /// end of a configured one is left out.
    pub fn new(configured: &[String]) -> Self {
        let origins = ALWAYS_ALLOWED
            .iter()
            .map(|origin| origin.to_string())
            .chain(
                configured
                    .iter()
                    .map(|origin| origin.trim().trim_end_matches('/').to_string()),
            )
            .collect();
        Self {
            origins: Arc::new(origins),
        }
    }

    /// Whether a page of `origin` may call the server it reached as
    /// `host`: one of the allowed origins, or the server's own page.
    fn allows(&self, origin: &str, host: Option<&str>) -> bool {
        self.origins.iter().any(|allowed| allowed == origin)
            || host.is_some_and(|host| same_origin(origin, host))
    }
}

/// Looks only at what is asked under `/api`, whether a route answers it or
/// not: the web UI is for any page. Lets through what no page sent (the
/// command line, an agent), what the server's own pages sent, and what a
/// page of an allowed origin sent, which is told that it may read the
/// answer. A page of another origin is refused before the route is looked
/// at; so is what a browser sends for a page of another site without
/// saying which (`Sec-Fetch-Site: cross-site` with no `Origin`: an image, a
/// script, a link). The names the server answers to are checked before
/// this (`hosts`), so a page cannot pass for the server's own by reaching
/// it under a name of its own.
pub async fn guard(
    State(allowed): State<AllowedOrigins>,
    request: Request,
    next: Next,
) -> Response {
    if !is_of_the_api(request.uri().path()) {
        return next.run(request).await;
    }
    let Some(origin) = request.headers().get(ORIGIN).cloned() else {
        return match is_cross_site(&request) {
            true => HttpError::cross_site().into_response(),
            false => next.run(request).await,
        };
    };
    let host = header(request.headers(), HOST.as_str());
    if !allowed.allows(origin.to_str().unwrap_or_default(), host.as_deref()) {
        return HttpError::origin_not_allowed(&String::from_utf8_lossy(origin.as_bytes()))
            .into_response();
    }
    let mut response = match is_preflight(&request) {
        true => preflight(),
        false => next.run(request).await,
    };
    let headers = response.headers_mut();
    headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    headers.append(VARY, HeaderValue::from_static("origin"));
    response
}

/// Whether the browser says the request is made for a page of another
/// site than the server's. What is not a browser does not say.
fn is_cross_site(request: &Request) -> bool {
    request
        .headers()
        .get(SEC_FETCH_SITE)
        .is_some_and(|site| site.as_bytes().eq_ignore_ascii_case(b"cross-site"))
}

/// A browser asks first, before a request that is not a plain one, whether
/// the page may send it.
fn is_preflight(request: &Request) -> bool {
    request.method() == Method::OPTIONS
        && request
            .headers()
            .contains_key(ACCESS_CONTROL_REQUEST_METHOD)
}

fn preflight() -> Response {
    (
        StatusCode::NO_CONTENT,
        [
            (ACCESS_CONTROL_ALLOW_METHODS, METHODS),
            (ACCESS_CONTROL_ALLOW_HEADERS, HEADERS),
            (ACCESS_CONTROL_MAX_AGE, REMEMBERED),
        ],
    )
        .into_response()
}

/// Whether `origin` is the server itself, as the page reached it: the
/// same host and port as the request names, whatever the scheme, since a
/// proxy in front of the server (`tailscale serve`) speaks HTTPS for it.
fn same_origin(origin: &str, host: &str) -> bool {
    origin
        .split_once("://")
        .is_some_and(|(_, authority)| authority.eq_ignore_ascii_case(host))
}

fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(String::from)
}
