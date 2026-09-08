//! Admin listing moderation handlers.

use locorealt_persist::admin::{
    AdminListingFilter, AdminListingPage, AdminListingPatch, list_admin_listings,
    patch_admin_listing,
};
use serde::{Deserialize, Serialize};
use serenade_http::{Request, Response};
use sqlx::PgPool;

use super::{
    map_persist, no_content, page_params, query_bool, query_i64, query_str, require_moderator,
};
use crate::response::{json_error, json_ok};

#[derive(Debug, Deserialize)]
struct ListingPatchBody {
    is_visible: Option<bool>,
    listing_status_id: Option<i64>,
}

#[derive(Debug, Serialize)]
struct ListingPageResponse {
    items: Vec<locorealt_persist::admin::AdminListingItem>,
    page: i64,
    page_size: i64,
    total_items: i64,
    total_pages: i64,
}

/// `GET /v1/admin/listings`
pub async fn handle_listings_list(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_moderator(request) {
        return resp;
    }
    let (page, page_size) = page_params(request);
    let filter = AdminListingFilter {
        is_visible: query_bool(request, "is_visible"),
        listing_status_id: query_i64(request, "listing_status_id"),
        category_id: query_i64(request, "category_id"),
        q: query_str(request, "q").filter(|s| !s.is_empty()),
        page,
        page_size,
    };
    match list_admin_listings(pool, filter).await {
        Ok(page) => json_ok(200, &listing_page(&page)),
        Err(error) => map_persist(error),
    }
}

/// `PATCH /v1/admin/listings/{id}`
pub async fn handle_listing_patch(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_moderator(request) {
        return resp;
    }
    let body: ListingPatchBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let patch = AdminListingPatch {
        is_visible: body.is_visible,
        listing_status_id: body.listing_status_id,
    };
    match patch_admin_listing(pool, id, &patch).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

fn listing_page(page: &AdminListingPage) -> ListingPageResponse {
    ListingPageResponse {
        items: page.items.clone(),
        page: page.page,
        page_size: page.page_size,
        total_items: page.total_items,
        total_pages: page.total_pages(),
    }
}
