//! Pure domain types for the real-estate listings product.
//!
//! Persistence and HTTP crates must not leak into this crate.

/// Workspace identity marker used by smoke tests and health payloads.
#[must_use]
pub const fn product_name() -> &'static str {
    "LocoRealt_services"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_name_is_stable() {
        assert_eq!(product_name(), "LocoRealt_services");
    }
}
