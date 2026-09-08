//! Postgres persistence for `LocoRealt_services` (`SQLx` migrations).

use sqlx::postgres::{PgPool, PgPoolOptions};

/// Persistence / migrate errors.
#[derive(Debug, thiserror::Error)]
pub enum PersistError {
    /// `DATABASE_URL` is missing.
    #[error("DATABASE_URL is not set")]
    MissingDatabaseUrl,
    /// Database connectivity or query failure.
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    /// Migration runner failure.
    #[error(transparent)]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

/// Applies embedded `SQLx` migrations against the given pool.
///
/// # Errors
///
/// Returns [`PersistError::Migrate`] when migration execution fails.
pub async fn migrate(pool: &PgPool) -> Result<(), PersistError> {
    sqlx::migrate!().run(pool).await?;
    Ok(())
}

/// Opens a Postgres pool from `DATABASE_URL`.
///
/// # Errors
///
/// Returns [`PersistError::MissingDatabaseUrl`] when the env var is unset, or
/// [`PersistError::Sqlx`] when the connection fails.
pub async fn pool_from_env() -> Result<PgPool, PersistError> {
    let url = std::env::var("DATABASE_URL").map_err(|_| PersistError::MissingDatabaseUrl)?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;
    Ok(pool)
}

/// Applies migrations using `DATABASE_URL`.
///
/// # Errors
///
/// Returns [`PersistError`] when the pool cannot open or migrations fail.
pub async fn migrate_from_env() -> Result<(), PersistError> {
    let pool = pool_from_env().await?;
    migrate(&pool).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn pool_from_env_requires_database_url() {
        // SAFETY: test isolates DATABASE_URL for this assertion.
        unsafe {
            std::env::remove_var("DATABASE_URL");
        }
        let err = pool_from_env().await.expect_err("missing url");
        assert!(matches!(err, PersistError::MissingDatabaseUrl));
    }
}
