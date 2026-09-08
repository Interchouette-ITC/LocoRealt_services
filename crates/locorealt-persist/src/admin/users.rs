//! Admin user list and role assignment.

use sqlx::PgPool;
use uuid::Uuid;

use crate::PersistError;
use crate::catalog::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};

/// Allowed assignable role names.
const ALLOWED_ROLES: &[&str] = &["Admin", "Agent", "User"];

/// Admin user list row (no password).
#[derive(Debug, Clone, serde::Serialize)]
pub struct AdminUser {
    /// User id.
    pub id: Uuid,
    /// Email.
    pub email: String,
    /// First name.
    pub first_name: String,
    /// Last name.
    pub last_name: String,
    /// Phone.
    pub phone: String,
    /// Role names.
    pub roles: Vec<String>,
    /// Email confirmed flag.
    pub email_confirmed: bool,
}

/// Paginated users.
#[derive(Debug, Clone)]
pub struct AdminUserPage {
    /// Items.
    pub items: Vec<AdminUser>,
    /// Page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total.
    pub total_items: i64,
}

impl AdminUserPage {
    /// Total pages.
    #[must_use]
    pub const fn total_pages(&self) -> i64 {
        if self.total_items == 0 {
            return 1;
        }
        (self.total_items + self.page_size - 1) / self.page_size
    }
}

fn clamp_page(page: i64, page_size: i64) -> (i64, i64) {
    let page = if page < 1 { 1 } else { page };
    let page_size = page_size.clamp(1, MAX_PAGE_SIZE);
    let page_size = if page_size < 1 {
        DEFAULT_PAGE_SIZE
    } else {
        page_size
    };
    (page, page_size)
}

/// Lists users with roles.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_users(
    pool: &PgPool,
    page: i64,
    page_size: i64,
) -> Result<AdminUserPage, PersistError> {
    let (page, page_size) = clamp_page(page, page_size);
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*)::bigint FROM app_user")
        .fetch_one(pool)
        .await?;
    let rows: Vec<(Uuid, String, String, String, String, bool)> = sqlx::query_as(
        "SELECT id, email, first_name, last_name, phone, email_confirmed
         FROM app_user ORDER BY email LIMIT $1 OFFSET $2",
    )
    .bind(page_size)
    .bind((page - 1) * page_size)
    .fetch_all(pool)
    .await?;
    let mut items = Vec::with_capacity(rows.len());
    for (id, email, first_name, last_name, phone, email_confirmed) in rows {
        let roles = load_user_roles(pool, id).await?;
        items.push(AdminUser {
            id,
            email,
            first_name,
            last_name,
            phone,
            roles,
            email_confirmed,
        });
    }
    Ok(AdminUserPage {
        items,
        page,
        page_size,
        total_items: total.0,
    })
}

/// Gets one user.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_user(pool: &PgPool, id: Uuid) -> Result<Option<AdminUser>, PersistError> {
    let row: Option<(Uuid, String, String, String, String, bool)> = sqlx::query_as(
        "SELECT id, email, first_name, last_name, phone, email_confirmed FROM app_user WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some((id, email, first_name, last_name, phone, email_confirmed)) = row else {
        return Ok(None);
    };
    let roles = load_user_roles(pool, id).await?;
    Ok(Some(AdminUser {
        id,
        email,
        first_name,
        last_name,
        phone,
        roles,
        email_confirmed,
    }))
}

/// Replaces user roles by name (`Admin`, `Agent`, `User`).
///
/// # Errors
///
/// Returns [`PersistError::Invalid`] when a role name is unknown.
pub async fn replace_user_roles(
    pool: &PgPool,
    user_id: Uuid,
    role_names: &[String],
) -> Result<(), PersistError> {
    let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM app_user WHERE id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(PersistError::NotFound("user not found".to_owned()));
    }
    let mut role_ids = Vec::with_capacity(role_names.len());
    for name in role_names {
        if !ALLOWED_ROLES.iter().any(|allowed| allowed == name) {
            return Err(PersistError::Invalid(format!(
                "unknown role `{name}` (allowed: Admin, Agent, User)"
            )));
        }
        let row: Option<(i32,)> = sqlx::query_as("SELECT id FROM role WHERE name = $1")
            .bind(name)
            .fetch_optional(pool)
            .await?;
        let Some((id,)) = row else {
            return Err(PersistError::Invalid(format!("unknown role `{name}`")));
        };
        role_ids.push(id);
    }
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM user_role WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    for role_id in role_ids {
        sqlx::query(
            "INSERT INTO user_role (user_id, role_id) VALUES ($1,$2) ON CONFLICT DO NOTHING",
        )
        .bind(user_id)
        .bind(role_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

async fn load_user_roles(pool: &PgPool, user_id: Uuid) -> Result<Vec<String>, PersistError> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT r.name FROM role r
         INNER JOIN user_role ur ON ur.role_id = r.id
         WHERE ur.user_id = $1 ORDER BY r.name",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(n,)| n).collect())
}
