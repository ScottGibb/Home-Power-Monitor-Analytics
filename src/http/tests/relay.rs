use super::*;
use axum::Router;
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

async fn request(app: Router, path: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    let response = app
        .oneshot(
            Request::builder()
                .uri(path)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let body = to_bytes(response.into_body(), MAX_RESPONSE_BYTES + 4096)
        .await
        .expect("body");
    (status, headers, body.to_vec())
}

#[test]
fn validates_base_urls() {
    for url in [
        "file:///tmp/readings",
        "invalid",
        "http://localhost/?query=1",
        "http://localhost/#fragment",
    ] {
        assert!(MonitorRelay::new(Some(url)).is_err(), "{url}");
    }
    let relay = MonitorRelay::new(Some("http://localhost:8080/monitor")).expect("valid URL");
    assert_eq!(
        relay.base_url.expect("URL").as_str(),
        "http://localhost:8080/monitor/"
    );
}

#[tokio::test]
async fn unconfigured_relay_returns_structured_unavailable() {
    let (status, _, body) = request(
        router(MonitorRelay::new(None).expect("relay")),
        "/api/v1/power/instant",
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    let body: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
    assert_eq!(body["error"]["code"], "relay_unavailable");
}

#[tokio::test]
async fn relays_all_live_paths_preserving_bodies_and_upstream_failures() {
    let upstream = Router::new().fallback(|OriginalUri(uri): OriginalUri| async move {
        if uri.path() == "/monitor/api/v1/power/average" {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                [(CONTENT_TYPE, "text/plain")],
                "no reading".to_string(),
            );
        }
        (
            StatusCode::OK,
            [(CONTENT_TYPE, "application/json")],
            format!("{{\"path\":\"{}\"}}", uri.path()),
        )
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    let server = tokio::spawn(async move {
        axum::serve(listener, upstream).await.expect("server");
    });
    let app = router(MonitorRelay::new(Some(&format!("http://{address}/monitor"))).expect("relay"));
    for path in [
        "power/instant",
        "energy/today",
        "energy/lifetime",
        "cost/today",
        "display",
        "version",
    ] {
        let (status, headers, body) = request(app.clone(), &format!("/api/v1/{path}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[CONTENT_TYPE], "application/json");
        let expected = if path == "version" {
            "/monitor/version".to_string()
        } else {
            format!("/monitor/api/v1/{path}")
        };
        assert_eq!(
            String::from_utf8(body).expect("text"),
            format!("{{\"path\":\"{expected}\"}}")
        );
    }
    let (status, headers, body) = request(app, "/api/v1/power/average").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(headers[CONTENT_TYPE], "text/plain");
    assert_eq!(body, b"no reading");
    server.abort();
}

#[tokio::test]
async fn upstream_timeout_and_oversized_responses_are_structured_errors() {
    let upstream = Router::new().fallback(|OriginalUri(uri): OriginalUri| async move {
        if uri.path().ends_with("instant") {
            tokio::time::sleep(Duration::from_millis(200)).await;
            return "slow".to_string();
        }
        "x".repeat(MAX_RESPONSE_BYTES + 1)
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    let server = tokio::spawn(async move {
        axum::serve(listener, upstream).await.expect("server");
    });
    let mut relay = MonitorRelay::new(Some(&format!("http://{address}"))).expect("relay");
    relay.client = reqwest::Client::builder()
        .timeout(Duration::from_millis(100))
        .build()
        .expect("client");
    let app = router(relay);
    for (path, expected_status, code) in [
        (
            "/api/v1/power/instant",
            StatusCode::GATEWAY_TIMEOUT,
            "upstream_timeout",
        ),
        (
            "/api/v1/power/average",
            StatusCode::BAD_GATEWAY,
            "upstream_failure",
        ),
    ] {
        let (status, _, body) = request(app.clone(), path).await;
        assert_eq!(status, expected_status);
        let body: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
        assert_eq!(body["error"]["code"], code);
    }
    server.abort();
}
