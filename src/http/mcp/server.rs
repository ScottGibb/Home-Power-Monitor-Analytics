use super::endpoints::Endpoint;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use rmcp::{ErrorData as McpError, RoleServer, ServerHandler, model::*, service::RequestContext};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

#[derive(Clone)]
pub(super) struct AnalyticsMcp {
    pub(super) rest: Router,
    pub(super) endpoints: Arc<[Endpoint]>,
}

impl ServerHandler for AnalyticsMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("home-power-monitor-analytics", env!("CARGO_PKG_VERSION")))
            .with_instructions("Read-only analytics and monitor relay. Time ranges are half-open and calendar boundaries are UTC. Inspect completeness metadata. Cost rates must be supplied by the caller.")
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.endpoints
            .iter()
            .find(|e| e.tool.name == name)
            .map(|e| e.tool.clone())
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult {
            tools: self.endpoints.iter().map(|e| e.tool.clone()).collect(),
            ..Default::default()
        })
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let endpoint = self
            .endpoints
            .iter()
            .find(|e| e.tool.name == request.name)
            .ok_or_else(|| McpError::invalid_params("Unknown analytics tool", None))?;
        let uri = endpoint.uri(Value::Object(request.arguments.unwrap_or_default()))?;
        let request = Request::builder()
            .uri(uri)
            .body(Body::empty())
            .map_err(|_| McpError::internal_error("Analytics request failed", None))?;
        let response = self
            .rest
            .clone()
            .oneshot(request)
            .await
            .map_err(|_| McpError::internal_error("Analytics dispatch failed", None))?;
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .map_err(|_| McpError::internal_error("Analytics response failed", None))?;
        let body: Value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
        let value = json!({"status":status.as_u16(),"body":body});
        Ok(if status.is_success() {
            CallToolResult::structured(value)
        } else {
            CallToolResult::structured_error(value)
        }
        .into())
    }
}
