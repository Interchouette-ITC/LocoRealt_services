//! Auth persistence: users, password verify, opaque sessions.

use std::fmt::Write as _;

use argon2::{Argon2, PasswordHash, PasswordVerifier};
use password_hash::{PasswordHasher, SaltString};
use rand_core::OsRng;
use sha2::{Digest, Sha256};
use sqlx::postgres::PgPool;
use uuid::Uuid;

use crate::PersistError;

/// Default session lifetime (30 days).
pub const SESSION_TTL_SECS: i64 = 60 * 60 * 24 * 30;

/// Row loaded for authentication and `/v1/auth/me`.
#[derive(Debug, Clone)]
pub struct AuthUser {
    /// User id.
    pub id: Uuid,
    /// Email (login).
    pub email: String,
    /// Password PHC string.
    pub password_hash: String,
    /// First name.
    pub first_name: String,
    /// Last name.
    pub last_name: String,
    /// Phone number.
    pub phone: String,
    /// Role names.
    pub roles: Vec<String>,
}

/// Hashes a password with Argon2id.
///
/// # Errors
///
/// Returns [`PersistError::PasswordHash`] when hashing fails.
pub fn hash_password(password: &str) -> Result<String, PersistError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| PersistError::PasswordHash(error.to_string()))
}

/// Verifies `password` against a PHC `password_hash`.
#[must_use]
pub fn verify_password(password: &str, password_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(password_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// Hex-encoded SHA-256 digest of a raw bearer token (stored form).
#[must_use]
pub fn token_hash(raw_token: &str) -> String {
    let digest = Sha256::digest(raw_token.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Loads a user by email including roles.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn find_user_by_email(
    pool: &PgPool,
    email: &str,
) -> Result<Option<AuthUser>, PersistError> {
    let row: Option<AuthUserRow> = sqlx::query_as(
        "SELECT id, email, password_hash, first_name, last_name, phone
         FROM app_user WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let roles = load_roles(pool, row.id).await?;
    Ok(Some(row.into_auth_user(roles)))
}

/// Loads a user by id including roles.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn find_user_by_id(pool: &PgPool, id: Uuid) -> Result<Option<AuthUser>, PersistError> {
    let row: Option<AuthUserRow> = sqlx::query_as(
        "SELECT id, email, password_hash, first_name, last_name, phone
         FROM app_user WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let roles = load_roles(pool, row.id).await?;
    Ok(Some(row.into_auth_user(roles)))
}

/// Registers a new user with the `User` role.
///
/// # Errors
///
/// Returns [`PersistError`] when hashing or insert fails (including unique email).
pub async fn register_user(
    pool: &PgPool,
    email: &str,
    password: &str,
    first_name: &str,
    last_name: &str,
    phone: &str,
) -> Result<AuthUser, PersistError> {
    let password_hash = hash_password(password)?;
    let user_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO app_user (id, email, password_hash, first_name, last_name, phone, email_confirmed)
         VALUES ($1, $2, $3, $4, $5, $6, FALSE)",
    )
    .bind(user_id)
    .bind(email)
    .bind(&password_hash)
    .bind(first_name)
    .bind(last_name)
    .bind(phone)
    .execute(pool)
    .await?;

    sqlx::query(
        "INSERT INTO user_role (user_id, role_id)
         SELECT $1, id FROM role WHERE name = 'User'
         ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .execute(pool)
    .await?;

    find_user_by_id(pool, user_id)
        .await?
        .ok_or_else(|| PersistError::PasswordHash("user missing after insert".to_owned()))
}

/// Creates an opaque session and returns `(raw_token, expires_at)`.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on insert failure.
pub async fn create_session(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<(String, chrono::DateTime<chrono::Utc>), PersistError> {
    let raw = Uuid::new_v4().to_string();
    let hash = token_hash(&raw);
    let expires_at = chrono::Utc::now() + chrono::Duration::seconds(SESSION_TTL_SECS);
    sqlx::query(
        "INSERT INTO auth_session (user_id, token_hash, expires_at)
         VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(hash)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok((raw, expires_at))
}

/// Resolves an active session from a raw bearer token.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn resolve_session(
    pool: &PgPool,
    raw_token: &str,
) -> Result<Option<AuthUser>, PersistError> {
    let hash = token_hash(raw_token);
    let row: Option<(Uuid,)> = sqlx::query_as(
        "SELECT user_id FROM auth_session
         WHERE token_hash = $1
           AND revoked_at IS NULL
           AND expires_at > NOW()",
    )
    .bind(hash)
    .fetch_optional(pool)
    .await?;
    let Some((user_id,)) = row else {
        return Ok(None);
    };
    find_user_by_id(pool, user_id).await
}

/// Revokes the session for `raw_token` when present.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on update failure.
pub async fn revoke_session(pool: &PgPool, raw_token: &str) -> Result<(), PersistError> {
    let hash = token_hash(raw_token);
    sqlx::query(
        "UPDATE auth_session SET revoked_at = NOW()
         WHERE token_hash = $1 AND revoked_at IS NULL",
    )
    .bind(hash)
    .execute(pool)
    .await?;
    Ok(())
}

async fn load_roles(pool: &PgPool, user_id: Uuid) -> Result<Vec<String>, PersistError> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT r.name FROM role r
         INNER JOIN user_role ur ON ur.role_id = r.id
         WHERE ur.user_id = $1
         ORDER BY r.name",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(name,)| name).collect())
}

#[derive(sqlx::FromRow)]
struct AuthUserRow {
    id: Uuid,
    email: String,
    password_hash: String,
    first_name: String,
    last_name: String,
    phone: String,
}

impl AuthUserRow {
    fn into_auth_user(self, roles: Vec<String>) -> AuthUser {
        AuthUser {
            id: self.id,
            email: self.email,
            password_hash: self.password_hash,
            first_name: self.first_name,
            last_name: self.last_name,
            phone: self.phone,
            roles,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_round_trip() {
        let hash = hash_password("secret-pass").expect("hash");
        assert!(verify_password("secret-pass", &hash));
        assert!(!verify_password("wrong", &hash));
    }

    #[test]
    fn token_hash_is_stable() {
        assert_eq!(token_hash("abc"), token_hash("abc"));
        assert_ne!(token_hash("abc"), token_hash("abd"));
        assert_eq!(token_hash("abc").len(), 64);
    }
}
