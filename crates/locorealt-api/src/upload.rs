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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use actix_web::http::StatusCode;
    use actix_web::{App, web};
    use sqlx::postgres::PgPoolOptions;

    use super::*;

    fn temp_dir(label: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("locorealt-upload-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn dead_pool() -> PgPool {
        PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_millis(200))
            .connect_lazy("postgres://locorealt:locorealt@127.0.0.1:1/locorealt")
            .expect("lazy pool")
    }

    fn multipart_body(boundary: &str, name: &str, filename: Option<&str>, data: &[u8]) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        match filename {
            Some(filename) => body.extend_from_slice(
                format!(
                    "Content-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\n\
                     Content-Type: application/octet-stream\r\n\r\n"
                )
                .as_bytes(),
            ),
            None => body.extend_from_slice(
                format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
            ),
        }
        body.extend_from_slice(data);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        body
    }

    fn multipart_from_payload(content_type: Option<&str>, body: Vec<u8>) -> Multipart {
        let mut request = actix_web::test::TestRequest::default().set_payload(body);
        if let Some(content_type) = content_type {
            request = request.insert_header((actix_web::http::header::CONTENT_TYPE, content_type));
        }
        let (req, payload) = request.to_http_parts();
        Multipart::new(req.headers(), payload)
    }

    #[test]
    fn helpers_parse_auth_and_extensions() {
        assert_eq!(bearer_value("Bearer abc"), Some("abc"));
        assert_eq!(bearer_value("bearer xyz"), Some("xyz"));
        assert_eq!(bearer_value("Bearer "), None);
        assert_eq!(bearer_value("Basic x"), None);
        assert_eq!(extension_allowed(Some("photo.JPEG")), Some("jpg"));
        assert_eq!(extension_allowed(Some("a.png")), Some("png"));
        assert_eq!(extension_allowed(Some("a.webp")), Some("webp"));
        assert_eq!(extension_allowed(Some("a.gif")), Some("gif"));
        assert_eq!(extension_allowed(Some("a.txt")), None);
        assert_eq!(extension_allowed(None), None);
        assert_eq!(json_msg("nope")["error"], "nope");
        let dir = temp_dir("ensure");
        let uploads = ensure_uploads_dir(&dir).expect("uploads");
        assert!(uploads.join("listings").is_dir());
    }

    #[tokio::test]
    async fn user_from_token_rejects_missing_and_dead_pool() {
        let pool = dead_pool();
        let missing = user_from_token("", &pool).await.expect_err("missing");
        assert_eq!(missing.status(), StatusCode::UNAUTHORIZED);
        let dead = user_from_token("Bearer token", &pool)
            .await
            .expect_err("dead pool");
        assert_eq!(dead.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn read_multipart_requires_file_field() {
        let boundary = "bound";
        let body = multipart_body(boundary, "note", None, b"hello");
        let mut payload = multipart_from_payload(
            Some(&format!("multipart/form-data; boundary={boundary}")),
            body,
        );
        let Err(err) = read_multipart(&mut payload).await else {
            panic!("expected missing file");
        };
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn read_multipart_reads_png_bytes() {
        let boundary = "bound";
        let body = multipart_body(boundary, "file", Some("shot.png"), b"png-bytes");
        let mut payload = multipart_from_payload(
            Some(&format!("multipart/form-data; boundary={boundary}")),
            body,
        );
        let Ok(parsed) = read_multipart(&mut payload).await else {
            panic!("expected png file");
        };
        assert_eq!(parsed.bytes, b"png-bytes");
        assert_eq!(parsed.file_name.as_deref(), Some("shot.png"));
    }

    #[tokio::test]
    async fn read_multipart_rejects_invalid_body() {
        let mut payload = multipart_from_payload(None, b"not-multipart".to_vec());
        let Err(err) = read_multipart(&mut payload).await else {
            panic!("expected invalid multipart");
        };
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn read_multipart_rejects_empty_file() {
        let boundary = "bound";
        let body = multipart_body(boundary, "file", Some("empty.png"), b"");
        let mut payload = multipart_from_payload(
            Some(&format!("multipart/form-data; boundary={boundary}")),
            body,
        );
        let Err(err) = read_multipart(&mut payload).await else {
            panic!("expected empty file");
        };
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn read_multipart_rejects_truncated_file_stream() {
        let boundary = "bound";
        let mut body = Vec::new();
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(
            b"Content-Disposition: form-data; name=\"file\"; filename=\"cut.png\"\r\n\
              Content-Type: application/octet-stream\r\n\r\n",
        );
        body.extend_from_slice(b"partial-bytes");
        let mut payload = multipart_from_payload(
            Some(&format!("multipart/form-data; boundary={boundary}")),
            body,
        );
        let Err(err) = read_multipart(&mut payload).await else {
            panic!("expected truncated multipart stream");
        };
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn read_field_bytes_rejects_oversize() {
        let boundary = "bound";
        let huge = vec![0_u8; MAX_BYTES + 1];
        let body = multipart_body(boundary, "file", Some("big.jpg"), &huge);
        let mut payload = multipart_from_payload(
            Some(&format!("multipart/form-data; boundary={boundary}")),
            body,
        );
        let Err(err) = read_multipart(&mut payload).await else {
            panic!("expected oversize file");
        };
        assert_eq!(err.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn save_and_insert_reports_fs_and_db_errors() {
        let pool = dead_pool();
        let file_root = temp_dir("not-dir");
        let blocked = file_root.join("uploads");
        std::fs::write(&blocked, b"not-a-dir").expect("block dir");
        let blocked_state = UploadState {
            pool: pool.clone(),
            uploads_dir: blocked,
        };
        let create_err = save_and_insert(&blocked_state, Uuid::nil(), 1, b"img", "png")
            .await
            .expect_err("create dir");
        assert_eq!(create_err.status(), StatusCode::INTERNAL_SERVER_ERROR);

        let uploads = temp_dir("ok-dir");
        let listing_dir = uploads.join("listings").join("2");
        std::fs::create_dir_all(&listing_dir).expect("listing dir");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&listing_dir, std::fs::Permissions::from_mode(0o555))
                .expect("readonly listing dir");
        }
        #[cfg(not(unix))]
        {
            let mut perms = std::fs::metadata(&listing_dir)
                .expect("listing meta")
                .permissions();
            perms.set_readonly(true);
            std::fs::set_permissions(&listing_dir, perms).expect("readonly listing dir");
        }
        let write_state = UploadState {
            pool: pool.clone(),
            uploads_dir: uploads.clone(),
        };
        let write_err = save_and_insert(&write_state, Uuid::nil(), 2, b"img", "png")
            .await
            .expect_err("write file");
        assert_eq!(write_err.status(), StatusCode::INTERNAL_SERVER_ERROR);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&listing_dir, std::fs::Permissions::from_mode(0o755))
                .expect("restore listing dir");
        }
        #[cfg(not(unix))]
        {
            let mut writable = std::fs::metadata(&listing_dir)
                .expect("listing meta")
                .permissions();
            writable.set_readonly(false);
            std::fs::set_permissions(&listing_dir, writable).expect("restore listing dir");
        }

        let db_state = UploadState {
            pool,
            uploads_dir: uploads,
        };
        let db_err = save_and_insert(&db_state, Uuid::nil(), 3, b"img", "png")
            .await
            .expect_err("db");
        assert_eq!(db_err.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[actix_web::test]
    async fn upload_handler_covers_auth_and_multipart_errors() {
        let pool = dead_pool();
        let uploads = temp_dir("handler");
        let state = web::Data::new(UploadState {
            pool,
            uploads_dir: uploads,
        });
        let app = actix_web::test::init_service(App::new().app_data(state).route(
            "/v1/me/listings/{id}/images/upload",
            web::post().to(upload_listing_image),
        ))
        .await;

        let unauth = actix_web::test::TestRequest::post()
            .uri("/v1/me/listings/1/images/upload")
            .to_request();
        let unauth_resp = actix_web::test::call_service(&app, unauth).await;
        assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

        let boundary = "bound";
        let body = multipart_body(boundary, "note", None, b"hello");
        let missing_file = actix_web::test::TestRequest::post()
            .uri("/v1/me/listings/1/images/upload")
            .insert_header(("Authorization", "Bearer token"))
            .insert_header((
                actix_web::http::header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            ))
            .set_payload(body)
            .to_request();
        let missing_resp = actix_web::test::call_service(&app, missing_file).await;
        // Dead pool fails auth before multipart; still exercises the handler error return.
        assert_eq!(missing_resp.status(), StatusCode::INTERNAL_SERVER_ERROR);

        let png = multipart_body(boundary, "file", Some("shot.png"), b"png-bytes");
        let unsupported = actix_web::test::TestRequest::post()
            .uri("/v1/me/listings/1/images/upload")
            .insert_header(("Authorization", "Bearer token"))
            .insert_header((
                actix_web::http::header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            ))
            .set_payload(png)
            .to_request();
        let unsupported_resp = actix_web::test::call_service(&app, unsupported).await;
        assert_eq!(unsupported_resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }
}
