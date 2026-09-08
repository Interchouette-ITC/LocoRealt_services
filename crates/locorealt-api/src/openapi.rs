//! Committed `OpenAPI` dump helpers.

use serde_json::Value;

/// Embedded committed `OpenAPI` document (`openapi/openapi.json`).
const OPENAPI_JSON: &str = include_str!("../../../openapi/openapi.json");

/// Parses the committed `OpenAPI` document.
///
/// # Panics
///
/// Panics only if the committed dump is invalid JSON (caught by `make openapi-check`).
#[must_use]
pub fn openapi_document() -> Value {
    serde_json::from_str(OPENAPI_JSON).expect("committed openapi/openapi.json must be valid JSON")
}

/// Pretty-printed `OpenAPI` JSON bytes (committed dump, normalized newline).
#[must_use]
pub fn openapi_json_bytes() -> Vec<u8> {
    let mut bytes = OPENAPI_JSON.as_bytes().to_vec();
    if !bytes.ends_with(b"\n") {
        bytes.push(b'\n');
    }
    bytes
}

/// HTTP response for `GET /openapi.json`.
#[must_use]
pub fn openapi_json_response() -> serenade_http::Response {
    serenade_http::Response::new(200)
        .with_header("content-type", "application/json")
        .with_body(openapi_json_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_openapi_parses() {
        let doc = openapi_document();
        assert_eq!(doc["info"]["title"], "LocoRealt_services");
        assert!(doc["paths"]["/v1/listings"].is_object());
        assert!(doc["paths"]["/v1/geo/regions"].is_object());
        assert!(doc["paths"]["/v1/admin/categories"].is_object());
        assert!(doc["paths"]["/v1/admin/listings"].is_object());
    }
}
