//! Admin CRUD for categories, sub-categories, listing types, and statuses.

use locorealt_domain::{Category, ListingStatus, ListingType, SubCategory};
use sqlx::PgPool;

use super::{map_fk_delete, map_unique};
use crate::PersistError;

/// Shared title / visibility write fields.
#[derive(Debug, Clone)]
pub struct NamedLookupWrite {
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Public visibility.
    pub is_visible: bool,
}

/// Sub-category create/update fields.
#[derive(Debug, Clone)]
pub struct SubCategoryWrite {
    /// Parent category id.
    pub category_id: i64,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Public visibility.
    pub is_visible: bool,
}

/// Lists all categories (including hidden).
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_categories(pool: &PgPool) -> Result<Vec<Category>, PersistError> {
    let rows: Vec<(i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, title, sort_order, is_visible FROM category ORDER BY sort_order, title",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, title, sort_order, is_visible)| Category {
            id,
            title,
            sort_order,
            is_visible,
        })
        .collect())
}

/// Gets one category.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_category(pool: &PgPool, id: i64) -> Result<Option<Category>, PersistError> {
    let row: Option<(i64, String, i32, bool)> =
        sqlx::query_as("SELECT id, title, sort_order, is_visible FROM category WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|(id, title, sort_order, is_visible)| Category {
        id,
        title,
        sort_order,
        is_visible,
    }))
}

/// Creates a category.
///
/// # Errors
///
/// Returns [`PersistError`] on insert failure.
pub async fn create_category(pool: &PgPool, write: &NamedLookupWrite) -> Result<i64, PersistError> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO category (title, sort_order, is_visible) VALUES ($1,$2,$3) RETURNING id",
    )
    .bind(&write.title)
    .bind(write.sort_order)
    .bind(write.is_visible)
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    Ok(row.0)
}

/// Updates a category.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn update_category(
    pool: &PgPool,
    id: i64,
    write: &NamedLookupWrite,
) -> Result<(), PersistError> {
    let result =
        sqlx::query("UPDATE category SET title=$1, sort_order=$2, is_visible=$3 WHERE id=$4")
            .bind(&write.title)
            .bind(write.sort_order)
            .bind(write.is_visible)
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_unique)?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("category not found".to_owned()));
    }
    Ok(())
}

/// Deletes a category when unused.
///
/// # Errors
///
/// Returns [`PersistError`] when missing or still referenced.
pub async fn delete_category(pool: &PgPool, id: i64) -> Result<(), PersistError> {
    let result = sqlx::query("DELETE FROM category WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| map_fk_delete(e, "category is still referenced"))?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("category not found".to_owned()));
    }
    Ok(())
}

/// Lists sub-categories, optionally filtered by category.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_sub_categories(
    pool: &PgPool,
    category_id: Option<i64>,
) -> Result<Vec<SubCategory>, PersistError> {
    let rows: Vec<(i64, i64, String, i32, bool)> = if let Some(category_id) = category_id {
        sqlx::query_as(
            "SELECT id, category_id, title, sort_order, is_visible FROM sub_category
             WHERE category_id = $1 ORDER BY sort_order, title",
        )
        .bind(category_id)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, category_id, title, sort_order, is_visible FROM sub_category
             ORDER BY sort_order, title",
        )
        .fetch_all(pool)
        .await?
    };
    Ok(rows
        .into_iter()
        .map(
            |(id, category_id, title, sort_order, is_visible)| SubCategory {
                id,
                category_id,
                title,
                sort_order,
                is_visible,
            },
        )
        .collect())
}

/// Gets one sub-category.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_sub_category(pool: &PgPool, id: i64) -> Result<Option<SubCategory>, PersistError> {
    let row: Option<(i64, i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, category_id, title, sort_order, is_visible FROM sub_category WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(
        |(id, category_id, title, sort_order, is_visible)| SubCategory {
            id,
            category_id,
            title,
            sort_order,
            is_visible,
        },
    ))
}

/// Creates a sub-category.
///
/// # Errors
///
/// Returns [`PersistError`] when the parent is missing or insert fails.
pub async fn create_sub_category(
    pool: &PgPool,
    write: &SubCategoryWrite,
) -> Result<i64, PersistError> {
    ensure_category(pool, write.category_id).await?;
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO sub_category (category_id, title, sort_order, is_visible)
         VALUES ($1,$2,$3,$4) RETURNING id",
    )
    .bind(write.category_id)
    .bind(&write.title)
    .bind(write.sort_order)
    .bind(write.is_visible)
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    Ok(row.0)
}

/// Updates a sub-category.
///
/// # Errors
///
/// Returns [`PersistError`] when missing or parent invalid.
pub async fn update_sub_category(
    pool: &PgPool,
    id: i64,
    write: &SubCategoryWrite,
) -> Result<(), PersistError> {
    ensure_category(pool, write.category_id).await?;
    let result = sqlx::query(
        "UPDATE sub_category SET category_id=$1, title=$2, sort_order=$3, is_visible=$4 WHERE id=$5",
    )
    .bind(write.category_id)
    .bind(&write.title)
    .bind(write.sort_order)
    .bind(write.is_visible)
    .bind(id)
    .execute(pool)
    .await
    .map_err(map_unique)?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("sub_category not found".to_owned()));
    }
    Ok(())
}

