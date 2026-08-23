use axum::{Extension, Json, extract::Path, http::StatusCode};

use super::types::VersionResponse;
use crate::{database::DataBaseClient, metadata, models::Device};

pub async fn version() -> Json<VersionResponse> {
    Json(VersionResponse {
        schema_version: metadata::schema(),
        compile_time: metadata::compile_time(),
        commit_hash: metadata::short_hash(),
        is_dirty_build: metadata::is_dirty(),
        tag_description: metadata::tag_describe(),
        last_author: metadata::last_author(),
    })
}

pub async fn all_devices(
    Extension(pool): Extension<DataBaseClient>,
) -> Result<Json<Vec<Device>>, (axum::http::StatusCode, String)> {
    let devices = sqlx::query_file_as!(Device, "./src/queries/get_devices.sql")
        .fetch_all(&pool)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database query failed: {}", e),
            )
        })?;

    Ok(Json(devices))
}

pub async fn device(
    Path(id): Path<i64>,
    Extension(pool): Extension<DataBaseClient>,
) -> Result<Json<Device>, (StatusCode, String)> {
    let device = sqlx::query_file_as!(Device, "./src/queries/get_device_by_id.sql", id)
        .fetch_optional(&pool)
        .await
        .map_err(|error| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database query failed: {error}"),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                format!("Device with ID {id} was not found"),
            )
        })?;

    Ok(Json(device))
}
