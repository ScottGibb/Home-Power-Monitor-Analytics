use super::*;
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use tower::ServiceExt;

fn app() -> Router {
    super::super::app_router(
        sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://localhost/unused")
            .unwrap(),
        super::super::relay::MonitorRelay::new(None).unwrap(),
        std::num::NonZeroU32::new(2).unwrap(),
    )
}

async fn rpc(app: &Router, message: Value) -> Value {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/mcp")
                .header("host", "localhost")
                .header("content-type", "application/json")
                .header("accept", "application/json, text/event-stream")
                .header("mcp-protocol-version", "2025-11-25")
                .body(Body::from(message.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap()
}

#[tokio::test]
async fn lifecycle_discovery_calls_and_shared_validation() {
    let app = app();
    let init = rpc(&app, json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}})).await;
    assert!(init["result"]["capabilities"]["tools"].is_object());
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/mcp")
                .header("host", "localhost")
                .header("content-type", "application/json")
                .header("accept", "application/json, text/event-stream")
                .header("mcp-protocol-version", "2025-11-25")
                .body(Body::from(
                    json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let list = rpc(&app, json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})).await;
    assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 24);
    for (name, args, status) in [
        ("get_version", json!({}), 200),
        ("get_live_power", json!({}), 503),
        (
            "get_energy_series",
            json!({"device_id":1,"start_time":"2026-01-01T00:00:00Z","end_time":"2026-01-01T00:00:03Z","bucket_seconds":1}),
            400,
        ),
        (
            "calculate_cost",
            json!({"device_id":1,"start_time":"2026-01-01T00:00:00Z","end_time":"2026-01-02T00:00:00Z","tariff_gbp_per_kwh":"-1","standing_charge_gbp_per_day":"0.5"}),
            400,
        ),
    ] {
        let result = rpc(&app,json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":name,"arguments":args}})).await;
        assert_eq!(
            result["result"]["structuredContent"]["status"], status,
            "{result}"
        );
        if status != 200 {
            assert_eq!(result["result"]["isError"], true);
        }
    }
    for (name, args) in [
        ("unknown", json!({})),
        ("get_device", json!({"device_id":"../version"})),
        ("calculate_cost", json!({"device_id":1})),
        ("get_version", json!({"url":"https://example.com"})),
    ] {
        let result = rpc(&app,json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":name,"arguments":args}})).await;
        assert!(result["error"].is_object(), "{result}");
    }
}

#[tokio::test]
async fn rejects_untrusted_browser_origin_and_host() {
    for (host, origin) in [
        ("localhost", "https://evil.example"),
        ("evil.example", "https://evil.example"),
    ] {
        let response = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("host", host)
                    .header("origin", origin)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}

#[tokio::test]
async fn schemas_follow_rest_types_and_serde_defaults() {
    let app = app();
    let list = rpc(&app, json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})).await;
    let tools = list["result"]["tools"].as_array().unwrap();
    let schema = |name: &str| &tools.iter().find(|t| t["name"] == name).unwrap()["inputSchema"];
    let energy = schema("get_energy_series");
    assert_eq!(energy["properties"]["start_time"]["format"], "date-time");
    assert_eq!(energy["properties"]["bucket_seconds"]["type"], "integer");
    assert_eq!(energy["properties"]["max_gap_seconds"]["default"], 60);
    assert!(
        !energy["required"]
            .as_array()
            .unwrap()
            .contains(&json!("max_gap_seconds"))
    );
    let readings = schema("get_readings");
    assert_eq!(readings["properties"]["limit"]["default"], 1000);
    assert_eq!(readings["properties"]["offset"]["default"], 0);
    assert_eq!(
        schema("calculate_cost")["properties"]["tariff_gbp_per_kwh"]["type"],
        "string"
    );

    // These values must be rejected by typed deserialization before touching the DB.
    for arguments in [
        json!({"device_id":1,"start_time":"2026-01-01T00:00:00Z","end_time":"2026-01-02T00:00:00Z","bucket_seconds":"3600"}),
        json!({"device_id":1,"start_time":"invalid","end_time":"2026-01-02T00:00:00Z","bucket_seconds":3600}),
        json!({"device_id":1,"start_time":"2026-01-01T00:00:00Z","end_time":"2026-01-02T00:00:00Z","bucket_seconds":3600,"unexpected":1}),
    ] {
        let result = rpc(&app,json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_energy_series","arguments":arguments}})).await;
        assert!(result["error"].is_object(), "{result}");
    }
}

#[tokio::test]
async fn every_mcp_tool_has_a_registered_rest_get_route() {
    // POST checks route registration without invoking a database or upstream handler.
    let rest =
        super::super::endpoints::router(super::super::relay::MonitorRelay::new(None).unwrap());
    for endpoint in endpoints::all() {
        let response = rest
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(endpoint.path.replace("{id}", "1"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::METHOD_NOT_ALLOWED,
            "{} must refer to a registered REST GET route",
            endpoint.tool.name,
        );
    }
}
