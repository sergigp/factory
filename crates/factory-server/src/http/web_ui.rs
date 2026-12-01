//! The web UI: the front end of `apps/desktop` as Vite builds it, served
//! from the binary at `/`. It is embedded only with the `web-ui` feature,
//! so that building the server never needs `npm`; without it `/` says how
//! to build a server that has it.

use std::borrow::Cow;

use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};

use super::error::HttpError;

/// Asked again each time: `index.html` names the build's files.
const REVALIDATED: &str = "no-cache";

/// Kept for good: Vite names each file under `assets/` after its content.
#[cfg(feature = "web-ui")]
const IMMUTABLE: &str = "public, max-age=31536000, immutable";

const TEXT: &str = "text/plain; charset=utf-8";

#[cfg(not(feature = "web-ui"))]
const HOW_TO_BUILD: &str = "\
This factory server was built without the web UI. Its API is at /api/v1.

To serve the board here, build the front end and then the server with it:

    (cd apps/desktop && npm ci && npm run build)
    cargo build --release --locked -p factory-cli --features web-ui
";

/// A file of the web UI, as the server answers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub content_type: &'static str,
    pub cache: &'static str,
    pub body: Cow<'static, [u8]>,
}

impl IntoResponse for Page {
    fn into_response(self) -> Response {
        (
            [
                (CONTENT_TYPE, self.content_type),
                (CACHE_CONTROL, self.cache),
            ],
            self.body.into_owned(),
        )
            .into_response()
    }
}

/// What the web UI has at `path`: the file of that name, or else the
/// front end's page, which draws every screen. A file that is missing is
/// not found, and a file is what has an extension or is under `assets/`:
/// a page in the place of a script or an icon helps nobody.
#[cfg(feature = "web-ui")]
pub fn page(path: &str) -> Result<Page, HttpError> {
    let name = path.trim_start_matches('/');
    match FrontEnd::get(name) {
        Some(file) if !name.is_empty() => Ok(Page {
            content_type: content_type(name),
            cache: cache(name),
            body: file.data,
        }),
        _ if names_a_file(name) => Err(HttpError::no_route(format_args!("route {path}"))),
        _ => FrontEnd::get(INDEX)
            .map(|file| Page {
                content_type: content_type(INDEX),
                cache: REVALIDATED,
                body: file.data,
            })
            .ok_or_else(|| HttpError::no_route(format_args!("route {path}"))),
    }
}

/// Without the web UI, `/` says how to build a server that has it, and
/// there is nothing anywhere else.
#[cfg(not(feature = "web-ui"))]
pub fn page(path: &str) -> Result<Page, HttpError> {
    match path {
        "/" => Ok(Page {
            content_type: TEXT,
            cache: REVALIDATED,
            body: Cow::Borrowed(HOW_TO_BUILD.as_bytes()),
        }),
        _ => Err(HttpError::no_route(format_args!("route {path}"))),
    }
}

#[cfg(feature = "web-ui")]
const INDEX: &str = "index.html";

#[cfg(feature = "web-ui")]
const ASSETS: &str = "assets/";

#[cfg(feature = "web-ui")]
#[derive(rust_embed::RustEmbed)]
#[folder = "../../apps/desktop/dist"]
struct FrontEnd;

/// Whether `name` is a file's and not a screen's: the front end's screens
/// have no extension.
#[cfg(feature = "web-ui")]
fn names_a_file(name: &str) -> bool {
    let last = name.rsplit('/').next().unwrap_or(name);
    name.starts_with(ASSETS) || last.contains('.')
}

#[cfg(feature = "web-ui")]
fn cache(name: &str) -> &'static str {
    match name.starts_with(ASSETS) {
        true => IMMUTABLE,
        false => REVALIDATED,
    }
}

/// The type a browser needs to use the file: it runs no script and applies
/// no style sheet served as anything else.
#[cfg(feature = "web-ui")]
fn content_type(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, extension)| extension) {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("json" | "map") => "application/json",
        Some("webmanifest") => "application/manifest+json",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("wasm") => "application/wasm",
        Some("txt") => TEXT,
        _ => "application/octet-stream",
    }
}

#[cfg(all(test, feature = "web-ui"))]
mod tests {
    use super::*;

    #[test]
    fn it_should_say_the_type_of_each_kind_of_file() {
        let types: Vec<&str> = [
            "index.html",
            "assets/index-pbdBEo-u.js",
            "assets/index-DydRa1mw.css",
            "icon.svg",
            "favicon.ico",
            "manifest.webmanifest",
            "assets/index.js.map",
            "assets/inter.woff2",
            "assets/inter.woff",
            "assets/inter.ttf",
            "assets/logo.webp",
            "assets/logo.avif",
            "assets/logo.gif",
            "assets/core.wasm",
            "robots.txt",
            "data.json",
            "no-extension",
        ]
        .iter()
        .map(|name| content_type(name))
        .collect();

        assert_eq!(
            types,
            vec![
                "text/html; charset=utf-8",
                "text/javascript; charset=utf-8",
                "text/css; charset=utf-8",
                "image/svg+xml",
                "image/x-icon",
                "application/manifest+json",
                "application/json",
                "font/woff2",
                "font/woff",
                "font/ttf",
                "image/webp",
                "image/avif",
                "image/gif",
                "application/wasm",
                "text/plain; charset=utf-8",
                "application/json",
                "application/octet-stream",
            ]
        );
    }
}
