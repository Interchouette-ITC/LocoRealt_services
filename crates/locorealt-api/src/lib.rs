//! HTTP API library for `LocoRealt_services` (Serenade front + Actix listen).

mod admin;
mod admin_routes;
mod auth;
mod geo;
mod health;
mod http_front;
mod listen;
mod listings;
mod lookups;
mod me_listings;
mod openapi;
mod response;
mod upload;

pub use health::{HealthResponse, health_json_body};
pub use http_front::{BIND_ENV, DEFAULT_BIND, bind_address, locorealt_http_kernel, product_root};
pub use listen::{QUERY_STRING_HEADER, app_with_query, listen_with_query};
pub use openapi::{openapi_document, openapi_json_bytes, openapi_json_response};
pub use upload::{UploadState, ensure_uploads_dir};
