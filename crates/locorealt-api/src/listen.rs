//! Actix listen that injects the raw query string for catalog filters.

use std::net::ToSocketAddrs;

use actix_web::body::MessageBody;
use actix_web::dev::{ServiceFactory, ServiceRequest, ServiceResponse};
use actix_web::{App, Error, HttpRequest, HttpResponse, HttpServer, web};
use serenade_http::AsyncHttpKernel;
use serenade_http_actix::{conversion_error, from_actix, to_actix};

/// Header carrying the raw query string (Serenade path has no query).
pub const QUERY_STRING_HEADER: &str = "x-locorealt-query-string";

/// Builds an Actix app that forwards to `kernel` with query injection.
#[must_use]
pub fn app_with_query(
    kernel: web::Data<AsyncHttpKernel>,
) -> App<
    impl ServiceFactory<
        ServiceRequest,
        Config = (),
        Response = ServiceResponse<impl MessageBody>,
        Error = Error,
        InitError = (),
    >,
> {
    App::new()
        .app_data(kernel)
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
) -> std::io::Result<()> {
    let kernel = web::Data::new(kernel);
    HttpServer::new(move || app_with_query(kernel.clone()))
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
