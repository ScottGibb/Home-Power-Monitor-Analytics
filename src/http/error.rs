use axum::{
    Json,
    extract::rejection::{PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug)]
pub(super) enum ApiError {
    InvalidRequest(String),
    DeviceNotFound(i64),
    IncompleteData {
        message: String,
        largest_gap_seconds: Option<f64>,
        maximum_gap_seconds: f64,
    },
    Database(sqlx::Error),
    RelayUnavailable,
    UpstreamFailure,
    UpstreamTimeout,
    RouteNotFound,
    MethodNotAllowed,
}

pub(super) type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: ErrorBody,
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    code: &'static str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<Value>,
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl From<PathRejection> for ApiError {
    fn from(rejection: PathRejection) -> Self {
        Self::InvalidRequest(rejection.body_text())
    }
}

impl From<QueryRejection> for ApiError {
    fn from(rejection: QueryRejection) -> Self {
        Self::InvalidRequest(rejection.body_text())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message, details) = match self {
            Self::InvalidRequest(message) => {
                (StatusCode::BAD_REQUEST, "invalid_request", message, None)
            }
            Self::DeviceNotFound(device_id) => (
                StatusCode::NOT_FOUND,
                "device_not_found",
                format!("Device with ID {device_id} was not found"),
                Some(json!({ "device_id": device_id })),
            ),
            Self::IncompleteData {
                message,
                largest_gap_seconds,
                maximum_gap_seconds,
            } => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "incomplete_data",
                message,
                Some(json!({
                    "largest_gap_seconds": largest_gap_seconds,
                    "maximum_gap_seconds": maximum_gap_seconds,
                })),
            ),
            Self::Database(error) => {
                tracing::error!(error = ?error, "Database request failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "An internal database error occurred".to_string(),
                    None,
                )
            }
            Self::RelayUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "relay_unavailable",
                "The live monitor relay is not configured".to_string(),
                None,
            ),
            Self::UpstreamFailure => (
                StatusCode::BAD_GATEWAY,
                "upstream_failure",
                "The live monitor response could not be retrieved".to_string(),
                None,
            ),
            Self::UpstreamTimeout => (
                StatusCode::GATEWAY_TIMEOUT,
                "upstream_timeout",
                "The live monitor request timed out".to_string(),
                None,
            ),
            Self::RouteNotFound => (
                StatusCode::NOT_FOUND,
                "route_not_found",
                "Route not found".to_string(),
                None,
            ),
            Self::MethodNotAllowed => (
                StatusCode::METHOD_NOT_ALLOWED,
                "method_not_allowed",
                "Method not allowed for this route".to_string(),
                None,
            ),
        };

        (
            status,
            Json(ErrorResponse {
                error: ErrorBody {
                    code,
                    message,
                    details,
                },
            }),
        )
            .into_response()
    }
}

#[cfg(test)]
#[path = "tests/error.rs"]
mod tests;
