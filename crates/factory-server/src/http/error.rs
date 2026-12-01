use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use factory_core::api::error::ApiError;
use factory_core::domain::shared::errors::INTERNAL;

const INVALID_INPUT: &str = "invalid-input";
const NOT_FOUND: &str = "not-found";
const ORIGIN_NOT_ALLOWED: &str = "origin-not-allowed";
const HOST_NOT_ALLOWED: &str = "host-not-allowed";

/// A failure as the server answers it: the core's error as the body,
/// `{ "error", "code" }`, with the status its code stands for. Nothing the
/// server answers that is not a success has another shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpError {
    pub status: StatusCode,
    pub error: ApiError,
}

impl HttpError {
    /// A request the server could not read.
    pub fn invalid_input(message: impl Into<String>) -> Self {
        ApiError::new(INVALID_INPUT, message).into()
    }

    /// A route, or a verb of a task, that does not exist.
    pub fn no_route(what: impl std::fmt::Display) -> Self {
        ApiError::new(NOT_FOUND, format!("the API has no {what}")).into()
    }

    /// A route that exists, asked with a method it does not take: the one
    /// refusal whose status is not the one of its code.
    pub fn no_method(what: impl std::fmt::Display) -> Self {
        Self {
            status: StatusCode::METHOD_NOT_ALLOWED,
            ..Self::no_route(what)
        }
    }

    /// A request a browser sent for a page of another site, without
    /// saying which.
    pub fn cross_site() -> Self {
        ApiError::new(
            ORIGIN_NOT_ALLOWED,
            "a page of another site may not call this server",
        )
        .into()
    }

    /// A request sent to a name the server does not answer to.
    pub fn host_not_allowed(name: &str) -> Self {
        ApiError::new(
            HOST_NOT_ALLOWED,
            format!(
                "this server does not answer to the name '{name}': reach it by its IP address, \
                 or add the name to `allowed_hosts` under `[server]` in the factory's \
                 `server.toml` on the server's machine and start it again"
            ),
        )
        .into()
    }

    /// A request of a web page that may not call the server.
    pub fn origin_not_allowed(origin: &str) -> Self {
        ApiError::new(
            ORIGIN_NOT_ALLOWED,
            format!(
                "a page of '{origin}' may not call this server: to let it, add the origin to \
                 `allowed_origins` under `[server]` in the factory's `server.toml`"
            ),
        )
        .into()
    }
}

/// `not-found` and every `*-not-found` are 404, `invalid-input` is 400,
/// `internal` is 500, `origin-not-allowed` and `host-not-allowed` are 403
/// and every other refusal is 409.
impl From<ApiError> for HttpError {
    fn from(error: ApiError) -> Self {
        let status = match error.code.as_ref() {
            INVALID_INPUT => StatusCode::BAD_REQUEST,
            INTERNAL => StatusCode::INTERNAL_SERVER_ERROR,
            ORIGIN_NOT_ALLOWED | HOST_NOT_ALLOWED => StatusCode::FORBIDDEN,
            code if code.ends_with(NOT_FOUND) => StatusCode::NOT_FOUND,
            _ => StatusCode::CONFLICT,
        };
        Self { status, error }
    }
}

impl IntoResponse for HttpError {
    fn into_response(self) -> Response {
        (self.status, Json(self.error)).into_response()
    }
}
