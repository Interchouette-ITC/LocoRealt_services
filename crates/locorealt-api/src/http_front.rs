//! Serenade `AsyncHttpKernel` front for `LocoRealt_services`.

use std::path::PathBuf;
use std::sync::Arc;

use serenade_http::{
    AsyncHttpKernel, Method, Request, Response, Route, RouteCollection, UrlMatcher, box_future,
};
use serenade_translation::{Locale, Translator};
use sqlx::PgPool;

use crate::admin::dispatch_admin;
use crate::admin_routes;
use crate::auth::{attach_bearer, handle_login, handle_logout, handle_me, handle_register};
use crate::geo::{handle_geo_cities, handle_geo_regions};
use crate::health::health_json_body;
use crate::i18n::{I18nState, handle_catalogue_get, handle_locale_put};
use crate::listings::{handle_listing_detail, handle_listings_list};
use crate::lookups::handle_lookups;
use crate::me_listings::{
    handle_me_listings_create, handle_me_listings_delete, handle_me_listings_duplicate,
    handle_me_listings_get, handle_me_listings_image_add, handle_me_listings_image_delete,
    handle_me_listings_list, handle_me_listings_update,
};
use crate::openapi::openapi_json_response;

/// Environment variable for the API listen address.
pub const BIND_ENV: &str = "LOCOREALT_BIND";

/// Default bind address.
pub const DEFAULT_BIND: &str = "127.0.0.1:8081";

const HEALTHZ_ROUTE: &str = "healthz";
const OPENAPI_ROUTE: &str = "openapi";
const AUTH_REGISTER_ROUTE: &str = "auth_register";
const AUTH_LOGIN_ROUTE: &str = "auth_login";
const AUTH_LOGOUT_ROUTE: &str = "auth_logout";
const AUTH_ME_ROUTE: &str = "auth_me";
const LISTINGS_LIST_ROUTE: &str = "listings_list";
const LISTINGS_DETAIL_ROUTE: &str = "listings_detail";
const LOOKUPS_ROUTE: &str = "lookups";
const GEO_REGIONS_ROUTE: &str = "geo_regions";
const GEO_CITIES_ROUTE: &str = "geo_cities";
const ME_LISTINGS_LIST_ROUTE: &str = "me_listings_list";
const ME_LISTINGS_CREATE_ROUTE: &str = "me_listings_create";
const ME_LISTINGS_GET_ROUTE: &str = "me_listings_get";
const ME_LISTINGS_UPDATE_ROUTE: &str = "me_listings_update";
const ME_LISTINGS_DELETE_ROUTE: &str = "me_listings_delete";
const ME_LISTINGS_DUPLICATE_ROUTE: &str = "me_listings_duplicate";
const ME_LISTINGS_IMAGE_ADD_ROUTE: &str = "me_listings_image_add";
const ME_LISTINGS_IMAGE_DELETE_ROUTE: &str = "me_listings_image_delete";
const I18N_CATALOGUE_ROUTE: &str = "i18n_catalogue";
const I18N_LOCALE_ROUTE: &str = "i18n_locale";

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

/// Loads i18n state from `product_root/translations`.
///
/// # Panics
///
/// Panics when the `ru` locale tag cannot be constructed (should not happen).
#[must_use]
pub fn load_i18n_state(product_root: &std::path::Path) -> I18nState {
    let translations = product_root.join(locorealt::TRANSLATIONS_DIR);
    let mut translator = Translator::new(Locale::new("ru").expect("ru"))
        .with_fallbacks(vec![Locale::new("ru").expect("ru")]);
    let _ = translator.load_path(&translations);
    I18nState::load(&translations, Arc::new(translator)).expect("i18n catalogues")
}

/// Builds the Serenade HTTP kernel with health, auth, and public catalog routes.
#[must_use]
pub fn locorealt_http_kernel(pool: PgPool) -> AsyncHttpKernel {
    let i18n = load_i18n_state(&product_root());
    locorealt_http_kernel_with_i18n(pool, i18n)
}

