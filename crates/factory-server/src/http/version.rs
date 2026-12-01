use axum::Json;

use super::dto::VersionView;
use crate::API_VERSION;

pub async fn show() -> Json<VersionView> {
    Json(VersionView {
        version: env!("CARGO_PKG_VERSION").to_string(),
        api_version: API_VERSION,
    })
}
