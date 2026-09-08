//! Public geo handlers (`/v1/geo/*`).

use locorealt_persist::PersistError;
use locorealt_persist::geo::{list_cities_by_region, list_regions_by_country};
use serenade_http::{Request, Response};
use sqlx::PgPool;

use crate::listen::QUERY_STRING_HEADER;
use crate::response::{json_error, json_ok};

/// `GET /v1/geo/regions?country_id=`
pub async fn handle_geo_regions(pool: &PgPool, request: &Request) -> Response {
    let country_id = match required_i64_query(request, "country_id") {
        Ok(id) => id,
        Err(message) => return json_error(400, message),
    };
    match list_regions_by_country(pool, country_id).await {
        Ok(regions) => json_ok(200, &regions),
        Err(error) => persist_error(&error),
    }
}

/// `GET /v1/geo/cities?region_id=`
pub async fn handle_geo_cities(pool: &PgPool, request: &Request) -> Response {
    let region_id = match required_i64_query(request, "region_id") {
        Ok(id) => id,
        Err(message) => return json_error(400, message),
    };
    match list_cities_by_region(pool, region_id).await {
        Ok(cities) => json_ok(200, &cities),
        Err(error) => persist_error(&error),
    }
}

fn required_i64_query(request: &Request, name: &str) -> Result<i64, &'static str> {
    let query = request.headers().get(QUERY_STRING_HEADER).unwrap_or("");
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let mut parts = pair.splitn(2, '=');
        let key = parts.next().unwrap_or("");
        let value = parts.next().unwrap_or("");
        if key == name {
            return value.parse().map_err(|_| "invalid integer query parameter");
        }
    }
    match name {
        "country_id" => Err("missing country_id"),
        "region_id" => Err("missing region_id"),
        _ => Err("missing required query parameter"),
    }
}

fn persist_error(error: &PersistError) -> Response {
    tracing::error!("persist error: {error}");
    json_error(500, "internal error")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serenade_http::Method;

    #[test]
    fn required_i64_query_reads_header() {
        let request = Request::new(Method::Get, "/v1/geo/regions")
            .with_header(QUERY_STRING_HEADER, "country_id=3");
        assert_eq!(required_i64_query(&request, "country_id").expect("ok"), 3);
    }
}
