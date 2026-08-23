use axum::{
    Extension, Json,
    extract::{Path, Query},
    http::StatusCode,
};

use super::types::{EnergyQueryResult, VersionResponse};
use crate::{
    database::DataBaseClient,
    http::types::{EnergyPeriodQuery, EnergyResponse},
    metadata,
    models::Device,
};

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

pub async fn energy_for_period(
    Path(device_id): Path<i64>,
    Query(period): Query<EnergyPeriodQuery>,
    Extension(pool): Extension<DataBaseClient>,
) -> Result<Json<EnergyResponse>, (StatusCode, String)> {
    period.validate()?;

    let max_gap_seconds = period.max_gap_seconds.as_secs_f64();

    let result = sqlx::query_file_as!(
        EnergyQueryResult,
        "./src/queries/get_energy_by_time_frame.sql",
        device_id,
        period.start_time,
        period.end_time,
        max_gap_seconds,
    )
    .fetch_one(&pool)
    .await
    .map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Database query failed: {error}"),
        )
    })?;

    result.validate(&period)?;

    Ok(Json(EnergyResponse {
        energy_wh: result.energy_wh,
    }))
}
