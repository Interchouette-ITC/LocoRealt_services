//! Admin HTTP handlers (`/v1/admin/*`).

mod dispatch;
mod geo;
mod listings;
mod lookups;
mod users;

pub use dispatch::dispatch_admin;

use locorealt_persist::PersistError;
use locorealt_persist::admin::NamedLookupWrite;
use serde::Deserialize;
use serenade_http::{Request, Response};
use serenade_security::{TokenInterface, UserInterface, request_token};
use uuid::Uuid;

use crate::listen::QUERY_STRING_HEADER;
use crate::response::{json_error, json_ok};

const ADMIN_ROLE: &str = "Admin";
const AGENT_ROLE: &str = "Agent";

/// Requires the `Admin` role.
///
/// # Errors
///
/// Returns 401/403 responses.
pub fn require_admin(request: &Request) -> Result<Uuid, Response> {
    require_roles(request, &[ADMIN_ROLE], "Admin role required")
}

/// Requires `Admin` or `Agent`.
///
/// # Errors
///
/// Returns 401/403 responses.
pub fn require_moderator(request: &Request) -> Result<Uuid, Response> {
    require_roles(
        request,
        &[ADMIN_ROLE, AGENT_ROLE],
        "Admin or Agent role required",
    )
}

fn require_roles(
    request: &Request,
    allowed: &[&str],
    forbidden_message: &'static str,
) -> Result<Uuid, Response> {
    let Some(token) = request_token(request) else {
        return Err(json_error(401, "authentication required"));
    };
    if !token.is_authenticated() {
        return Err(json_error(401, "authentication required"));
    }
    let Some(user) = token.user() else {
        return Err(json_error(401, "authentication required"));
    };
    let ok = user
        .roles()
        .iter()
        .any(|role| allowed.iter().any(|allowed| allowed == role));
    if !ok {
        return Err(json_error(403, forbidden_message));
    }
    Uuid::parse_str(UserInterface::user_identifier(user))
        .map_err(|_| json_error(401, "authentication required"))
}

#[derive(Debug, Deserialize)]
struct NamedLookupBody {
    title: String,
    #[serde(default)]
    sort_order: i32,
    #[serde(default = "default_true")]
    is_visible: bool,
}

const fn default_true() -> bool {
    true
}

fn named_write(body: &NamedLookupBody) -> Result<NamedLookupWrite, &'static str> {
    let title = body.title.trim();
    if title.is_empty() {
        return Err("title is required");
    }
    Ok(NamedLookupWrite {
        title: title.to_owned(),
        sort_order: body.sort_order,
        is_visible: body.is_visible,
    })
}

fn parse_named_body(request: &Request) -> Result<NamedLookupWrite, Response> {
    let body: NamedLookupBody =
        serde_json::from_slice(request.body()).map_err(|_| json_error(400, "invalid JSON body"))?;
    named_write(&body).map_err(|message| json_error(400, message))
}

fn map_persist(error: PersistError) -> Response {
    match error {
        PersistError::NotFound(message) => json_error(404, &message),
        PersistError::Invalid(message) => json_error(400, &message),
        other => {
            tracing::error!("persist error: {other}");
            json_error(500, "internal error")
        }
    }
}

fn query_str(request: &Request, key: &str) -> Option<String> {
    let query = request.headers().get(QUERY_STRING_HEADER).unwrap_or("");
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let mut parts = pair.splitn(2, '=');
        if parts.next()? == key {
            return Some(parts.next().unwrap_or("").to_owned());
        }
    }
    None
}

fn query_i64(request: &Request, key: &str) -> Option<i64> {
    query_str(request, key)?.parse().ok()
}

fn query_bool(request: &Request, key: &str) -> Option<bool> {
    match query_str(request, key)?.as_str() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

fn page_params(request: &Request) -> (i64, i64) {
    (
        query_i64(request, "page").unwrap_or(1),
        query_i64(request, "page_size").unwrap_or(12),
    )
}

fn id_created(id: i64) -> Response {
    json_ok(201, &serde_json::json!({ "id": id }))
}

fn id_created_i32(id: i32) -> Response {
    json_ok(201, &serde_json::json!({ "id": id }))
}

fn no_content() -> Response {
    Response::new(204)
}
