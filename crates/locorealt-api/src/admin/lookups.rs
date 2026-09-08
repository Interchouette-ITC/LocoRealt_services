//! Admin handlers for categories, sub-categories, listing types and statuses.

use locorealt_persist::admin::{
    SubCategoryWrite, create_category, create_listing_status, create_listing_type,
    create_sub_category, delete_category, delete_listing_status, delete_listing_type,
    delete_sub_category, get_category, get_listing_status, get_listing_type, get_sub_category,
    list_categories, list_listing_statuses, list_listing_types, list_sub_categories,
    update_category, update_listing_status, update_listing_type, update_sub_category,
};
use serde::Deserialize;
use serenade_http::{Request, Response};
use sqlx::PgPool;

use super::{
    id_created, id_created_i32, map_persist, no_content, parse_named_body, query_i64, require_admin,
};
use crate::response::{json_error, json_ok};

#[derive(Debug, Deserialize)]
struct SubCategoryBody {
    category_id: i64,
    title: String,
    #[serde(default)]
    sort_order: i32,
    #[serde(default = "default_true")]
    is_visible: bool,
}

const fn default_true() -> bool {
    true
}

/// `GET /v1/admin/categories`
pub async fn handle_categories_list(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match list_categories(pool).await {
        Ok(items) => json_ok(200, &items),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/admin/categories`
pub async fn handle_categories_create(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_named_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match create_category(pool, &write).await {
        Ok(id) => id_created(id),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/categories/{id}`
pub async fn handle_category_get(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match get_category(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "category not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/categories/{id}`
pub async fn handle_category_update(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_named_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match update_category(pool, id, &write).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/admin/categories/{id}`
pub async fn handle_category_delete(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match delete_category(pool, id).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/sub-categories`
pub async fn handle_sub_categories_list(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let category_id = query_i64(request, "category_id");
    match list_sub_categories(pool, category_id).await {
        Ok(items) => json_ok(200, &items),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/admin/sub-categories`
pub async fn handle_sub_categories_create(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_sub_category_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match create_sub_category(pool, &write).await {
        Ok(id) => id_created(id),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/sub-categories/{id}`
pub async fn handle_sub_category_get(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match get_sub_category(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "sub_category not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/sub-categories/{id}`
pub async fn handle_sub_category_update(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_sub_category_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match update_sub_category(pool, id, &write).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/admin/sub-categories/{id}`
pub async fn handle_sub_category_delete(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match delete_sub_category(pool, id).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/listing-types`
pub async fn handle_listing_types_list(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match list_listing_types(pool).await {
        Ok(items) => json_ok(200, &items),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/admin/listing-types`
pub async fn handle_listing_types_create(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_named_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match create_listing_type(pool, &write).await {
        Ok(id) => id_created_i32(id),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/listing-types/{id}`
pub async fn handle_listing_type_get(pool: &PgPool, request: &Request, id: i32) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match get_listing_type(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "listing_type not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/listing-types/{id}`
pub async fn handle_listing_type_update(pool: &PgPool, request: &Request, id: i32) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_named_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match update_listing_type(pool, id, &write).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/admin/listing-types/{id}`
pub async fn handle_listing_type_delete(pool: &PgPool, request: &Request, id: i32) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match delete_listing_type(pool, id).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/listing-statuses`
pub async fn handle_listing_statuses_list(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match list_listing_statuses(pool).await {
        Ok(items) => json_ok(200, &items),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/admin/listing-statuses`
pub async fn handle_listing_statuses_create(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_named_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match create_listing_status(pool, &write).await {
        Ok(id) => id_created(id),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/listing-statuses/{id}`
pub async fn handle_listing_status_get(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match get_listing_status(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "listing_status not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/listing-statuses/{id}`
pub async fn handle_listing_status_update(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_named_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match update_listing_status(pool, id, &write).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/admin/listing-statuses/{id}`
pub async fn handle_listing_status_delete(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match delete_listing_status(pool, id).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

fn parse_sub_category_body(request: &Request) -> Result<SubCategoryWrite, Response> {
    let body: SubCategoryBody =
        serde_json::from_slice(request.body()).map_err(|_| json_error(400, "invalid JSON body"))?;
    let title = body.title.trim();
    if title.is_empty() {
        return Err(json_error(400, "title is required"));
    }
    Ok(SubCategoryWrite {
        category_id: body.category_id,
        title: title.to_owned(),
        sort_order: body.sort_order,
        is_visible: body.is_visible,
    })
}
