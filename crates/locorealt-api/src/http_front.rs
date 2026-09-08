//! Serenade `AsyncHttpKernel` front for `LocoRealt_services`.

use std::path::PathBuf;
use std::sync::Arc;

use serenade_http::{
    AsyncHttpKernel, Method, Request, Response, Route, RouteCollection, UrlMatcher, box_future,
};
use sqlx::PgPool;

use crate::auth::{attach_bearer, handle_login, handle_logout, handle_me, handle_register};
use crate::health::health_json_body;

/// Environment variable for the API listen address.
pub const BIND_ENV: &str = "LOCOREALT_BIND";

/// Default bind address.
pub const DEFAULT_BIND: &str = "127.0.0.1:8081";

const HEALTHZ_ROUTE: &str = "healthz";
const AUTH_REGISTER_ROUTE: &str = "auth_register";
const AUTH_LOGIN_ROUTE: &str = "auth_login";
const AUTH_LOGOUT_ROUTE: &str = "auth_logout";
const AUTH_ME_ROUTE: &str = "auth_me";

/// Resolves the listen address from [`BIND_ENV`] or [`DEFAULT_BIND`].
#[must_use]
pub fn bind_address() -> String {
    std::env::var(BIND_ENV).unwrap_or_else(|_| DEFAULT_BIND.to_owned())
}

/// Product root (repo root when run via `cargo run -p locorealt-api`).
#[must_use]
pub fn product_root() -> PathBuf {
    if let Ok(manifest) = std::env::var("CARGO_MANIFEST_DIR") {
        return PathBuf::from(manifest)
            .parent()
            .and_then(std::path::Path::parent)
            .map_or_else(|| PathBuf::from("."), PathBuf::from);
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Builds the Serenade HTTP kernel with health and auth routes.
#[must_use]
pub fn locorealt_http_kernel(pool: PgPool) -> AsyncHttpKernel {
    let matcher = Arc::new(build_matcher());
    let pool = Arc::new(pool);
    AsyncHttpKernel::from_async_fn(move |request: &mut Request| {
        let matcher = Arc::clone(&matcher);
        let pool = Arc::clone(&pool);
        let method = request.method();
        let path = request.path().to_owned();
        let body = request.body().to_vec();
        let headers: Vec<(String, String)> = request
            .headers()
            .iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect();
        box_future(async move {
            let mut request = Request::new(method, path);
            for (name, value) in headers {
                request = request.with_header(name, value);
            }
            request = request.with_body(body);
            dispatch(&matcher, &pool, &mut request).await
        })
    })
}

fn build_matcher() -> UrlMatcher {
    let mut collection = RouteCollection::new();
    add_route(&mut collection, HEALTHZ_ROUTE, "/healthz", Method::Get);
    add_route(
        &mut collection,
        AUTH_REGISTER_ROUTE,
        "/v1/auth/register",
        Method::Post,
    );
    add_route(
        &mut collection,
        AUTH_LOGIN_ROUTE,
        "/v1/auth/login",
        Method::Post,
    );
    add_route(
        &mut collection,
        AUTH_LOGOUT_ROUTE,
        "/v1/auth/logout",
        Method::Post,
    );
    add_route(&mut collection, AUTH_ME_ROUTE, "/v1/auth/me", Method::Get);
    UrlMatcher::new(collection)
}

fn add_route(collection: &mut RouteCollection, name: &'static str, path: &str, method: Method) {
    collection
        .add(Route::with_method(name, path, method))
        .unwrap_or_else(|error| panic!("failed to register route {name}: {error}"));
}

async fn dispatch(
    matcher: &UrlMatcher,
    pool: &PgPool,
    request: &mut Request,
) -> Result<Response, serenade_http::HttpError> {
    attach_bearer(pool, request).await;
    let hit = matcher.match_request(request.method(), request.path())?;
    match hit.route_name() {
        HEALTHZ_ROUTE => Ok(healthz_response()),
        AUTH_REGISTER_ROUTE => Ok(handle_register(pool, request.body()).await),
        AUTH_LOGIN_ROUTE => Ok(handle_login(pool, request.body()).await),
        AUTH_LOGOUT_ROUTE => Ok(handle_logout(pool, request).await),
        AUTH_ME_ROUTE => Ok(handle_me(pool, request).await),
        other => Ok(Response::text(404, format!("no handler for route {other}"))),
    }
}

fn healthz_response() -> Response {
    Response::new(200)
        .with_header("content-type", "application/json")
        .with_body(health_json_body())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bind_address_default() {
        // SAFETY: isolate bind env for this unit test.
        unsafe {
            std::env::remove_var(BIND_ENV);
        }
        assert_eq!(bind_address(), DEFAULT_BIND);
    }
}
