//! Password hashing helpers for local seeds and auth.

use argon2::{Argon2, PasswordHasher};
use password_hash::SaltString;
use rand_core::OsRng;

use crate::PersistError;

/// Hashes a plaintext password with Argon2id.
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
