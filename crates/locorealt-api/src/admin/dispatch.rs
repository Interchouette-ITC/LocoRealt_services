//! Admin route dispatcher.

use std::collections::HashMap;

use serenade_http::{Request, Response};
use sqlx::PgPool;
use uuid::Uuid;

use super::geo::{
    handle_cities_create, handle_cities_list, handle_city_delete, handle_city_get,
    handle_city_update, handle_countries_create, handle_countries_list, handle_country_delete,
    handle_country_get, handle_country_update, handle_region_delete, handle_region_get,
    handle_region_update, handle_regions_create, handle_regions_list,
};
use super::listings::{handle_listing_patch, handle_listings_list};
use super::lookups::{
    handle_categories_create, handle_categories_list, handle_category_delete, handle_category_get,
    handle_category_update, handle_listing_status_delete, handle_listing_status_get,
    handle_listing_status_update, handle_listing_statuses_create, handle_listing_statuses_list,
    handle_listing_type_delete, handle_listing_type_get, handle_listing_type_update,
    handle_listing_types_create, handle_listing_types_list, handle_sub_categories_create,
    handle_sub_categories_list, handle_sub_category_delete, handle_sub_category_get,
    handle_sub_category_update,
};
use super::users::{handle_user_get, handle_user_patch, handle_users_list};
use crate::admin_routes;
use crate::response::json_error;

/// Dispatches an admin route by name.
pub async fn dispatch_admin(
    route: &str,
    pool: &PgPool,
    request: &Request,
    params: &HashMap<String, String>,
) -> Response {
    if let Some(response) = dispatch_lookups(route, pool, request, params).await {
        return response;
    }
    if let Some(response) = dispatch_geo(route, pool, request, params).await {
        return response;
    }
    if let Some(response) = dispatch_listing_meta(route, pool, request, params).await {
        return response;
    }
    if let Some(response) = dispatch_users_and_listings(route, pool, request, params).await {
        return response;
    }
    json_error(404, "unknown admin route")
}

async fn dispatch_lookups(
    route: &str,
    pool: &PgPool,
    request: &Request,
    params: &HashMap<String, String>,
) -> Option<Response> {
    Some(match route {
        admin_routes::CATEGORIES_LIST => handle_categories_list(pool, request).await,
        admin_routes::CATEGORIES_CREATE => handle_categories_create(pool, request).await,
        admin_routes::CATEGORY_GET => {
            with_i64(params, |id| handle_category_get(pool, request, id)).await
        }
        admin_routes::CATEGORY_UPDATE => {
            with_i64(params, |id| handle_category_update(pool, request, id)).await
        }
        admin_routes::CATEGORY_DELETE => {
            with_i64(params, |id| handle_category_delete(pool, request, id)).await
        }
        admin_routes::SUB_CATEGORIES_LIST => handle_sub_categories_list(pool, request).await,
        admin_routes::SUB_CATEGORIES_CREATE => handle_sub_categories_create(pool, request).await,
        admin_routes::SUB_CATEGORY_GET => {
            with_i64(params, |id| handle_sub_category_get(pool, request, id)).await
        }
        admin_routes::SUB_CATEGORY_UPDATE => {
            with_i64(params, |id| handle_sub_category_update(pool, request, id)).await
        }
        admin_routes::SUB_CATEGORY_DELETE => {
            with_i64(params, |id| handle_sub_category_delete(pool, request, id)).await
        }
        _ => return None,
    })
}

async fn dispatch_geo(
    route: &str,
    pool: &PgPool,
    request: &Request,
    params: &HashMap<String, String>,
) -> Option<Response> {
    Some(match route {
        admin_routes::COUNTRIES_LIST => handle_countries_list(pool, request).await,
        admin_routes::COUNTRIES_CREATE => handle_countries_create(pool, request).await,
        admin_routes::COUNTRY_GET => {
            with_i64(params, |id| handle_country_get(pool, request, id)).await
        }
        admin_routes::COUNTRY_UPDATE => {
            with_i64(params, |id| handle_country_update(pool, request, id)).await
        }
        admin_routes::COUNTRY_DELETE => {
            with_i64(params, |id| handle_country_delete(pool, request, id)).await
        }
        admin_routes::REGIONS_LIST => handle_regions_list(pool, request).await,
        admin_routes::REGIONS_CREATE => handle_regions_create(pool, request).await,
        admin_routes::REGION_GET => {
            with_i64(params, |id| handle_region_get(pool, request, id)).await
        }
        admin_routes::REGION_UPDATE => {
            with_i64(params, |id| handle_region_update(pool, request, id)).await
        }
        admin_routes::REGION_DELETE => {
            with_i64(params, |id| handle_region_delete(pool, request, id)).await
        }
        admin_routes::CITIES_LIST => handle_cities_list(pool, request).await,
        admin_routes::CITIES_CREATE => handle_cities_create(pool, request).await,
        admin_routes::CITY_GET => with_i64(params, |id| handle_city_get(pool, request, id)).await,
        admin_routes::CITY_UPDATE => {
            with_i64(params, |id| handle_city_update(pool, request, id)).await
        }
        admin_routes::CITY_DELETE => {
            with_i64(params, |id| handle_city_delete(pool, request, id)).await
        }
        _ => return None,
    })
}

