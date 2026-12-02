use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use factory_core::api::error::ApiError;
use factory_core::domain::shared::errors::{INTERNAL, SERVER_STOPPING};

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
/// `internal` is 500, `server-stopping` is 503 (ask again once the server
/// is back), `origin-not-allowed` and `host-not-allowed` are 403
/// and every other refusal is 409.
impl From<ApiError> for HttpError {
    fn from(error: ApiError) -> Self {
        let status = match error.code.as_ref() {
            INVALID_INPUT => StatusCode::BAD_REQUEST,
            INTERNAL => StatusCode::INTERNAL_SERVER_ERROR,
            SERVER_STOPPING => StatusCode::SERVICE_UNAVAILABLE,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_answer_every_code_with_the_status_it_stands_for() {
        let codes = [
            ("invalid-input", StatusCode::BAD_REQUEST),
            ("internal", StatusCode::INTERNAL_SERVER_ERROR),
            ("server-stopping", StatusCode::SERVICE_UNAVAILABLE),
            ("origin-not-allowed", StatusCode::FORBIDDEN),
            ("host-not-allowed", StatusCode::FORBIDDEN),
            ("not-found", StatusCode::NOT_FOUND),
            ("project-not-found", StatusCode::NOT_FOUND),
            ("question-not-found", StatusCode::NOT_FOUND),
            ("finding-not-found", StatusCode::NOT_FOUND),
            ("playbook-not-found", StatusCode::NOT_FOUND),
            ("log-not-found", StatusCode::NOT_FOUND),
            ("not-in-repository", StatusCode::CONFLICT),
            ("already-exists", StatusCode::CONFLICT),
            ("illegal-move", StatusCode::CONFLICT),
            ("invalid-outcome", StatusCode::CONFLICT),
            ("blocked", StatusCode::CONFLICT),
            ("not-blocked", StatusCode::CONFLICT),
            ("no-outcome-reported", StatusCode::CONFLICT),
            ("missing-reason", StatusCode::CONFLICT),
            ("work-would-be-lost", StatusCode::CONFLICT),
            ("pull-request-not-merged", StatusCode::CONFLICT),
            ("no-agent-works", StatusCode::CONFLICT),
            ("project-not-ready", StatusCode::CONFLICT),
            ("already-running", StatusCode::CONFLICT),
            ("not-initialised", StatusCode::CONFLICT),
            ("decisions-pending", StatusCode::CONFLICT),
            ("questions-pending", StatusCode::CONFLICT),
            ("not-askable", StatusCode::CONFLICT),
            ("question-not-open", StatusCode::CONFLICT),
            ("single-option", StatusCode::CONFLICT),
            ("too-many-options", StatusCode::CONFLICT),
            ("unknown-recommendation", StatusCode::CONFLICT),
            ("not-in-verification", StatusCode::CONFLICT),
            ("recorded-as-to-fix", StatusCode::CONFLICT),
            ("missing-assessment", StatusCode::CONFLICT),
            ("nothing-to-decide", StatusCode::CONFLICT),
            ("not-to-fix", StatusCode::CONFLICT),
            ("playbook-not-declared", StatusCode::CONFLICT),
            ("playbook-wrong-phase", StatusCode::CONFLICT),
        ];

        let answered: Vec<(&str, StatusCode)> = codes
            .iter()
            .map(|(code, _)| {
                (
                    *code,
                    HttpError::from(ApiError::new(code, "refused")).status,
                )
            })
            .collect();

        assert_eq!(answered, codes.to_vec());
    }

    #[test]
    fn it_should_answer_a_method_a_route_does_not_take_as_not_allowed() {
        assert_eq!(
            HttpError::no_method("route PUT /api/v1/projects"),
            HttpError {
                status: StatusCode::METHOD_NOT_ALLOWED,
                error: ApiError::new(NOT_FOUND, "the API has no route PUT /api/v1/projects"),
            }
        );
    }
}
