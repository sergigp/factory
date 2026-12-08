//! Reads a request's path, query and body, refusing what cannot be read
//! as the API refuses everything else: `invalid-input`, as JSON.

use axum::body::Bytes;
use axum::extract::{FromRequest, FromRequestParts, Path, Query, Request};
use axum::http::request::Parts;
use serde::de::DeserializeOwned;

use super::error::HttpError;

/// The names in a request's path.
pub struct Segments<T>(pub T);

/// The project and task names in the path of a route about one task.
pub type OnTask = Segments<(String, String)>;

/// The query of a request.
pub struct Params<T>(pub T);

/// The JSON body of a request. No body is an empty object, so a verb whose
/// fields are all optional needs none.
pub struct Body<T>(pub T);

/// The body of a request as it was sent, for a route whose verb decides
/// what the body is.
pub struct RawBody(pub Bytes);

impl<S, T> FromRequestParts<S> for Segments<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Send,
{
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, HttpError> {
        Path::<T>::from_request_parts(parts, state)
            .await
            .map(|Path(segments)| Self(segments))
            .map_err(|rejection| HttpError::invalid_input(format!("invalid path: {rejection}")))
    }
}

impl<S, T> FromRequestParts<S> for Params<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Send,
{
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, HttpError> {
        Query::<T>::from_request_parts(parts, state)
            .await
            .map(|Query(params)| Self(params))
            .map_err(|rejection| HttpError::invalid_input(format!("invalid query: {rejection}")))
    }
}

impl<S: Send + Sync> FromRequest<S> for RawBody {
    type Rejection = HttpError;

    async fn from_request(request: Request, state: &S) -> Result<Self, HttpError> {
        Bytes::from_request(request, state)
            .await
            .map(Self)
            .map_err(|rejection| HttpError::invalid_input(format!("invalid body: {rejection}")))
    }
}

impl<S, T> FromRequest<S> for Body<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = HttpError;

    async fn from_request(request: Request, state: &S) -> Result<Self, HttpError> {
        let RawBody(bytes) = RawBody::from_request(request, state).await?;
        parse(&bytes).map(Self)
    }
}

/// Reads a JSON body, taking no body as an empty object.
pub fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, HttpError> {
    let body = if body.iter().all(u8::is_ascii_whitespace) {
        b"{}"
    } else {
        body
    };
    serde_json::from_slice(body)
        .map_err(|error| HttpError::invalid_input(format!("invalid body: {error}")))
}
