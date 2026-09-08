//! Admin user list and role patch handlers.

use locorealt_persist::admin::{AdminUserPage, get_user, list_users, replace_user_roles};
use serde::{Deserialize, Serialize};
use serenade_http::{Request, Response};
use sqlx::PgPool;
use uuid::Uuid;

use super::{map_persist, no_content, page_params, require_admin};
use crate::response::{json_error, json_ok};

#[derive(Debug, Deserialize)]
struct RolesBody {
    roles: Vec<String>,
}

#[derive(Debug, Serialize)]
struct UserPageResponse {
    items: Vec<locorealt_persist::admin::AdminUser>,
    page: i64,
    page_size: i64,
    total_items: i64,
    total_pages: i64,
}

/// `GET /v1/admin/users`
pub async fn handle_users_list(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let (page, page_size) = page_params(request);
    match list_users(pool, page, page_size).await {
        Ok(page) => json_ok(200, &user_page(&page)),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/users/{id}`
pub async fn handle_user_get(pool: &PgPool, request: &Request, id: Uuid) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match get_user(pool, id).await {
        Ok(Some(user)) => json_ok(200, &user),
        Ok(None) => json_error(404, "user not found"),
        Err(error) => map_persist(error),
    }
}

/// `PATCH /v1/admin/users/{id}`
pub async fn handle_user_patch(pool: &PgPool, request: &Request, id: Uuid) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let body: RolesBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    match replace_user_roles(pool, id, &body.roles).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

fn user_page(page: &AdminUserPage) -> UserPageResponse {
    UserPageResponse {
        items: page.items.clone(),
        page: page.page,
        page_size: page.page_size,
        total_items: page.total_items,
        total_pages: page.total_pages(),
    }
}
