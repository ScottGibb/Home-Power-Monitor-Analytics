use axum::{
    Extension, Json,
    extract::{
        Path, Query,
        rejection::{PathRejection, QueryRejection},
    },
};

use super::{
    error::{ApiError, ApiResult},
    types::{EnergyQueryResult, VersionResponse},
};
use crate::{
    database::DataBaseClient,
    http::types::{EnergyPeriodQuery, EnergyResponse, HealthResponse},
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
) -> ApiResult<Json<Vec<Device>>> {
    let devices = sqlx::query_file_as!(Device, "./src/queries/get_devices.sql")
        .fetch_all(&pool)
        .await?;

    Ok(Json(devices))
}

pub async fn device(
    path: Result<Path<i64>, PathRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<Device>> {
    let Path(id) = path?;

    let device = sqlx::query_file_as!(Device, "./src/queries/get_device_by_id.sql", id)
        .fetch_optional(&pool)
        .await?
        .ok_or(ApiError::DeviceNotFound(id))?;

    Ok(Json(device))
}

pub async fn energy_for_period(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<EnergyPeriodQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<EnergyResponse>> {
    let Path(device_id) = path?;
    let Query(period) = query?;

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
    .await?;

    result.validate(device_id, &period)?;

    Ok(Json(EnergyResponse {
        energy_wh: result.energy_wh,
    }))
}

pub async fn ready(Extension(pool): Extension<DataBaseClient>) -> ApiResult<Json<bool>> {
    let _ = sqlx::query("SELECT 1").fetch_one(&pool).await?;
    Ok(Json(true))
}

pub async fn health(Extension(pool): Extension<DataBaseClient>) -> ApiResult<Json<HealthResponse>> {
    let _ = sqlx::query("SELECT 1").execute(&pool).await?;
    let devices = sqlx::query_file_as!(Device, "./src/queries/get_devices.sql")
        .fetch_all(&pool)
        .await?;
    Ok(Json(HealthResponse {
        message: "API is healthy!".to_string(),
        database_connected: true,
        devices_available: !devices.is_empty(),
    }))
}

pub async fn coverage(
    path: Result<Path<i64>, PathRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<super::types::CoverageResponse>> {
    let Path(id) = path?;
    let _ = device(Ok(Path(id)), Extension(pool.clone())).await?;
    let result = sqlx::query_as::<_, super::types::CoverageResponse>(include_str!(
        "../queries/get_coverage.sql"
    ))
    .bind(id)
    .fetch_one(&pool)
    .await?;
    Ok(Json(result))
}

pub async fn gaps(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<super::types::GapsQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<Vec<super::types::GapResponse>>> {
    let Path(id) = path?;
    let Query(period) = query?;
    period.validate()?;
    let _ = device(Ok(Path(id)), Extension(pool.clone())).await?;
    let result =
        sqlx::query_as::<_, super::types::GapResponse>(include_str!("../queries/get_gaps.sql"))
            .bind(id)
            .bind(period.start_time)
            .bind(period.end_time)
            .bind(period.minimum_gap_seconds)
            .fetch_all(&pool)
            .await?;
    Ok(Json(result))
}

pub async fn latest_reading(
    path: Result<Path<i64>, PathRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<Option<super::types::ReadingResponse>>> {
    let Path(id) = path?;
    let _ = device(Ok(Path(id)), Extension(pool.clone())).await?;
    let result = sqlx::query_as::<_, super::types::ReadingResponse>(include_str!(
        "../queries/get_latest_reading.sql"
    ))
    .bind(id)
    .fetch_optional(&pool)
    .await?;
    Ok(Json(result))
}

pub async fn readings(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<super::types::ReadingsQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<Vec<super::types::ReadingResponse>>> {
    let Path(id) = path?;
    let Query(period) = query?;
    period.validate()?;
    let _ = device(Ok(Path(id)), Extension(pool.clone())).await?;
    let result = sqlx::query_as::<_, super::types::ReadingResponse>(include_str!(
        "../queries/get_readings.sql"
    ))
    .bind(id)
    .bind(period.start_time)
    .bind(period.end_time)
    .bind(period.limit)
    .bind(period.offset)
    .fetch_all(&pool)
    .await?;
    Ok(Json(result))
}

pub async fn power_summary(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<super::types::PowerQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<super::types::PowerSummaryResponse>> {
    let Path(id) = path?;
    let Query(period) = query?;
    period.validate()?;
    let _ = device(Ok(Path(id)), Extension(pool.clone())).await?;
    let result = sqlx::query_as::<_, super::types::PowerSummaryResponse>(include_str!(
        "../queries/get_power_summary.sql"
    ))
    .bind(id)
    .bind(period.start_time)
    .bind(period.end_time)
    .fetch_one(&pool)
    .await?;
    Ok(Json(result))
}

pub async fn power_series(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<super::types::PowerSeriesQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
    Extension(max_buckets): Extension<std::num::NonZeroU32>,
) -> ApiResult<Json<Vec<super::types::PowerBucketResponse>>> {
    let Path(id) = path?;
    let Query(period) = query?;
    period.validate(max_buckets)?;
    let _ = device(Ok(Path(id)), Extension(pool.clone())).await?;
    let result = sqlx::query_as::<_, super::types::PowerBucketResponse>(include_str!(
        "../queries/get_power_series.sql"
    ))
    .bind(id)
    .bind(period.start_time)
    .bind(period.end_time)
    .bind(period.bucket_seconds as f64)
    .fetch_all(&pool)
    .await?;
    Ok(Json(result))
}

#[cfg(test)]
#[path = "tests/get.rs"]
mod data_quality_tests;
