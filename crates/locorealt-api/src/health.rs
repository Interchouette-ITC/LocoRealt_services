//! Liveness probe.

use serde::{Deserialize, Serialize};

/// JSON body for `GET /healthz`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HealthResponse {
    /// Liveness status.
    pub status: String,
    /// Serenade kernel integration marker (`serenade` after boot).
    pub kernel: String,
    /// Product name from `locorealt-domain`.
    pub product: String,
}

impl HealthResponse {
    /// Current liveness payload.
    #[must_use]
    pub fn ok() -> Self {
        Self {
            status: "ok".to_owned(),
            kernel: locorealt::kernel_status().to_owned(),
            product: locorealt_domain::product_name().to_owned(),
        }
    }
}

/// Serialized JSON body for Serenade health responses.
///
/// # Panics
///
/// Panics only if `HealthResponse` fails to serialize (it cannot for this type).
#[must_use]
pub fn health_json_body() -> Vec<u8> {
    serde_json::to_vec(&HealthResponse::ok()).expect("HealthResponse serializes")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_response_serializes() {
        let body = health_json_body();
        let parsed: HealthResponse = serde_json::from_slice(&body).expect("json");
        assert_eq!(parsed.status, "ok");
        assert_eq!(parsed.product, "LocoRealt_services");
    }
}
