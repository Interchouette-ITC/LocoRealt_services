//! Serenade listen entry point for the `LocoRealt_services` HTTP API.

use locorealt_api::{BIND_ENV, bind_address, locorealt_http_kernel, product_root};
use locorealt_persist::pool_from_env;
use serenade_http_actix::listen;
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

    let pool = pool_from_env()
        .await
        .map_err(|error| std::io::Error::other(format!("database pool failed: {error}")))?;
    info!("database pool ready");

    info!("health: http://{bind}/healthz");
    info!("auth: http://{bind}/v1/auth/{{register,login,logout,me}}");

    let http_kernel = locorealt_http_kernel(pool);
    info!("listening on http://{bind} (Serenade listen)");
    let result = listen(bind.as_str(), http_kernel).await;

    if let Err(error) = kernel.shutdown() {
        warn!("serenade kernel shutdown: {error}");
    }
    result
}
