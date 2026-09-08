//! Admin CRUD for countries, regions, and cities.

use locorealt_domain::{City, Country, Region};
use sqlx::PgPool;

use super::lookups::NamedLookupWrite;
use super::{map_fk_delete, map_unique};
use crate::PersistError;

/// Region create/update fields.
#[derive(Debug, Clone)]
pub struct RegionWrite {
    /// Parent country id.
    pub country_id: i64,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Public visibility.
    pub is_visible: bool,
}

/// City create/update fields.
#[derive(Debug, Clone)]
pub struct CityWrite {
    /// Parent region id.
    pub region_id: i64,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Public visibility.
    pub is_visible: bool,
}

/// Lists countries (including hidden).
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_countries(pool: &PgPool) -> Result<Vec<Country>, PersistError> {
    let rows: Vec<(i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, title, sort_order, is_visible FROM country ORDER BY sort_order, title",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, title, sort_order, is_visible)| Country {
            id,
            title,
            sort_order,
            is_visible,
        })
        .collect())
}

/// Gets one country.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_country(pool: &PgPool, id: i64) -> Result<Option<Country>, PersistError> {
    let row: Option<(i64, String, i32, bool)> =
        sqlx::query_as("SELECT id, title, sort_order, is_visible FROM country WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|(id, title, sort_order, is_visible)| Country {
        id,
        title,
        sort_order,
        is_visible,
    }))
}

/// Creates a country.
///
/// # Errors
///
/// Returns [`PersistError`] on insert failure.
pub async fn create_country(pool: &PgPool, write: &NamedLookupWrite) -> Result<i64, PersistError> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO country (title, sort_order, is_visible) VALUES ($1,$2,$3) RETURNING id",
    )
    .bind(&write.title)
    .bind(write.sort_order)
    .bind(write.is_visible)
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    Ok(row.0)
}

/// Updates a country.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn update_country(
    pool: &PgPool,
    id: i64,
    write: &NamedLookupWrite,
) -> Result<(), PersistError> {
    let result =
        sqlx::query("UPDATE country SET title=$1, sort_order=$2, is_visible=$3 WHERE id=$4")
            .bind(&write.title)
            .bind(write.sort_order)
            .bind(write.is_visible)
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_unique)?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("country not found".to_owned()));
    }
    Ok(())
}

/// Deletes a country when unused.
///
/// # Errors
///
/// Returns [`PersistError`] when missing or still referenced.
pub async fn delete_country(pool: &PgPool, id: i64) -> Result<(), PersistError> {
    let result = sqlx::query("DELETE FROM country WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| map_fk_delete(e, "country is still referenced"))?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("country not found".to_owned()));
    }
    Ok(())
}

/// Lists regions, optionally filtered by country.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_regions(
    pool: &PgPool,
    country_id: Option<i64>,
) -> Result<Vec<Region>, PersistError> {
    let rows: Vec<(i64, i64, String, i32, bool)> = if let Some(country_id) = country_id {
        sqlx::query_as(
            "SELECT id, country_id, title, sort_order, is_visible FROM region
             WHERE country_id = $1 ORDER BY sort_order, title",
        )
        .bind(country_id)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, country_id, title, sort_order, is_visible FROM region
             ORDER BY sort_order, title",
        )
        .fetch_all(pool)
        .await?
    };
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

/// Gets one region.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_region(pool: &PgPool, id: i64) -> Result<Option<Region>, PersistError> {
    let row: Option<(i64, i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, country_id, title, sort_order, is_visible FROM region WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(
        row.map(|(id, country_id, title, sort_order, is_visible)| Region {
            id,
            country_id,
            title,
            sort_order,
            is_visible,
        }),
    )
}

/// Creates a region.
///
/// # Errors
///
/// Returns [`PersistError`] when the country is missing or insert fails.
pub async fn create_region(pool: &PgPool, write: &RegionWrite) -> Result<i64, PersistError> {
    ensure_country(pool, write.country_id).await?;
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO region (country_id, title, sort_order, is_visible)
         VALUES ($1,$2,$3,$4) RETURNING id",
    )
    .bind(write.country_id)
    .bind(&write.title)
    .bind(write.sort_order)
    .bind(write.is_visible)
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    Ok(row.0)
}