/// Deletes a sub-category when unused.
///
/// # Errors
///
/// Returns [`PersistError`] when missing or still referenced.
pub async fn delete_sub_category(pool: &PgPool, id: i64) -> Result<(), PersistError> {
    let result = sqlx::query("DELETE FROM sub_category WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| map_fk_delete(e, "sub_category is still referenced"))?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("sub_category not found".to_owned()));
    }
    Ok(())
}

/// Lists listing types (including hidden).
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_listing_types(pool: &PgPool) -> Result<Vec<ListingType>, PersistError> {
    let rows: Vec<(i32, String, i32, bool)> = sqlx::query_as(
        "SELECT id, title, sort_order, is_visible FROM listing_type ORDER BY sort_order, title",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, title, sort_order, is_visible)| ListingType {
            id,
            title,
            sort_order,
            is_visible,
        })
        .collect())
}

/// Gets one listing type.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_listing_type(pool: &PgPool, id: i32) -> Result<Option<ListingType>, PersistError> {
    let row: Option<(i32, String, i32, bool)> =
        sqlx::query_as("SELECT id, title, sort_order, is_visible FROM listing_type WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|(id, title, sort_order, is_visible)| ListingType {
        id,
        title,
        sort_order,
        is_visible,
    }))
}

/// Creates a listing type.
///
/// # Errors
///
/// Returns [`PersistError`] on insert failure.
pub async fn create_listing_type(
    pool: &PgPool,
    write: &NamedLookupWrite,
) -> Result<i32, PersistError> {
    let row: (i32,) = sqlx::query_as(
        "INSERT INTO listing_type (title, sort_order, is_visible) VALUES ($1,$2,$3) RETURNING id",
    )
    .bind(&write.title)
    .bind(write.sort_order)
    .bind(write.is_visible)
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    Ok(row.0)
}

/// Updates a listing type.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn update_listing_type(
    pool: &PgPool,
    id: i32,
    write: &NamedLookupWrite,
) -> Result<(), PersistError> {
    let result =
        sqlx::query("UPDATE listing_type SET title=$1, sort_order=$2, is_visible=$3 WHERE id=$4")
            .bind(&write.title)
            .bind(write.sort_order)
            .bind(write.is_visible)
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_unique)?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("listing_type not found".to_owned()));
    }
    Ok(())
}

/// Deletes a listing type when unused.
///
/// # Errors
///
/// Returns [`PersistError`] when missing or still referenced.
pub async fn delete_listing_type(pool: &PgPool, id: i32) -> Result<(), PersistError> {
    let result = sqlx::query("DELETE FROM listing_type WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| map_fk_delete(e, "listing_type is still referenced"))?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("listing_type not found".to_owned()));
    }
    Ok(())
}

/// Lists listing statuses (including hidden).
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_listing_statuses(pool: &PgPool) -> Result<Vec<ListingStatus>, PersistError> {
    let rows: Vec<(i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, title, sort_order, is_visible FROM listing_status ORDER BY sort_order, title",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, title, sort_order, is_visible)| ListingStatus {
            id,
            title,
            sort_order,
            is_visible,
        })
        .collect())
}

/// Gets one listing status.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_listing_status(
    pool: &PgPool,
    id: i64,
) -> Result<Option<ListingStatus>, PersistError> {
    let row: Option<(i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, title, sort_order, is_visible FROM listing_status WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(
        row.map(|(id, title, sort_order, is_visible)| ListingStatus {
            id,
            title,
            sort_order,
            is_visible,
        }),
    )
}

/// Creates a listing status.
///
/// # Errors
///
/// Returns [`PersistError`] on insert failure.
pub async fn create_listing_status(
    pool: &PgPool,
    write: &NamedLookupWrite,
) -> Result<i64, PersistError> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO listing_status (title, sort_order, is_visible) VALUES ($1,$2,$3) RETURNING id",
    )
    .bind(&write.title)
    .bind(write.sort_order)
    .bind(write.is_visible)
    .fetch_one(pool)
    .await
    .map_err(map_unique)?;
    Ok(row.0)
}

/// Updates a listing status.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn update_listing_status(
    pool: &PgPool,
    id: i64,
    write: &NamedLookupWrite,
) -> Result<(), PersistError> {
    let result =
        sqlx::query("UPDATE listing_status SET title=$1, sort_order=$2, is_visible=$3 WHERE id=$4")
            .bind(&write.title)
            .bind(write.sort_order)
            .bind(write.is_visible)
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_unique)?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound(
            "listing_status not found".to_owned(),
        ));
    }
    Ok(())
}

/// Deletes a listing status when unused.
///
/// # Errors
///
/// Returns [`PersistError`] when missing or still referenced.
pub async fn delete_listing_status(pool: &PgPool, id: i64) -> Result<(), PersistError> {
    let result = sqlx::query("DELETE FROM listing_status WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| map_fk_delete(e, "listing_status is still referenced"))?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound(
            "listing_status not found".to_owned(),
        ));
    }
    Ok(())
}

async fn ensure_category(pool: &PgPool, category_id: i64) -> Result<(), PersistError> {
    let exists: Option<(i64,)> = sqlx::query_as("SELECT id FROM category WHERE id = $1")
        .bind(category_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(PersistError::Invalid("category not found".to_owned()));
    }
    Ok(())
}
