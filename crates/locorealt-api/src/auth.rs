//! Auth HTTP handlers (`/v1/auth/*`) and bearer attach helper.

use locorealt_persist::PersistError;
use locorealt_persist::auth::{
    AuthUser, create_session, find_user_by_email, register_user, resolve_session, revoke_session,
    verify_password,
};
use serde::{Deserialize, Serialize};
use serenade_http::{Request, Response};
use serenade_security::{
    InMemoryUser, TOKEN_ATTRIBUTE, TokenInterface, UsernamePasswordToken, request_token,
};
use sqlx::PgPool;

use crate::response::{json_error, json_ok};

const MIN_PASSWORD_LEN: usize = 8;

/// Register request body.
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    /// Email (unique login).
    pub email: String,
    /// Password (min 8).
    pub password: String,
    /// First name.
    pub first_name: String,
    /// Last name.
    pub last_name: String,
    /// Phone number.
    #[serde(default)]
    pub phone: String,
}

/// Login request body.
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// Email.
    pub email: String,
    /// Password.
    pub password: String,
}

/// Bearer token response after register/login.
#[derive(Debug, Serialize)]
pub struct TokenResponse {
    /// Opaque bearer token.
    pub token: String,
    /// Always `Bearer`.
    pub token_type: &'static str,
    /// RFC3339 expiry.
    pub expires_at: String,
}

/// Current user profile.
#[derive(Debug, Serialize)]
pub struct MeResponse {
    /// User id.
    pub id: String,
    /// Email.
    pub email: String,
    /// First name.
    pub first_name: String,
    /// Last name.
    pub last_name: String,
    /// Phone number.
    pub phone: String,
    /// Role names.
    pub roles: Vec<String>,
}

/// Attaches a serenade-security token from `Authorization: Bearer …` when valid.
pub async fn attach_bearer(pool: &PgPool, request: &mut Request) {
    let Some(header) = request.headers().get("authorization") else {
        request
            .attributes_mut()
            .insert(TOKEN_ATTRIBUTE, UsernamePasswordToken::anonymous());
        return;
    };
    let Some(raw) = bearer_value(header) else {
        request
            .attributes_mut()
            .insert(TOKEN_ATTRIBUTE, UsernamePasswordToken::anonymous());
        return;
    };
    match resolve_session(pool, raw).await {
        Ok(Some(user)) => {
            let token = UsernamePasswordToken::authenticated(to_security_user(&user), raw);
            request.attributes_mut().insert(TOKEN_ATTRIBUTE, token);
        }
        _ => {
            request
                .attributes_mut()
                .insert(TOKEN_ATTRIBUTE, UsernamePasswordToken::anonymous());
        }
    }
}

/// `POST /v1/auth/register`
pub async fn handle_register(pool: &PgPool, body: &[u8]) -> Response {
    let req: RegisterRequest = match serde_json::from_slice(body) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    if let Err(message) = validate_register(&req) {
        return json_error(400, message);
    }
    let email = req.email.trim().to_ascii_lowercase();
    match register_user(
        pool,
        &email,
        &req.password,
        req.first_name.trim(),
        req.last_name.trim(),
        req.phone.trim(),
    )
    .await
    {
        Ok(user) => match issue_token(pool, user.id).await {
            Ok(token) => json_ok(201, &token),
            Err(error) => persist_error(&error),
        },
        Err(PersistError::Sqlx(error)) if is_unique_violation(&error) => {
            json_error(409, "email already registered")
        }
        Err(error) => persist_error(&error),
    }
}

/// `POST /v1/auth/login`
pub async fn handle_login(pool: &PgPool, body: &[u8]) -> Response {
    let req: LoginRequest = match serde_json::from_slice(body) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let email = req.email.trim().to_ascii_lowercase();
    if email.is_empty() || req.password.is_empty() {
        return json_error(400, "email and password are required");
    }
    let user = match find_user_by_email(pool, &email).await {
        Ok(Some(user)) => user,
        Ok(None) => return json_error(401, "invalid credentials"),
        Err(error) => return persist_error(&error),
    };
    if !verify_password(&req.password, &user.password_hash) {
        return json_error(401, "invalid credentials");
    }
    match issue_token(pool, user.id).await {
        Ok(token) => json_ok(200, &token),
        Err(error) => persist_error(&error),
    }
}

/// `POST /v1/auth/logout`
pub async fn handle_logout(pool: &PgPool, request: &Request) -> Response {
    let Some(token) = request_token(request) else {
        return json_error(401, "authentication required");
    };
    if !token.is_authenticated() {
        return json_error(401, "authentication required");
    }
    let Some(raw) = token.credentials() else {
        return json_error(401, "authentication required");
    };
    match revoke_session(pool, raw).await {
        Ok(()) => Response::new(204),
        Err(error) => persist_error(&error),
    }
}

/// `GET /v1/auth/me`
pub async fn handle_me(pool: &PgPool, request: &Request) -> Response {
    let Some(token) = request_token(request) else {
        return json_error(401, "authentication required");
    };
    if !token.is_authenticated() {
        return json_error(401, "authentication required");
    }
    let Some(raw) = token.credentials() else {
        return json_error(401, "authentication required");
    };
    match resolve_session(pool, raw).await {
        Ok(Some(user)) => json_ok(200, &me_response(&user)),
        Ok(None) => json_error(401, "authentication required"),
        Err(error) => persist_error(&error),
    }
}

fn validate_register(req: &RegisterRequest) -> Result<(), &'static str> {
    if req.email.trim().is_empty() {
        return Err("email is required");
    }
    if !req.email.contains('@') {
        return Err("email is invalid");
    }
    if req.password.len() < MIN_PASSWORD_LEN {
        return Err("password must be at least 8 characters");
    }
    if req.first_name.trim().is_empty() || req.last_name.trim().is_empty() {
        return Err("first_name and last_name are required");
    }
    Ok(())
}

async fn issue_token(pool: &PgPool, user_id: uuid::Uuid) -> Result<TokenResponse, PersistError> {
    let (token, expires_at) = create_session(pool, user_id).await?;
    Ok(TokenResponse {
        token,
        token_type: "Bearer",
        expires_at: expires_at.to_rfc3339(),
    })
}

fn me_response(user: &AuthUser) -> MeResponse {
    MeResponse {
        id: user.id.to_string(),
        email: user.email.clone(),
        first_name: user.first_name.clone(),
        last_name: user.last_name.clone(),
        phone: user.phone.clone(),
        roles: user.roles.clone(),
    }
}

fn to_security_user(user: &AuthUser) -> InMemoryUser {
    InMemoryUser::new(user.id.to_string(), user.roles.clone())
}

fn bearer_value(header: &str) -> Option<&str> {
    let header = header.trim();
    let rest = header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))?;
    let rest = rest.trim();
    if rest.is_empty() { None } else { Some(rest) }
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(
        error,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505")
    )
}

fn persist_error(error: &PersistError) -> Response {
    tracing::error!("persist error: {error}");
    json_error(500, "internal error")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer_value_parses() {
        assert_eq!(bearer_value("Bearer abc"), Some("abc"));
        assert_eq!(bearer_value("bearer xyz"), Some("xyz"));
        assert_eq!(bearer_value("Basic x"), None);
    }

    #[test]
    fn validate_register_rejects_short_password() {
        let req = RegisterRequest {
            email: "a@b.co".into(),
            password: "short".into(),
            first_name: "A".into(),
            last_name: "B".into(),
            phone: String::new(),
        };
        assert!(validate_register(&req).is_err());
    }
}
