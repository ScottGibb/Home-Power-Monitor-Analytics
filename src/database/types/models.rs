use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Device {
    pub id: i64,
    pub name: String,
    pub location: Option<String>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub created_at: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
pub(crate) struct EnergyQueryResult {
    pub(crate) device_exists: bool,
    pub(crate) energy_wh: f32,
    pub(crate) sample_count: i64,
    pub(crate) coverage_start: Option<DateTime<Utc>>,
    pub(crate) coverage_end: Option<DateTime<Utc>>,
    pub(crate) largest_gap_seconds: f64,
    pub(crate) has_excessive_gap: bool,
}

/// The extent of stored raw readings; timestamps are null for an empty device.
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct CoverageResponse {
    pub earliest_reading: Option<DateTime<Utc>>,
    pub latest_reading: Option<DateTime<Utc>>,
    pub reading_count: i64,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct GapResponse {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub duration_seconds: f64,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ReadingResponse {
    pub id: i64,
    pub measured_at: DateTime<Utc>,
    pub voltage: f32,
    pub current: f32,
    pub power_factor: f32,
    pub active_power: f32,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct PowerSummaryResponse {
    pub sample_count: i64,
    pub minimum_power_w: Option<f32>,
    pub maximum_power_w: Option<f32>,
    pub average_power_w: Option<f64>,
    pub coverage_start: Option<DateTime<Utc>>,
    pub coverage_end: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct PowerBucketResponse {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub sample_count: i64,
    pub minimum_power_w: Option<f32>,
    pub maximum_power_w: Option<f32>,
    pub average_power_w: Option<f64>,
}

#[derive(Debug, sqlx::FromRow)]
pub(crate) struct EnergyRow {
    pub(crate) start_time: DateTime<Utc>,
    pub(crate) end_time: DateTime<Utc>,
    pub(crate) energy_wh: Option<f64>,
    pub(crate) sample_count: i64,
    pub(crate) coverage_start: Option<DateTime<Utc>>,
    pub(crate) coverage_end: Option<DateTime<Utc>>,
    pub(crate) covered_seconds: f64,
    pub(crate) requested_seconds: f64,
    pub(crate) largest_sample_interval_seconds: Option<f64>,
    pub(crate) has_excessive_gap: bool,
    pub(crate) has_overlapping_samples: bool,
}
