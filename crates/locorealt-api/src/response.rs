//! Shared JSON HTTP responses.

use serde::Serialize;
use serenade_http::Response;

/// JSON success body.
#[must_use]
pub fn json_ok<T: Serialize>(status: u16, body: &T) -> Response {
    serde_json::to_vec(body).map_or_else(
        |_| json_error(500, "serialize failed"),
        |bytes| {
            Response::new(status)
                .with_header("content-type", "application/json")
                .with_body(bytes)
        },
    )
}

/// JSON error `{ "error": "…" }`.
#[must_use]
pub fn json_error(status: u16, message: &str) -> Response {
    let body = serde_json::json!({ "error": message });
    Response::new(status)
        .with_header("content-type", "application/json")
        .with_body(body.to_string().into_bytes())
}