/// Updates a region.
///
/// # Errors
///
/// Returns [`PersistError`] when missing or country invalid.
pub async fn update_region(
    pool: &PgPool,
    id: i64,
    write: &RegionWrite,
) -> Result<(), PersistError> {
    ensure_country(pool, write.country_id).await?;
    let result = sqlx::query(
        "UPDATE region SET country_id=$1, title=$2, sort_order=$3, is_visible=$4 WHERE id=$5",
    )
    .bind(write.country_id)
    .bind(&write.title)
    .bind(write.sort_order)
    .bind(write.is_visible)
    .bind(id)
    .execute(pool)
    .await
    .map_err(map_unique)?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("region not found".to_owned()));
    }
    Ok(())
}

/// Deletes a region when unused.
///
/// # Errors
///
/// Returns [`PersistError`] when missing or still referenced.
pub async fn delete_region(pool: &PgPool, id: i64) -> Result<(), PersistError> {
    let result = sqlx::query("DELETE FROM region WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| map_fk_delete(e, "region is still referenced"))?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("region not found".to_owned()));
    }
    Ok(())
}

/// Lists cities, optionally filtered by region.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_cities(pool: &PgPool, region_id: Option<i64>) -> Result<Vec<City>, PersistError> {
    let rows: Vec<(i64, i64, String, i32, bool)> = if let Some(region_id) = region_id {
        sqlx::query_as(
            "SELECT id, region_id, title, sort_order, is_visible FROM city
             WHERE region_id = $1 ORDER BY sort_order, title",
        )
        .bind(region_id)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, region_id, title, sort_order, is_visible FROM city
             ORDER BY sort_order, title",
        )
        .fetch_all(pool)
        .await?
    };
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

/// Gets one city.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_city(pool: &PgPool, id: i64) -> Result<Option<City>, PersistError> {
    let row: Option<(i64, i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, region_id, title, sort_order, is_visible FROM city WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(
        row.map(|(id, region_id, title, sort_order, is_visible)| City {
            id,
            region_id,
            title,
            sort_order,
            is_visible,
        }),
    )
}

/// Creates a city.
///
/// # Errors
///
/// Returns [`PersistError`] when the region is missing or insert fails.
pub async fn create_city(pool: &PgPool, write: &CityWrite) -> Result<i64, PersistError> {
    ensure_region(pool, write.region_id).await?;
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO city (region_id, title, sort_order, is_visible)
         VALUES ($1,$2,$3,$4) RETURNING id",
    )
    .bind(write.region_id)
    .bind(&write.title)
    .bind(write.sort_order)
    .bind(write.is_visible)
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    Ok(row.0)
}

/// Updates a city.
///
/// # Errors
///
/// Returns [`PersistError`] when missing or region invalid.
pub async fn update_city(pool: &PgPool, id: i64, write: &CityWrite) -> Result<(), PersistError> {
    ensure_region(pool, write.region_id).await?;
    let result = sqlx::query(
        "UPDATE city SET region_id=$1, title=$2, sort_order=$3, is_visible=$4 WHERE id=$5",
    )
    .bind(write.region_id)
    .bind(&write.title)
    .bind(write.sort_order)
    .bind(write.is_visible)
    .bind(id)
    .execute(pool)
    .await
    .map_err(map_unique)?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("city not found".to_owned()));
    }
    Ok(())
}

/// Deletes a city when unused.
///
/// # Errors
///
/// Returns [`PersistError`] when missing or still referenced.
pub async fn delete_city(pool: &PgPool, id: i64) -> Result<(), PersistError> {
    let result = sqlx::query("DELETE FROM city WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| map_fk_delete(e, "city is still referenced"))?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("city not found".to_owned()));
    }
    Ok(())
}

async fn ensure_country(pool: &PgPool, country_id: i64) -> Result<(), PersistError> {
    let exists: Option<(i64,)> = sqlx::query_as("SELECT id FROM country WHERE id = $1")
        .bind(country_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(PersistError::Invalid("country not found".to_owned()));
    }
    Ok(())
}

async fn ensure_region(pool: &PgPool, region_id: i64) -> Result<(), PersistError> {
    let exists: Option<(i64,)> = sqlx::query_as("SELECT id FROM region WHERE id = $1")
        .bind(region_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(PersistError::Invalid("region not found".to_owned()));
    }
    Ok(())
}
