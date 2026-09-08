//! Validates the committed `openapi/openapi.json` dump.

use std::process::ExitCode;

use locorealt_api::openapi_document;

fn main() -> ExitCode {
    let doc = openapi_document();
    if doc["openapi"].as_str() != Some("3.0.3") {
        eprintln!("openapi version missing or unexpected");
        return ExitCode::FAILURE;
    }
    for path in [
        "/healthz",
        "/openapi.json",
        "/v1/listings",
        "/v1/listings/{id}",
        "/v1/lookups",
        "/v1/geo/regions",
        "/v1/geo/cities",
        "/v1/auth/register",
        "/v1/auth/login",
        "/v1/auth/logout",
        "/v1/auth/me",
        "/v1/me/listings",
        "/v1/me/listings/{id}",
        "/v1/me/listings/{id}/duplicate",
        "/v1/me/listings/{id}/images",
        "/v1/me/listings/{id}/images/{image_id}",
    ] {
        if doc["paths"][path].is_null() {
            eprintln!("missing {path} path");
            return ExitCode::FAILURE;
        }
    }
    println!("openapi/openapi.json ok");
    ExitCode::SUCCESS
}