/// Builds the HTTP kernel with an explicit i18n state (boot path).
#[must_use]
pub fn locorealt_http_kernel_with_i18n(pool: PgPool, i18n: I18nState) -> AsyncHttpKernel {
    let matcher = Arc::new(build_matcher());
    let pool = Arc::new(pool);
    let i18n = Arc::new(i18n);
    AsyncHttpKernel::from_async_fn(move |request: &mut Request| {
        let matcher = Arc::clone(&matcher);
        let pool = Arc::clone(&pool);
        let i18n = Arc::clone(&i18n);
        let method = request.method();
        let path = request.path().to_owned();
        let query = request.query().map(str::to_owned);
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
            if let Some(query) = query {
                request = request.with_query(query);
            }
            request = request.with_body(body);
            let _locale = i18n.negotiator.apply(&mut request);
            dispatch(&matcher, &pool, &i18n, &mut request).await
        })
    })
}

fn build_matcher() -> UrlMatcher {
    let mut collection = RouteCollection::new();
    add_route(&mut collection, HEALTHZ_ROUTE, "/healthz", Method::Get);
    add_route(&mut collection, OPENAPI_ROUTE, "/openapi.json", Method::Get);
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
    add_route(
        &mut collection,
        LISTINGS_LIST_ROUTE,
        "/v1/listings",
        Method::Get,
    );
    add_route(
        &mut collection,
        LISTINGS_DETAIL_ROUTE,
        "/v1/listings/{id}",
        Method::Get,
    );
    add_route(&mut collection, LOOKUPS_ROUTE, "/v1/lookups", Method::Get);
    register_i18n_routes(&mut collection);
    add_route(
        &mut collection,
        GEO_REGIONS_ROUTE,
        "/v1/geo/regions",
        Method::Get,
    );
    add_route(
        &mut collection,
        GEO_CITIES_ROUTE,
        "/v1/geo/cities",
        Method::Get,
    );
    add_route(
        &mut collection,
        ME_LISTINGS_LIST_ROUTE,
        "/v1/me/listings",
        Method::Get,
    );
    add_route(
        &mut collection,
        ME_LISTINGS_CREATE_ROUTE,
        "/v1/me/listings",
        Method::Post,
    );
    add_route(
        &mut collection,
        ME_LISTINGS_DUPLICATE_ROUTE,
        "/v1/me/listings/{id}/duplicate",
        Method::Post,
    );
    add_route(
        &mut collection,
        ME_LISTINGS_IMAGE_ADD_ROUTE,
        "/v1/me/listings/{id}/images",
        Method::Post,
    );
    add_route(
        &mut collection,
        ME_LISTINGS_IMAGE_DELETE_ROUTE,
        "/v1/me/listings/{id}/images/{image_id}",
        Method::Delete,
    );
    add_route(
        &mut collection,
        ME_LISTINGS_GET_ROUTE,
        "/v1/me/listings/{id}",
        Method::Get,
    );
    add_route(
        &mut collection,
        ME_LISTINGS_UPDATE_ROUTE,
        "/v1/me/listings/{id}",
        Method::Put,
    );
    add_route(
        &mut collection,
        ME_LISTINGS_DELETE_ROUTE,
        "/v1/me/listings/{id}",
        Method::Delete,
    );
    admin_routes::register_routes(&mut collection);
    UrlMatcher::new(collection)
}

fn register_i18n_routes(collection: &mut RouteCollection) {
    add_route(
        collection,
        I18N_CATALOGUE_ROUTE,
        "/v1/i18n/{locale}",
        Method::Get,
    );
    add_route(
        collection,
        I18N_LOCALE_ROUTE,
        "/v1/i18n/locale",
        Method::Put,
    );
}

fn add_route(collection: &mut RouteCollection, name: &'static str, path: &str, method: Method) {
    collection
        .add(Route::with_method(name, path, method))
        .unwrap_or_else(|error| panic!("failed to register route {name}: {error}"));
}

