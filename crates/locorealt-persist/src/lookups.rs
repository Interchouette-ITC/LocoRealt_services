//! Public lookup tables for filters and forms.

use locorealt_domain::{Category, Country, ListingStatus, ListingType, SubCategory};
use serde::Serialize;
use sqlx::PgPool;

use crate::PersistError;

/// Category with nested visible sub-categories.
#[derive(Debug, Clone, Serialize)]
pub struct CategoryLookup {
    /// Category id.
    pub id: i64,
    /// Display title.
    pub title: String,
    /// Sort order ascending.
    pub sort_order: i32,
    /// Nested sub-categories.
    pub sub_categories: Vec<SubCategory>,
}

/// All public lookups in one payload.
#[derive(Debug, Clone)]
pub struct Lookups {
    /// Categories with nested sub-categories.
    pub categories: Vec<CategoryLookup>,
    /// Listing types.
    pub listing_types: Vec<ListingType>,
    /// Listing statuses.
    pub listing_statuses: Vec<ListingStatus>,
    /// Countries.
    pub countries: Vec<Country>,
}

/// Loads visible public lookup tables.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn load_lookups(pool: &PgPool) -> Result<Lookups, PersistError> {
    let categories = load_categories(pool).await?;
    let sub_categories = load_sub_categories(pool).await?;
    let listing_types = load_listing_types(pool).await?;
    let listing_statuses = load_listing_statuses(pool).await?;
    let countries = load_countries(pool).await?;

    let categories = categories
        .into_iter()
        .map(|category| {
            let nested: Vec<SubCategory> = sub_categories
                .iter()
                .filter(|sub| sub.category_id == category.id)
                .cloned()
                .collect();
            CategoryLookup {
                id: category.id,
                title: category.title,
                sort_order: category.sort_order,
                sub_categories: nested,
            }
        })
        .collect();

    Ok(Lookups {
        categories,
        listing_types,
        listing_statuses,
        countries,
    })
}

async fn load_categories(pool: &PgPool) -> Result<Vec<Category>, PersistError> {
    let rows: Vec<(i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, title, sort_order, is_visible
         FROM category
         WHERE is_visible = TRUE
         ORDER BY sort_order, title",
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

async fn load_sub_categories(pool: &PgPool) -> Result<Vec<SubCategory>, PersistError> {
    let rows: Vec<(i64, i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, category_id, title, sort_order, is_visible
         FROM sub_category
         WHERE is_visible = TRUE
         ORDER BY sort_order, title",
    )
    .fetch_all(pool)
    .await?;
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

async fn load_listing_types(pool: &PgPool) -> Result<Vec<ListingType>, PersistError> {
    let rows: Vec<(i32, String, i32, bool)> = sqlx::query_as(
        "SELECT id, title, sort_order, is_visible
         FROM listing_type
         WHERE is_visible = TRUE
         ORDER BY sort_order, title",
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

async fn load_listing_statuses(pool: &PgPool) -> Result<Vec<ListingStatus>, PersistError> {
    let rows: Vec<(i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, title, sort_order, is_visible
         FROM listing_status
         WHERE is_visible = TRUE
         ORDER BY sort_order, title",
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

async fn load_countries(pool: &PgPool) -> Result<Vec<Country>, PersistError> {
    let rows: Vec<(i64, String, i32, bool)> = sqlx::query_as(
        "SELECT id, title, sort_order, is_visible
         FROM country
         WHERE is_visible = TRUE
         ORDER BY sort_order, title",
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
