//! Admin handlers for countries, regions, and cities.

use locorealt_persist::admin::{
    CityWrite, RegionWrite, create_city, create_country, create_region, delete_city,
    delete_country, delete_region, get_city, get_country, get_region, list_cities, list_countries,
    list_regions, update_city, update_country, update_region,
};
use serde::Deserialize;
use serenade_http::{Request, Response};
use sqlx::PgPool;

use super::{id_created, map_persist, no_content, parse_named_body, query_i64, require_admin};
use crate::response::{json_error, json_ok};

#[derive(Debug, Deserialize)]
struct RegionBody {
    country_id: i64,
    title: String,
    #[serde(default)]
    sort_order: i32,
    #[serde(default = "default_true")]
    is_visible: bool,
}

#[derive(Debug, Deserialize)]
struct CityBody {
    region_id: i64,
    title: String,
    #[serde(default)]
    sort_order: i32,
    #[serde(default = "default_true")]
    is_visible: bool,
}

const fn default_true() -> bool {
    true
}

/// `GET /v1/admin/countries`
pub async fn handle_countries_list(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match list_countries(pool).await {
        Ok(items) => json_ok(200, &items),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/admin/countries`
pub async fn handle_countries_create(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_named_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match create_country(pool, &write).await {
        Ok(id) => id_created(id),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/countries/{id}`
pub async fn handle_country_get(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match get_country(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "country not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/countries/{id}`
pub async fn handle_country_update(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_named_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match update_country(pool, id, &write).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/admin/countries/{id}`
pub async fn handle_country_delete(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match delete_country(pool, id).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/regions`
pub async fn handle_regions_list(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let country_id = query_i64(request, "country_id");
    match list_regions(pool, country_id).await {
        Ok(items) => json_ok(200, &items),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/admin/regions`
pub async fn handle_regions_create(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_region_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match create_region(pool, &write).await {
        Ok(id) => id_created(id),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/regions/{id}`
pub async fn handle_region_get(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match get_region(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "region not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/regions/{id}`
pub async fn handle_region_update(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_region_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match update_region(pool, id, &write).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/admin/regions/{id}`
pub async fn handle_region_delete(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match delete_region(pool, id).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/cities`
pub async fn handle_cities_list(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let region_id = query_i64(request, "region_id");
    match list_cities(pool, region_id).await {
        Ok(items) => json_ok(200, &items),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/admin/cities`
pub async fn handle_cities_create(pool: &PgPool, request: &Request) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_city_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match create_city(pool, &write).await {
        Ok(id) => id_created(id),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/admin/cities/{id}`
pub async fn handle_city_get(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match get_city(pool, id).await {
        Ok(Some(item)) => json_ok(200, &item),
        Ok(None) => json_error(404, "city not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/admin/cities/{id}`
pub async fn handle_city_update(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    let write = match parse_city_body(request) {
        Ok(write) => write,
        Err(resp) => return resp,
    };
    match update_city(pool, id, &write).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/admin/cities/{id}`
pub async fn handle_city_delete(pool: &PgPool, request: &Request, id: i64) -> Response {
    if let Err(resp) = require_admin(request) {
        return resp;
    }
    match delete_city(pool, id).await {
        Ok(()) => no_content(),
        Err(error) => map_persist(error),
    }
}

fn parse_region_body(request: &Request) -> Result<RegionWrite, Response> {
    let body: RegionBody =
        serde_json::from_slice(request.body()).map_err(|_| json_error(400, "invalid JSON body"))?;
    let title = body.title.trim();
    if title.is_empty() {
        return Err(json_error(400, "title is required"));
    }
    Ok(RegionWrite {
        country_id: body.country_id,
        title: title.to_owned(),
        sort_order: body.sort_order,
        is_visible: body.is_visible,
    })
}

fn parse_city_body(request: &Request) -> Result<CityWrite, Response> {
    let body: CityBody =
        serde_json::from_slice(request.body()).map_err(|_| json_error(400, "invalid JSON body"))?;
    let title = body.title.trim();
    if title.is_empty() {
        return Err(json_error(400, "title is required"));
    }
    Ok(CityWrite {
        region_id: body.region_id,
        title: title.to_owned(),
        sort_order: body.sort_order,
        is_visible: body.is_visible,
    })
}
