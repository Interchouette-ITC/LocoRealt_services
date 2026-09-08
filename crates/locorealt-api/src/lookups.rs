//! `GET /v1/lookups` handler.

use locorealt_persist::PersistError;
use locorealt_persist::lookups::load_lookups;
use serde::Serialize;
use serenade_http::Response;
use sqlx::PgPool;

use crate::response::{json_error, json_ok};

/// Lookups JSON payload.
#[derive(Debug, Serialize)]
pub struct LookupsResponse {
    /// Categories with nested sub-categories.
    pub categories: Vec<locorealt_persist::lookups::CategoryLookup>,
    /// Listing types.
    pub listing_types: Vec<locorealt_domain::ListingType>,
    /// Listing statuses.
    pub listing_statuses: Vec<locorealt_domain::ListingStatus>,
    /// Countries.
    pub countries: Vec<locorealt_domain::Country>,
}

/// `GET /v1/lookups`
pub async fn handle_lookups(pool: &PgPool) -> Response {
    match load_lookups(pool).await {
        Ok(lookups) => json_ok(
            200,
            &LookupsResponse {
                categories: lookups.categories,
                listing_types: lookups.listing_types,
                listing_statuses: lookups.listing_statuses,
                countries: lookups.countries,
            },
        ),
        Err(error) => persist_error(&error),
    }
}

fn persist_error(error: &PersistError) -> Response {
    tracing::error!("persist error: {error}");
    json_error(500, "internal error")
}
