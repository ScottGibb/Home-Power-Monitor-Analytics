use super::*;
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

#[tokio::test]
async fn new_routes_reject_invalid_requests_with_shared_json_errors() {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://localhost/unused")
        .expect("lazy pool");
    let relay = relay::MonitorRelay::new(None).expect("relay");
    let app = app_router(
        pool,
        relay,
        std::num::NonZeroU32::new(10000).expect("bucket limit"),
    );
    for uri in [
        "/devices/invalid/coverage",
        "/devices/invalid/readings/latest",
        "/devices/1/gaps?start_time=2026-01-01T00:00:00Z&end_time=2026-01-02T00:00:00Z&minimum_gap_seconds=0",
        "/devices/1/readings?start_time=2026-01-01T00:00:00Z&end_time=2026-01-02T00:00:00Z&limit=10001",
        "/devices/1/power/summary?start_time=2026-01-02T00:00:00Z&end_time=2026-01-01T00:00:00Z",
        "/devices/1/power/series?start_time=2026-01-01T00:00:00Z&end_time=2026-01-02T00:00:00Z&bucket_seconds=1",
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{uri}");
        let body = to_bytes(response.into_body(), 4096).await.expect("body");
        let body: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
        assert_eq!(body["error"]["code"], "invalid_request", "{uri}");
    }
}
#[tokio::test]
async fn configured_limit_applies_to_both_series_endpoints() {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://localhost/unused")
        .expect("pool");
    let app = app_router(
        pool,
        relay::MonitorRelay::new(None).expect("relay"),
        std::num::NonZeroU32::new(2).expect("limit"),
    );
    for kind in ["energy", "power"] {
        let uri = format!(
            "/devices/1/{kind}/series?start_time=1970-01-01T00:00:00Z&end_time=1970-01-01T00:00:03Z&bucket_seconds=1"
        );
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(response.into_body(), 4096).await.expect("body");
        let json: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
        assert!(
            json["error"]["message"]
                .as_str()
                .expect("message")
                .contains("at most 2 buckets")
        );
    }
}

#[test]
fn bucket_limit_configuration_requires_a_positive_integer() {
    for value in [
        serde_json::json!(0),
        serde_json::json!(-1),
        serde_json::json!(1.5),
    ] {
        let config = serde_json::json!({"http_bind_address":"127.0.0.1","http_port":3080,"http_max_series_buckets":value});
        assert!(serde_json::from_value::<HttpConfig>(config).is_err());
    }
    let config: HttpConfig = serde_json::from_value(serde_json::json!({"http_bind_address":"127.0.0.1","http_port":3080,"http_max_series_buckets":25})).expect("config");
    assert_eq!(config.max_series_buckets.get(), 25);
}
