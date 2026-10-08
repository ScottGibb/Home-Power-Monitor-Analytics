use axum::Router;
use tower_http::{add_extension::AddExtensionLayer, trace::TraceLayer};

use crate::{database::DataBaseClient, http::types::HttpConfig};
mod cost;
mod endpoints;
mod energy;
mod error;
mod get;
mod mcp;
mod relay;
pub mod types;

// Preserve the existing public request-module path.
pub use types::requests;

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
    let rest = endpoints::router(relay)
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(AddExtensionLayer::new(pool))
        .layer(AddExtensionLayer::new(max_buckets))
        .layer(TraceLayer::new_for_http());
    let mcp = mcp::router(rest.clone());
    rest.merge(mcp)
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
