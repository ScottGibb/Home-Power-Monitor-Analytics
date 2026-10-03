use axum::{Router, routing::get};
use tower_http::{add_extension::AddExtensionLayer, trace::TraceLayer};

use crate::{database::DataBaseClient, http::types::HttpConfig};
mod cost;
mod energy;
mod error;
mod get;
mod relay;
pub mod types;

use self::error::ApiError;

#[must_use]
pub fn get_http_config() -> HttpConfig {
    envy::from_env::<HttpConfig>().expect("Failed to parse HTTP configuration from environment")
}

fn app_router(
    pool: DataBaseClient,
    relay: relay::MonitorRelay,
    max_buckets: std::num::NonZeroU32,
) -> Router {
    Router::new()
        .merge(relay::router(relay))
        .route("/version", get(get::version))
        .route("/ready", get(get::ready))
        .route("/health", get(get::health))
        .route("/devices", get(get::all_devices))
        .route("/devices/{id}", get(get::device))
        .route("/devices/{id}/coverage", get(get::coverage))
        .route("/devices/{id}/gaps", get(get::gaps))
        .route("/devices/{id}/energy", get(get::energy_for_period))
        .route("/devices/{id}/readings/latest", get(get::latest_reading))
        .route("/devices/{id}/readings", get(get::readings))
        .route("/devices/{id}/power/summary", get(get::power_summary))
        .route("/devices/{id}/power/series", get(get::power_series))
        .route("/devices/{id}/energy/series", get(energy::series))
        .route("/devices/{id}/energy/daily", get(energy::daily))
        .route("/devices/{id}/energy/monthly", get(energy::monthly))
        .route("/devices/{id}/energy/yearly", get(energy::yearly))
        .route("/devices/{id}/energy/lifetime", get(energy::lifetime))
        .route("/devices/{id}/energy/compare", get(energy::compare))
        .route("/devices/{id}/cost", get(cost::for_period))
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(AddExtensionLayer::new(pool))
        .layer(AddExtensionLayer::new(max_buckets))
        .layer(TraceLayer::new_for_http())
}

async fn not_found() -> ApiError {
    ApiError::RouteNotFound
}

async fn method_not_allowed() -> ApiError {
    ApiError::MethodNotAllowed
}

pub async fn run_http_endpoint(
    pool: DataBaseClient,
    config: HttpConfig,
) -> Result<(), std::io::Error> {
    let relay = relay::MonitorRelay::new(config.monitor_base_url.as_deref())?;
    let app = app_router(pool, relay, config.max_series_buckets);
    let address = std::net::SocketAddr::new(config.bind_address, config.port);
    let listener = tokio::net::TcpListener::bind(address).await?;
    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, app.into_make_service()).await {
            tracing::error!(error=?e, "HTTP server stopped unexpectedly");
            panic!("Failed to start HTTP Server!")
        }
    });
    Ok(())
}

#[cfg(test)]
#[path = "http/tests/routes.rs"]
mod tests;
