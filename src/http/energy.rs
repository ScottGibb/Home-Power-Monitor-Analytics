use axum::{
    Extension, Json,
    extract::{
        Path, Query,
        rejection::{PathRejection, QueryRejection},
    },
};
use chrono::{DateTime, Days, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use super::{
    error::{ApiError, ApiResult},
    get,
};
use crate::database::DataBaseClient;

fn default_max_gap() -> u64 {
    60
}

#[derive(Debug, Deserialize)]
pub struct EnergySeriesQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub bucket_seconds: u32,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize)]
pub struct DailyEnergyQuery {
    pub date: NaiveDate,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize)]
pub struct MonthlyEnergyQuery {
    pub year: i32,
    pub month: u32,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize)]
pub struct YearlyEnergyQuery {
    pub year: i32,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize)]
pub struct LifetimeEnergyQuery {
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnergyComparison {
    PreviousPeriod,
}

#[derive(Debug, Deserialize)]
pub struct CompareEnergyQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub comparison: EnergyComparison,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EnergyAnalyticsResponse {
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub energy_wh: Option<f64>,
    pub sample_count: i64,
    pub coverage_start: Option<DateTime<Utc>>,
    pub coverage_end: Option<DateTime<Utc>>,
    pub covered_seconds: f64,
    pub requested_seconds: f64,
    pub largest_sample_interval_seconds: Option<f64>,
    pub maximum_gap_seconds: u64,
    pub has_excessive_gap: bool,
    pub has_overlapping_samples: bool,
    pub complete: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EnergyCompareResponse {
    pub current: EnergyAnalyticsResponse,
    pub previous: EnergyAnalyticsResponse,
    pub difference_wh: Option<f64>,
    pub percentage_change: Option<f64>,
}

#[derive(Debug, sqlx::FromRow)]
struct EnergyRow {
    start_time: DateTime<Utc>,
    end_time: DateTime<Utc>,
    energy_wh: Option<f64>,
    sample_count: i64,
    coverage_start: Option<DateTime<Utc>>,
    coverage_end: Option<DateTime<Utc>>,
    covered_seconds: f64,
    requested_seconds: f64,
    largest_sample_interval_seconds: Option<f64>,
    has_excessive_gap: bool,
    has_overlapping_samples: bool,
}

impl EnergyRow {
    fn response(self, maximum_gap_seconds: u64) -> EnergyAnalyticsResponse {
        EnergyAnalyticsResponse {
            complete: self.sample_count > 0
                && self.covered_seconds >= self.requested_seconds
                && !self.has_excessive_gap
                && !self.has_overlapping_samples,
            start_time: Some(self.start_time),
            end_time: Some(self.end_time),
            energy_wh: self.energy_wh,
            sample_count: self.sample_count,
            coverage_start: self.coverage_start,
            coverage_end: self.coverage_end,
            covered_seconds: self.covered_seconds,
            requested_seconds: self.requested_seconds,
            largest_sample_interval_seconds: self.largest_sample_interval_seconds,
            maximum_gap_seconds,
            has_excessive_gap: self.has_excessive_gap,
            has_overlapping_samples: self.has_overlapping_samples,
        }
    }
}

fn validate(start: DateTime<Utc>, end: DateTime<Utc>, max_gap: u64) -> ApiResult<()> {
    if start >= end || max_gap == 0 {
        return Err(ApiError::InvalidRequest(
            "start_time must be before end_time and max_gap_seconds must be positive".into(),
        ));
    }
    Ok(())
}

fn midnight(date: NaiveDate) -> ApiResult<DateTime<Utc>> {
    date.and_hms_opt(0, 0, 0)
        .map(|time| time.and_utc())
        .ok_or_else(|| ApiError::InvalidRequest("date is out of range".into()))
}

fn month_period(year: i32, month: u32) -> ApiResult<(DateTime<Utc>, DateTime<Utc>)> {
    let start = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| ApiError::InvalidRequest("invalid year or month".into()))?;
    let end = start
        .checked_add_months(chrono::Months::new(1))
        .ok_or_else(|| ApiError::InvalidRequest("month is out of range".into()))?;
    Ok((midnight(start)?, midnight(end)?))
}

async fn calculate(
    pool: &DataBaseClient,
    id: i64,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    bucket: Option<f64>,
    max_gap: u64,
) -> ApiResult<Vec<EnergyAnalyticsResponse>> {
    validate(start, end, max_gap)?;
    let rows = sqlx::query_as::<_, EnergyRow>(include_str!("../queries/get_energy_analytics.sql"))
        .bind(id)
        .bind(start)
        .bind(end)
        .bind(bucket)
        .bind(max_gap as f64)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(|row| row.response(max_gap)).collect())
}

pub(super) async fn summary(
    pool: &DataBaseClient,
    id: i64,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    max_gap: u64,
) -> ApiResult<EnergyAnalyticsResponse> {
    calculate(pool, id, start, end, None, max_gap)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| ApiError::InvalidRequest("period is out of range".into()))
}

async fn ensure_device(pool: &DataBaseClient, id: i64) -> ApiResult<()> {
    let _ = get::device(Ok(Path(id)), Extension(pool.clone())).await?;
    Ok(())
}

