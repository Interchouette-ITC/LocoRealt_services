//! Actix listen that injects the raw query string for catalog filters.

use std::net::ToSocketAddrs;
use std::path::PathBuf;

use actix_files::Files;
use actix_web::body::MessageBody;
use actix_web::dev::{ServiceFactory, ServiceRequest, ServiceResponse};
use actix_web::{App, Error, HttpRequest, HttpResponse, HttpServer, web};
use serenade_http::AsyncHttpKernel;
use serenade_http_actix::{conversion_error, from_actix, to_actix};
use sqlx::PgPool;

use crate::upload::{UploadState, upload_listing_image};

/// Header carrying the raw query string (Serenade path has no query).
pub const QUERY_STRING_HEADER: &str = "x-locorealt-query-string";

/// Builds an Actix app that forwards to `kernel` with query injection, plus uploads.
#[must_use]
pub fn app_with_query(
    kernel: web::Data<AsyncHttpKernel>,
    state: web::Data<UploadState>,
) -> App<
    impl ServiceFactory<
        ServiceRequest,
        Config = (),
        Response = ServiceResponse<impl MessageBody>,
        Error = Error,
        InitError = (),
    >,
> {
    let uploads = state.uploads_dir.clone();
    App::new()
        .app_data(kernel)
        .app_data(state)
        .service(Files::new("/uploads", uploads).prefer_utf8(true))
        .route(
            "/v1/me/listings/{id}/images/upload",
            web::post().to(upload_listing_image),
        )
        .default_service(web::to(service_with_query))
}

/// Binds and serves like `serenade_http_actix::listen`, preserving query strings.
///
/// # Errors
///
/// Propagates bind and server IO errors.
#[allow(clippy::future_not_send)]
pub async fn listen_with_query(
    addr: impl ToSocketAddrs,
    kernel: AsyncHttpKernel,
    pool: PgPool,
    uploads_dir: PathBuf,
) -> std::io::Result<()> {
    let kernel = web::Data::new(kernel);
    let state = web::Data::new(UploadState { pool, uploads_dir });
    HttpServer::new(move || app_with_query(kernel.clone(), state.clone()))
        .bind(addr)?
        .run()
        .await
}

#[allow(clippy::future_not_send)]
async fn service_with_query(
    request: HttpRequest,
    body: web::Bytes,
    kernel: web::Data<AsyncHttpKernel>,
) -> HttpResponse {
    match from_actix(&request, body) {
        Ok(mut serenade) => {
            let query = request.query_string();
            if !query.is_empty() {
                serenade
                    .headers_mut()
                    .insert(QUERY_STRING_HEADER, query.to_owned());
            }
            to_actix(&kernel.handle(serenade).await)
        }
        Err(error) => conversion_error(&error),
    }
}
