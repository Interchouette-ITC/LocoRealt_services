//! HTTP API library for LocoRealt_services (Serenade front + Actix listen).

mod health;
mod http_front;

pub use health::{health_json_body, HealthResponse};
pub use http_front::{bind_address, locorealt_http_kernel, product_root, BIND_ENV, DEFAULT_BIND};
