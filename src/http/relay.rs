use std::{io, time::Duration};

use axum::{
    Router,
    extract::{OriginalUri, State},
    http::{HeaderMap, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
    routing::get,
};

use super::error::{ApiError, ApiResult};

const MAX_RESPONSE_BYTES: usize = 1024 * 1024;

#[derive(Clone)]
pub(super) struct MonitorRelay {
    client: reqwest::Client,
    base_url: Option<reqwest::Url>,
}

impl MonitorRelay {
    pub(super) fn new(base_url: Option<&str>) -> io::Result<Self> {
        let base_url = base_url
            .map(|value| {
                let mut url = reqwest::Url::parse(value).map_err(|_| {
                    io::Error::new(io::ErrorKind::InvalidInput, "Invalid monitor_base_url")
                })?;
                if !matches!(url.scheme(), "http" | "https")
                    || url.host_str().is_none()
                    || url.query().is_some()
                    || url.fragment().is_some()
                {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "monitor_base_url must be an HTTP(S) base URL without query or fragment",
                    ));
                }
                url.set_path(&format!("{}/", url.path().trim_end_matches('/')));
                Ok(url)
            })
            .transpose()?;
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(io::Error::other)?;
        Ok(Self { client, base_url })
    }
}

pub(super) fn router(relay: MonitorRelay) -> Router {
    Router::new()
        .route("/api/v1/power/instant", get(forward))
        .route("/api/v1/power/average", get(forward))
        .route("/api/v1/energy/today", get(forward))
        .route("/api/v1/energy/lifetime", get(forward))
        .route("/api/v1/cost/today", get(forward))
        .route("/api/v1/display", get(forward))
        .route("/api/v1/version", get(forward))
        .with_state(relay)
}

fn upstream_error(error: reqwest::Error) -> ApiError {
    if error.is_timeout() {
        ApiError::UpstreamTimeout
    } else {
        ApiError::UpstreamFailure
    }
}

async fn forward(
    State(relay): State<MonitorRelay>,
    OriginalUri(uri): OriginalUri,
) -> ApiResult<Response> {
    let base = relay.base_url.as_ref().ok_or(ApiError::RelayUnavailable)?;
    let path = if uri.path() == "/api/v1/version" {
        "version"
    } else {
        uri.path().trim_start_matches('/')
    };
    let url = base.join(path).map_err(|_| ApiError::UpstreamFailure)?;
    let mut upstream = relay.client.get(url).send().await.map_err(upstream_error)?;
    let status = upstream.status();
    let mut headers = HeaderMap::new();
    if let Some(content_type) = upstream.headers().get(CONTENT_TYPE) {
        headers.insert(CONTENT_TYPE, content_type.clone());
    }
    let mut body = Vec::new();
    while let Some(chunk) = upstream.chunk().await.map_err(upstream_error)? {
        if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
            return Err(ApiError::UpstreamFailure);
        }
        body.extend_from_slice(&chunk);
    }
    Ok((status, headers, body).into_response())
}

#[cfg(test)]
#[path = "tests/relay.rs"]
mod tests;
