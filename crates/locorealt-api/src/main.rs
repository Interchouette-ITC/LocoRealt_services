//! Serenade listen entry point for the `LocoRealt_services` HTTP API.

use std::sync::Arc;

use locorealt_api::{
    BIND_ENV, I18nState, bind_address, ensure_uploads_dir, listen_with_query,
    locorealt_http_kernel_with_i18n, product_root,
};
use locorealt_persist::pool_from_env;
use serenade_translation::{TRANSLATOR_SERVICE, Translator};
use tracing::{info, warn};
use tracing_subscriber::{EnvFilter, fmt};

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,actix_server=warn"));
    fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_ansi(true)
        .with_writer(std::io::stdout)
        .init();
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    init_tracing();

    let bind = bind_address();
    let version = env!("CARGO_PKG_VERSION");
    let root = product_root();

    info!("LocoRealt_services API {version}");
    info!("bind: http://{bind} (override with {BIND_ENV})");
    info!("product root: {}", root.display());
    info!("Serenade: https://github.com/Interchouette-ITC/Serenade (branch dev)");

    let kernel = locorealt::boot_kernel(&root)
        .map_err(|error| std::io::Error::other(format!("serenade kernel boot failed: {error}")))?;
    info!(
        "serenade: env={} bundles={:?} status={}",
        kernel.environment(),
        kernel.bundle_names(),
        locorealt::kernel_status()
    );

    let translator = kernel
        .container()
        .get_as::<Arc<Translator>>(TRANSLATOR_SERVICE)
        .map_err(|error| std::io::Error::other(format!("translator resolve failed: {error}")))?;
    let translations = root.join(locorealt::TRANSLATIONS_DIR);
    let i18n = I18nState::load(&translations, Arc::clone(&translator))
        .map_err(|error| std::io::Error::other(format!("i18n load failed: {error}")))?;
    info!(
        "i18n: catalogues={} locales=ru,fr",
        translator.catalogue_count()
    );

    let pool = pool_from_env()
        .await
        .map_err(|error| std::io::Error::other(format!("database pool failed: {error}")))?;
    info!("database pool ready");

    info!("health: http://{bind}/healthz");
    info!("openapi: http://{bind}/openapi.json");
    info!("i18n: http://{bind}/v1/i18n/{{locale}} , PUT /v1/i18n/locale");
    info!("auth: http://{bind}/v1/auth/{{register,login,logout,me}}");
    info!("catalog: http://{bind}/v1/listings, /v1/lookups, /v1/geo/{{regions,cities}}");

    let uploads_dir = ensure_uploads_dir(&root)
        .map_err(|error| std::io::Error::other(format!("uploads dir failed: {error}")))?;
    info!("uploads: {}", uploads_dir.display());

    let http_kernel = locorealt_http_kernel_with_i18n(pool.clone(), i18n);
    info!("listening on http://{bind} (Serenade listen)");
    let result = listen_with_query(bind.as_str(), http_kernel, pool, uploads_dir).await;

    if let Err(error) = kernel.shutdown() {
        warn!("serenade kernel shutdown: {error}");
    }
    result
}
