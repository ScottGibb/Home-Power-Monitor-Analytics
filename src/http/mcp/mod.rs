//! Streamable HTTP transport; tools reuse the REST handlers in-process.
mod endpoints;
mod server;
#[cfg(test)]
#[path = "../tests/mcp.rs"]
mod tests;

use axum::Router;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use server::AnalyticsMcp;
use std::sync::Arc;

pub(super) fn router(rest: Router) -> Router {
    let handler = AnalyticsMcp {
        rest,
        endpoints: endpoints::all().into(),
    };
    let mut config = StreamableHttpServerConfig::default();
    config.legacy_session_mode = false;
    config.json_response = true;
    // Browser-origin requests are rejected. Native MCP clients do not send Origin.
    config = config.enforce_origin_validation();
    if let Ok(hosts) = std::env::var("HTTP_MCP_ALLOWED_HOSTS") {
        config.allowed_hosts = hosts
            .split(',')
            .map(str::trim)
            .filter(|h| !h.is_empty())
            .map(str::to_owned)
            .collect();
    }
    let service = StreamableHttpService::new(
        move || Ok(handler.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );
    Router::new().nest_service("/mcp", service)
}
