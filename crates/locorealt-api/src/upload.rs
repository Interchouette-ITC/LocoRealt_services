//! Multipart listing image upload (Actix route outside Serenade body path).

use std::path::{Path, PathBuf};

use actix_multipart::Multipart;
use actix_web::{HttpRequest, HttpResponse, web};
use futures_util::StreamExt as _;
use locorealt_persist::auth::resolve_session;
use locorealt_persist::me_listings::{ImageWrite, insert_image};
use sqlx::PgPool;
use uuid::Uuid;

/// Shared listen state for uploads.
#[derive(Clone)]
pub struct UploadState {
    /// Database pool.
    pub pool: PgPool,
    /// Absolute uploads root (`…/uploads`).
    pub uploads_dir: PathBuf,
}

/// `POST /v1/me/listings/{id}/images/upload` multipart field `file`.
#[allow(clippy::future_not_send)]
pub async fn upload_listing_image(
    request: HttpRequest,
    path: web::Path<i64>,
    mut payload: Multipart,
    state: web::Data<UploadState>,
) -> HttpResponse {
    let listing_id = path.into_inner();
    let auth_header = request
        .headers()
        .get(actix_web::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let user_id = match user_from_token(&auth_header, &state.pool).await {
        Ok(id) => id,
        Err(resp) => return *resp,
    };

    let parsed = match read_multipart(&mut payload).await {
        Ok(parsed) => parsed,
        Err(resp) => return *resp,
    };

    let Some(ext) = extension_allowed(parsed.file_name.as_deref()) else {
        return HttpResponse::BadRequest().json(json_msg("unsupported image type"));
    };

    match save_and_insert(&state, user_id, listing_id, &parsed.bytes, ext).await {
        Ok(response) => response,
        Err(resp) => *resp,
    }
}

/// Ensures the product `uploads/` directory exists.
///
/// # Errors
///
/// Returns IO error when creation fails.
pub fn ensure_uploads_dir(product_root: &Path) -> std::io::Result<PathBuf> {
    let dir = product_root.join("uploads");
    std::fs::create_dir_all(dir.join("listings"))?;
    Ok(dir)
}

const MAX_BYTES: usize = 5 * 1024 * 1024;

struct MultipartImage {
    bytes: Vec<u8>,
    file_name: Option<String>,
}

#[allow(clippy::future_not_send)]
async fn read_multipart(payload: &mut Multipart) -> Result<MultipartImage, Box<HttpResponse>> {
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut file_name: Option<String> = None;

    while let Some(item) = payload.next().await {
        let Ok(mut field) = item else {
            return Err(Box::new(
                HttpResponse::BadRequest().json(json_msg("invalid multipart")),
            ));
        };
        let name = field.name().map_or_default(str::to_owned);
        if name != "file" {
            continue;
        }
        let content_disposition = field.content_disposition();
        file_name = content_disposition.and_then(|cd| cd.get_filename().map(str::to_owned));
        file_bytes = Some(read_field_bytes(&mut field).await?);
    }

    let Some(bytes) = file_bytes.filter(|b| !b.is_empty()) else {
        return Err(Box::new(
            HttpResponse::BadRequest().json(json_msg("file is required")),
        ));
    };
    Ok(MultipartImage { bytes, file_name })
}

#[allow(clippy::future_not_send)]
async fn read_field_bytes(
    field: &mut actix_multipart::Field,
) -> Result<Vec<u8>, Box<HttpResponse>> {
    let mut bytes = Vec::new();
    while let Some(chunk) = field.next().await {
        let Ok(data) = chunk else {
            return Err(Box::new(
                HttpResponse::BadRequest().json(json_msg("failed to read file")),
            ));
        };
        if bytes.len() + data.len() > MAX_BYTES {
            return Err(Box::new(
                HttpResponse::PayloadTooLarge().json(json_msg("file too large")),
            ));
        }
        bytes.extend_from_slice(&data);
    }
    Ok(bytes)
}

async fn save_and_insert(
    state: &UploadState,
    user_id: Uuid,
    listing_id: i64,
    bytes: &[u8],
    ext: &str,
) -> Result<HttpResponse, Box<HttpResponse>> {
    let listing_dir = state
        .uploads_dir
        .join("listings")
        .join(listing_id.to_string());
    if let Err(error) = std::fs::create_dir_all(&listing_dir) {
        tracing::error!("create upload dir: {error}");
        return Err(Box::new(
            HttpResponse::InternalServerError().json(json_msg("internal error")),
        ));
    }
    let stored = format!("{}.{}", Uuid::new_v4(), ext);
    let abs = listing_dir.join(&stored);
    if let Err(error) = std::fs::write(&abs, bytes) {
        tracing::error!("write upload: {error}");
        return Err(Box::new(
            HttpResponse::InternalServerError().json(json_msg("internal error")),
        ));
    }
    let url = format!("/uploads/listings/{listing_id}/{stored}");
    let image = ImageWrite {
        url: url.clone(),
        title: None,
    };
    match insert_image(&state.pool, user_id, listing_id, &image).await {
        Ok(id) => Ok(HttpResponse::Created().json(serde_json::json!({ "id": id, "url": url }))),
        Err(locorealt_persist::PersistError::NotFound(_)) => {
            let _ = std::fs::remove_file(&abs);
            Err(Box::new(
                HttpResponse::NotFound().json(json_msg("listing not found")),
            ))
        }
        Err(error) => {
            tracing::error!("insert image: {error}");
            let _ = std::fs::remove_file(&abs);
            Err(Box::new(
                HttpResponse::InternalServerError().json(json_msg("internal error")),
            ))
        }
    }
}

async fn user_from_token(header: &str, pool: &PgPool) -> Result<Uuid, Box<HttpResponse>> {
    let Some(raw) = bearer_value(header) else {
        return Err(Box::new(
            HttpResponse::Unauthorized().json(json_msg("authentication required")),
        ));
    };
    match resolve_session(pool, raw).await {
        Ok(Some(user)) => Ok(user.id),
        Ok(None) => Err(Box::new(
            HttpResponse::Unauthorized().json(json_msg("authentication required")),
        )),
        Err(error) => {
            tracing::error!("resolve session: {error}");
            Err(Box::new(
                HttpResponse::InternalServerError().json(json_msg("internal error")),
            ))
        }
    }
}

fn bearer_value(header: &str) -> Option<&str> {
    let header = header.trim();
    let rest = header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))?;
    let rest = rest.trim();
    if rest.is_empty() { None } else { Some(rest) }
}

fn extension_allowed(name: Option<&str>) -> Option<&'static str> {
    let ext = Path::new(name?).extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" => Some("jpg"),
        "png" => Some("png"),
        "webp" => Some("webp"),
        "gif" => Some("gif"),
        _ => None,
    }
}

fn json_msg(message: &str) -> serde_json::Value {
    serde_json::json!({ "error": message })
}
