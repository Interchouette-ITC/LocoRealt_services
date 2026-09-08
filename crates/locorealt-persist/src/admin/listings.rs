//! Admin listing moderation list and patch.

use sqlx::PgPool;
use uuid::Uuid;

use crate::PersistError;
use crate::catalog::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};

/// Filters for admin listing moderation.
#[derive(Debug, Clone, Default)]
pub struct AdminListingFilter {
    /// Optional visibility filter.
    pub is_visible: Option<bool>,
    /// Optional status id filter.
    pub listing_status_id: Option<i64>,
    /// Optional category id filter.
    pub category_id: Option<i64>,
    /// Title search (`ILIKE`).
    pub q: Option<String>,
    /// 1-based page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
}

impl AdminListingFilter {
    /// Clamps page bounds.
    #[must_use]
    pub const fn normalized(mut self) -> Self {
        if self.page < 1 {
            self.page = 1;
        }
        if self.page_size < 1 {
            self.page_size = DEFAULT_PAGE_SIZE;
        }
        if self.page_size > MAX_PAGE_SIZE {
            self.page_size = MAX_PAGE_SIZE;
        }
        self
    }

    /// SQL offset.
    #[must_use]
    pub const fn offset(&self) -> i64 {
        (self.page - 1) * self.page_size
    }
}

/// Admin listing moderation row.
#[derive(Debug, Clone, serde::Serialize)]
pub struct AdminListingItem {
    /// Listing id.
    pub id: i64,
    /// Title.
    pub title: String,
    /// Owner user id.
    pub user_id: Option<Uuid>,
    /// Visibility.
    pub is_visible: bool,
    /// Listing status id.
    pub listing_status_id: i64,
    /// Listing status title.
    pub listing_status_title: String,
    /// Category id.
    pub category_id: i64,
    /// Category title.
    pub category_title: String,
    /// Price decimal string.
    pub price: String,
    /// Created at (RFC3339).
    pub created_at: String,
}

/// Paginated admin listings.
#[derive(Debug, Clone)]
pub struct AdminListingPage {
    /// Items.
    pub items: Vec<AdminListingItem>,
    /// Page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total.
    pub total_items: i64,
}

impl AdminListingPage {
    /// Total pages.
    #[must_use]
    pub const fn total_pages(&self) -> i64 {
        if self.total_items == 0 {
            return 1;
        }
        (self.total_items + self.page_size - 1) / self.page_size
    }
}

/// Partial listing moderation update.
#[derive(Debug, Clone)]
pub struct AdminListingPatch {
    /// Optional visibility.
    pub is_visible: Option<bool>,
    /// Optional status id.
    pub listing_status_id: Option<i64>,
}

/// Lists listings for moderation (includes hidden).
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_admin_listings(
    pool: &PgPool,
    filter: AdminListingFilter,
) -> Result<AdminListingPage, PersistError> {
    let filter = filter.normalized();
    let q_pattern = filter.q.as_ref().map(|q| format!("%{q}%"));

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*)::bigint FROM listing l
         WHERE ($1::boolean IS NULL OR l.is_visible = $1)
           AND ($2::bigint IS NULL OR l.listing_status_id = $2)
           AND ($3::bigint IS NULL OR l.category_id = $3)
           AND ($4::text IS NULL OR l.title ILIKE $4)",
    )
    .bind(filter.is_visible)
    .bind(filter.listing_status_id)
    .bind(filter.category_id)
    .bind(q_pattern.as_deref())
    .fetch_one(pool)
    .await?;

    let rows: Vec<AdminListingRow> = sqlx::query_as(
        "SELECT l.id, l.title, l.user_id, l.is_visible, l.listing_status_id, ls.title AS listing_status_title,
                l.category_id, c.title AS category_title, l.price::text AS price, l.created_at
         FROM listing l
         INNER JOIN listing_status ls ON ls.id = l.listing_status_id
         INNER JOIN category c ON c.id = l.category_id
         WHERE ($1::boolean IS NULL OR l.is_visible = $1)
           AND ($2::bigint IS NULL OR l.listing_status_id = $2)
           AND ($3::bigint IS NULL OR l.category_id = $3)
           AND ($4::text IS NULL OR l.title ILIKE $4)
         ORDER BY l.created_at DESC
         LIMIT $5 OFFSET $6",
    )
    .bind(filter.is_visible)
    .bind(filter.listing_status_id)
    .bind(filter.category_id)
    .bind(q_pattern.as_deref())
    .bind(filter.page_size)
    .bind(filter.offset())
    .fetch_all(pool)
    .await?;

    Ok(AdminListingPage {
        items: rows.into_iter().map(AdminListingItem::from).collect(),
        page: filter.page,
        page_size: filter.page_size,
        total_items: total.0,
    })
}

/// Patches listing visibility and/or status.
///
/// # Errors
///
/// Returns [`PersistError`] when the listing or status is missing, or no field is set.
pub async fn patch_admin_listing(
    pool: &PgPool,
    id: i64,
    patch: &AdminListingPatch,
) -> Result<(), PersistError> {
    if patch.is_visible.is_none() && patch.listing_status_id.is_none() {
        return Err(PersistError::Invalid(
            "at least one of is_visible or listing_status_id is required".to_owned(),
        ));
    }
    if let Some(status_id) = patch.listing_status_id {
        let exists: Option<(i64,)> = sqlx::query_as("SELECT id FROM listing_status WHERE id = $1")
            .bind(status_id)
            .fetch_optional(pool)
            .await?;
        if exists.is_none() {
            return Err(PersistError::Invalid("listing_status not found".to_owned()));
        }
    }
    let result = sqlx::query(
        "UPDATE listing SET
            is_visible = COALESCE($1, is_visible),
            listing_status_id = COALESCE($2, listing_status_id),
            updated_at = NOW()
         WHERE id = $3",
    )
    .bind(patch.is_visible)
    .bind(patch.listing_status_id)
    .bind(id)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("listing not found".to_owned()));
    }
    Ok(())
}

#[derive(sqlx::FromRow)]
struct AdminListingRow {
    id: i64,
    title: String,
    user_id: Option<Uuid>,
    is_visible: bool,
    listing_status_id: i64,
    listing_status_title: String,
    category_id: i64,
    category_title: String,
    price: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<AdminListingRow> for AdminListingItem {
    fn from(row: AdminListingRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            user_id: row.user_id,
            is_visible: row.is_visible,
            listing_status_id: row.listing_status_id,
            listing_status_title: row.listing_status_title,
            category_id: row.category_id,
            category_title: row.category_title,
            price: row.price,
            created_at: row.created_at.to_rfc3339(),
        }
    }
}