pub(super) async fn series(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<EnergySeriesQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
    Extension(max_buckets): Extension<std::num::NonZeroU32>,
) -> ApiResult<Json<Vec<EnergyAnalyticsResponse>>> {
    let Path(id) = path?;
    let Query(period) = query?;
    validate(period.start_time, period.end_time, period.max_gap_seconds)?;
    let seconds = (period.end_time - period.start_time)
        .to_std()
        .map_err(|_| ApiError::InvalidRequest("period is out of range".into()))?
        .as_secs_f64();
    if period.bucket_seconds == 0
        || (seconds / f64::from(period.bucket_seconds)).ceil() > f64::from(max_buckets.get())
    {
        return Err(ApiError::InvalidRequest(format!(
            "bucket_seconds must be positive and the period must contain at most {} buckets",
            max_buckets.get()
        )));
    }
    ensure_device(&pool, id).await?;
    Ok(Json(
        calculate(
            &pool,
            id,
            period.start_time,
            period.end_time,
            Some(f64::from(period.bucket_seconds)),
            period.max_gap_seconds,
        )
        .await?,
    ))
}

pub(super) async fn daily(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<DailyEnergyQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<EnergyAnalyticsResponse>> {
    let Path(id) = path?;
    let Query(period) = query?;
    let end_date = period
        .date
        .checked_add_days(Days::new(1))
        .ok_or_else(|| ApiError::InvalidRequest("date is out of range".into()))?;
    let start = midnight(period.date)?;
    let end = midnight(end_date)?;
    validate(start, end, period.max_gap_seconds)?;
    ensure_device(&pool, id).await?;
    Ok(Json(
        summary(&pool, id, start, end, period.max_gap_seconds).await?,
    ))
}

pub(super) async fn monthly(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<MonthlyEnergyQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<EnergyAnalyticsResponse>> {
    let Path(id) = path?;
    let Query(period) = query?;
    let (start, end) = month_period(period.year, period.month)?;
    validate(start, end, period.max_gap_seconds)?;
    ensure_device(&pool, id).await?;
    Ok(Json(
        summary(&pool, id, start, end, period.max_gap_seconds).await?,
    ))
}

pub(super) async fn yearly(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<YearlyEnergyQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<EnergyAnalyticsResponse>> {
    let Path(id) = path?;
    let Query(period) = query?;
    let start = NaiveDate::from_ymd_opt(period.year, 1, 1)
        .ok_or_else(|| ApiError::InvalidRequest("invalid year".into()))?;
    let end = start
        .checked_add_months(chrono::Months::new(12))
        .ok_or_else(|| ApiError::InvalidRequest("year is out of range".into()))?;
    let (start, end) = (midnight(start)?, midnight(end)?);
    validate(start, end, period.max_gap_seconds)?;
    ensure_device(&pool, id).await?;
    Ok(Json(
        summary(&pool, id, start, end, period.max_gap_seconds).await?,
    ))
}

pub(super) async fn lifetime(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<LifetimeEnergyQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<EnergyAnalyticsResponse>> {
    let Path(id) = path?;
    let Query(period) = query?;
    if period.max_gap_seconds == 0 {
        return Err(ApiError::InvalidRequest(
            "max_gap_seconds must be positive".into(),
        ));
    }
    ensure_device(&pool, id).await?;
    let (start, end): (Option<DateTime<Utc>>, Option<DateTime<Utc>>) = sqlx::query_as("SELECT MIN(s.measured_at), MAX(e.measured_at) FROM energy_samples es JOIN raw_readings s ON s.id = es.start_raw_reading_id JOIN raw_readings e ON e.id = es.end_raw_reading_id WHERE es.device_id = $1 AND e.measured_at > s.measured_at AND es.duration_seconds > 0")
        .bind(id).fetch_one(&pool).await?;
    if let (Some(start), Some(end)) = (start, end) {
        return Ok(Json(
            summary(&pool, id, start, end, period.max_gap_seconds).await?,
        ));
    }
    Ok(Json(EnergyAnalyticsResponse {
        start_time: None,
        end_time: None,
        energy_wh: None,
        sample_count: 0,
        coverage_start: None,
        coverage_end: None,
        covered_seconds: 0.0,
        requested_seconds: 0.0,
        largest_sample_interval_seconds: None,
        maximum_gap_seconds: period.max_gap_seconds,
        has_excessive_gap: false,
        has_overlapping_samples: false,
        complete: false,
    }))
}

pub(super) async fn compare(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<CompareEnergyQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<EnergyCompareResponse>> {
    let Path(id) = path?;
    let Query(period) = query?;
    validate(period.start_time, period.end_time, period.max_gap_seconds)?;
    let EnergyComparison::PreviousPeriod = period.comparison;
    let previous_start = period
        .start_time
        .checked_sub_signed(period.end_time - period.start_time)
        .ok_or_else(|| ApiError::InvalidRequest("comparison period is out of range".into()))?;
    ensure_device(&pool, id).await?;
    let current = summary(
        &pool,
        id,
        period.start_time,
        period.end_time,
        period.max_gap_seconds,
    )
    .await?;
    let previous = summary(
        &pool,
        id,
        previous_start,
        period.start_time,
        period.max_gap_seconds,
    )
    .await?;
    let difference_wh = current
        .energy_wh
        .zip(previous.energy_wh)
        .map(|(current, previous)| current - previous);
    let percentage_change =
        difference_wh
            .zip(previous.energy_wh)
            .and_then(|(difference, previous)| {
                if previous == 0.0 {
                    None
                } else {
                    Some(difference / previous * 100.0)
                }
            });
    Ok(Json(EnergyCompareResponse {
        current,
        previous,
        difference_wh,
        percentage_change,
    }))
}

#[cfg(test)]
#[path = "tests/energy.rs"]
mod tests;
