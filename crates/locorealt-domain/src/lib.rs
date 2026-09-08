//! Pure domain types for the real-estate listings product.
//!
//! Persistence and HTTP crates must not leak into this crate.

use serde::{Deserialize, Serialize};

/// Workspace identity marker used by smoke tests and health payloads.
#[must_use]
pub const fn product_name() -> &'static str {
    "LocoRealt_services"
}

/// Named role used for authorization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Role {
    /// Primary key.
    pub id: i32,
    /// Unique role name (`Admin`, `Agent`, `User`).
    pub name: String,
}

/// Catalog category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    /// Primary key.
    pub id: i64,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Whether shown in public filters.
    pub is_visible: bool,
}

/// Catalog sub-category under a [`Category`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubCategory {
    /// Primary key.
    pub id: i64,
    /// Parent category id.
    pub category_id: i64,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Whether shown in public filters.
    pub is_visible: bool,
}

/// Sale / rent style listing type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListingType {
    /// Primary key.
    pub id: i32,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Whether shown in public filters.
    pub is_visible: bool,
}

/// Moderation / lifecycle status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListingStatus {
    /// Primary key.
    pub id: i64,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Whether shown in public filters.
    pub is_visible: bool,
}

/// Country geo node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Country {
    /// Primary key.
    pub id: i64,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Whether shown in public filters.
    pub is_visible: bool,
}

/// Region geo node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Region {
    /// Primary key.
    pub id: i64,
    /// Parent country id.
    pub country_id: i64,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Whether shown in public filters.
    pub is_visible: bool,
}

/// City geo node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct City {
    /// Primary key.
    pub id: i64,
    /// Parent region id.
    pub region_id: i64,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Whether shown in public filters.
    pub is_visible: bool,
}

/// Listing image row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListingImage {
    /// Primary key.
    pub id: i64,
    /// Parent listing id.
    pub listing_id: i64,
    /// Public or relative URL.
    pub url: String,
    /// Optional caption.
    pub title: Option<String>,
    /// Sort order ascending.
    pub sort_order: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_name_is_stable() {
        assert_eq!(product_name(), "LocoRealt_services");
    }
}
