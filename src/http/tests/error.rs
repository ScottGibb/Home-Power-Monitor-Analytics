use axum::body::to_bytes;

use super::*;
use serde_json::Value;

async fn response_json(error: ApiError) -> (StatusCode, Value) {
    let response = error.into_response();
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("error response body should be readable");
    let json = serde_json::from_slice(&body).expect("error response should contain JSON");

    (status, json)
}

#[tokio::test]
async fn device_not_found_returns_structured_json() {
    let (status, body) = response_json(ApiError::DeviceNotFound(42)).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "device_not_found");
    assert_eq!(body["error"]["details"]["device_id"], 42);
}

#[tokio::test]
async fn database_error_does_not_expose_internal_details() {
    let (status, body) = response_json(ApiError::Database(sqlx::Error::RowNotFound)).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body["error"]["code"], "internal_error");
    assert_eq!(
        body["error"]["message"],
        "An internal database error occurred"
    );
    assert!(body["error"].get("details").is_none());
}
