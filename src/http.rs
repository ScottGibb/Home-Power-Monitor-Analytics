use axum::{Router, routing::get};
use tower_http::{add_extension::AddExtensionLayer, trace::TraceLayer};

use crate::{
    database::DataBaseClient,
    http::{gets::version, types::HttpConfig},
};
mod gets;
pub mod types;
use axum;

#[must_use]
pub fn get_http_config() -> HttpConfig {
    envy::from_env::<HttpConfig>().expect("Failed to parse HTTP configuration from environment")
}

fn app_router(pool: DataBaseClient) -> Router {
    Router::new()
        .route("/version", get(version))
        .layer(AddExtensionLayer::new(pool))
        .layer(TraceLayer::new_for_http())
}

pub async fn run_http_endpoint(
    pool: DataBaseClient,
    config: HttpConfig,
) -> Result<(), std::io::Error> {
    let app = app_router(pool);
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
