//! Public geo lookups (regions by country, cities by region).

use locorealt_domain::{City, Region};
use sqlx::PgPool;

use crate::PersistError;

/// Lists visible regions for a country.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_regions_by_country(
    pool: &PgPool,
    country_id: i64,
) -> Result<Vec<Region>, PersistError> {
    let rows: Vec<(i64, i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, country_id, title, sort_order, is_visible
         FROM region
         WHERE country_id = $1 AND is_visible = TRUE
         ORDER BY sort_order, title",
    )
    .bind(country_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, country_id, title, sort_order, is_visible)| Region {
            id,
            country_id,
            title,
            sort_order,
            is_visible,
        })
        .collect())
}

/// Lists visible cities for a region.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_cities_by_region(
    pool: &PgPool,
    region_id: i64,
) -> Result<Vec<City>, PersistError> {
    let rows: Vec<(i64, i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, region_id, title, sort_order, is_visible
         FROM city
         WHERE region_id = $1 AND is_visible = TRUE
         ORDER BY sort_order, title",
    )
    .bind(region_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, region_id, title, sort_order, is_visible)| City {
            id,
            region_id,
            title,
            sort_order,
            is_visible,
        })
        .collect())
}