async fn dispatch_listing_meta(
    route: &str,
    pool: &PgPool,
    request: &Request,
    params: &HashMap<String, String>,
) -> Option<Response> {
    Some(match route {
        admin_routes::LISTING_TYPES_LIST => handle_listing_types_list(pool, request).await,
        admin_routes::LISTING_TYPES_CREATE => handle_listing_types_create(pool, request).await,
        admin_routes::LISTING_TYPE_GET => {
            with_i32(params, |id| handle_listing_type_get(pool, request, id)).await
        }
        admin_routes::LISTING_TYPE_UPDATE => {
            with_i32(params, |id| handle_listing_type_update(pool, request, id)).await
        }
        admin_routes::LISTING_TYPE_DELETE => {
            with_i32(params, |id| handle_listing_type_delete(pool, request, id)).await
        }
        admin_routes::LISTING_STATUSES_LIST => handle_listing_statuses_list(pool, request).await,
        admin_routes::LISTING_STATUSES_CREATE => {
            handle_listing_statuses_create(pool, request).await
        }
        admin_routes::LISTING_STATUS_GET => {
            with_i64(params, |id| handle_listing_status_get(pool, request, id)).await
        }
        admin_routes::LISTING_STATUS_UPDATE => {
            with_i64(params, |id| handle_listing_status_update(pool, request, id)).await
        }
        admin_routes::LISTING_STATUS_DELETE => {
            with_i64(params, |id| handle_listing_status_delete(pool, request, id)).await
        }
        _ => return None,
    })
}

async fn dispatch_users_and_listings(
    route: &str,
    pool: &PgPool,
    request: &Request,
    params: &HashMap<String, String>,
) -> Option<Response> {
    Some(match route {
        admin_routes::USERS_LIST => handle_users_list(pool, request).await,
        admin_routes::USER_GET => with_uuid(params, |id| handle_user_get(pool, request, id)).await,
        admin_routes::USER_PATCH => {
            with_uuid(params, |id| handle_user_patch(pool, request, id)).await
        }
        admin_routes::LISTINGS_LIST => handle_listings_list(pool, request).await,
        admin_routes::LISTING_PATCH => {
            with_i64(params, |id| handle_listing_patch(pool, request, id)).await
        }
        _ => return None,
    })
}

async fn with_i32<F, Fut>(params: &HashMap<String, String>, f: F) -> Response
where
    F: FnOnce(i32) -> Fut,
    Fut: std::future::Future<Output = Response>,
{
    match parse_i32(params) {
        Some(id) => f(id).await,
        None => json_error(400, "invalid id"),
    }
}

async fn with_i64<F, Fut>(params: &HashMap<String, String>, f: F) -> Response
where
    F: FnOnce(i64) -> Fut,
    Fut: std::future::Future<Output = Response>,
{
    match parse_i64(params) {
        Some(id) => f(id).await,
        None => json_error(400, "invalid id"),
    }
}

async fn with_uuid<F, Fut>(params: &HashMap<String, String>, f: F) -> Response
where
    F: FnOnce(Uuid) -> Fut,
    Fut: std::future::Future<Output = Response>,
{
    match parse_uuid(params) {
        Some(id) => f(id).await,
        None => json_error(400, "invalid id"),
    }
}

fn parse_i32(params: &HashMap<String, String>) -> Option<i32> {
    params.get("id")?.parse().ok()
}

fn parse_i64(params: &HashMap<String, String>) -> Option<i64> {
    params.get("id")?.parse().ok()
}

fn parse_uuid(params: &HashMap<String, String>) -> Option<Uuid> {
    params.get("id").and_then(|value| value.parse().ok())
}