async fn dispatch(
    matcher: &UrlMatcher,
    pool: &PgPool,
    i18n: &I18nState,
    request: &mut Request,
) -> Result<Response, serenade_http::HttpError> {
    attach_bearer(pool, request).await;
    let hit = matcher.match_request(request.method(), request.path())?;
    match hit.route_name() {
        HEALTHZ_ROUTE => Ok(healthz_response()),
        OPENAPI_ROUTE => Ok(openapi_json_response()),
        AUTH_REGISTER_ROUTE => Ok(handle_register(pool, request.body()).await),
        AUTH_LOGIN_ROUTE => Ok(handle_login(pool, request.body()).await),
        AUTH_LOGOUT_ROUTE => Ok(handle_logout(pool, request).await),
        AUTH_ME_ROUTE => Ok(handle_me(pool, request).await),
        LISTINGS_LIST_ROUTE => Ok(handle_listings_list(pool, request).await),
        LISTINGS_DETAIL_ROUTE => {
            let id = parse_i64_param(hit.parameters().get("id").map(String::as_str))?;
            Ok(handle_listing_detail(pool, id).await)
        }
        LOOKUPS_ROUTE => Ok(handle_lookups(pool).await),
        I18N_CATALOGUE_ROUTE => {
            let locale = hit.parameters().get("locale").map_or("", String::as_str);
            Ok(handle_catalogue_get(i18n, request, locale))
        }
        I18N_LOCALE_ROUTE => Ok(handle_locale_put(i18n, request.body())),
        GEO_REGIONS_ROUTE => Ok(handle_geo_regions(pool, request).await),
        GEO_CITIES_ROUTE => Ok(handle_geo_cities(pool, request).await),
        ME_LISTINGS_LIST_ROUTE => Ok(handle_me_listings_list(pool, request).await),
        ME_LISTINGS_CREATE_ROUTE => Ok(handle_me_listings_create(pool, request).await),
        ME_LISTINGS_GET_ROUTE => {
            let id = parse_i64_param(hit.parameters().get("id").map(String::as_str))?;
            Ok(handle_me_listings_get(pool, request, id).await)
        }
        ME_LISTINGS_UPDATE_ROUTE => {
            let id = parse_i64_param(hit.parameters().get("id").map(String::as_str))?;
            Ok(handle_me_listings_update(pool, request, id).await)
        }
        ME_LISTINGS_DELETE_ROUTE => {
            let id = parse_i64_param(hit.parameters().get("id").map(String::as_str))?;
            Ok(handle_me_listings_delete(pool, request, id).await)
        }
        ME_LISTINGS_DUPLICATE_ROUTE => {
            let id = parse_i64_param(hit.parameters().get("id").map(String::as_str))?;
            Ok(handle_me_listings_duplicate(pool, request, id).await)
        }
        ME_LISTINGS_IMAGE_ADD_ROUTE => {
            let id = parse_i64_param(hit.parameters().get("id").map(String::as_str))?;
            Ok(handle_me_listings_image_add(pool, request, id).await)
        }
        ME_LISTINGS_IMAGE_DELETE_ROUTE => {
            let id = parse_i64_param(hit.parameters().get("id").map(String::as_str))?;
            let image_id = parse_i64_param(hit.parameters().get("image_id").map(String::as_str))?;
            Ok(handle_me_listings_image_delete(pool, request, id, image_id).await)
        }
        other if other.starts_with("admin_") => {
            Ok(dispatch_admin(other, pool, request, hit.parameters()).await)
        }
        other => Ok(Response::text(404, format!("no handler for route {other}"))),
    }
}

fn parse_i64_param(raw: Option<&str>) -> Result<i64, serenade_http::HttpError> {
    raw.and_then(|value| value.parse().ok())
        .ok_or_else(|| serenade_http::HttpError::bad_request("invalid id"))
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

    #[tokio::test]
    async fn openapi_route_serves_json() {
        let mut request = Request::new(Method::Get, "/openapi.json");
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy("postgres://locorealt:locorealt@127.0.0.1:5434/locorealt")
            .expect("lazy pool");
        let i18n = load_i18n_state(&product_root());
        let resp = dispatch(&build_matcher(), &pool, &i18n, &mut request)
            .await
            .expect("ok");
        assert_eq!(resp.status(), 200);
        assert!(
            resp.body_str()
                .is_some_and(|body| body.contains("LocoRealt_services"))
        );
    }

    #[tokio::test]
    async fn i18n_catalogue_route() {
        let mut request = Request::new(Method::Get, "/v1/i18n/ru").with_query("domain=shop");
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy("postgres://locorealt:locorealt@127.0.0.1:5434/locorealt")
            .expect("lazy pool");
        let i18n = load_i18n_state(&product_root());
        let resp = dispatch(&build_matcher(), &pool, &i18n, &mut request)
            .await
            .expect("ok");
        assert_eq!(resp.status(), 200);
        assert!(resp.body_str().is_some_and(|b| b.contains("navCatalog")));
    }
}
