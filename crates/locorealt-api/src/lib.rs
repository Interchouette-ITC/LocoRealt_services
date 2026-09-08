//! HTTP API library for `LocoRealt_services` (Serenade front + Actix listen).

mod auth;
mod health;
mod http_front;
mod response;

pub use health::{HealthResponse, health_json_body};
pub use http_front::{BIND_ENV, DEFAULT_BIND, bind_address, locorealt_http_kernel, product_root};
