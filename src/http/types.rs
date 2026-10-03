use std::{num::NonZeroU32, time::Duration};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, serde_as};

use super::error::ApiError;

#[derive(serde::Deserialize)]
pub struct HttpConfig {
    #[serde(rename = "http_bind_address")]
    pub bind_address: std::net::IpAddr,
    #[serde(rename = "http_port")]
    pub port: u16,
    #[serde(rename = "http_max_series_buckets")]
    pub max_series_buckets: NonZeroU32,
    /// Base URL of the live Home Power Monitor service.
    #[serde(default, rename = "monitor_base_url")]
    pub monitor_base_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VersionResponse {
    pub schema_version: u8,
    pub compile_time: &'static str,
    pub commit_hash: &'static str,
    pub is_dirty_build: bool,
    pub tag_description: &'static str,
    pub last_author: &'static str,
}

#[serde_as]
#[derive(Debug, Deserialize)]
pub struct EnergyPeriodQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    #[serde_as(as = "DurationSeconds<String>")]
    pub max_gap_seconds: Duration,
}

impl EnergyPeriodQuery {
    pub(super) fn validate(&self) -> Result<(), ApiError> {
        if self.start_time >= self.end_time {
            return Err(ApiError::InvalidRequest(
                "start_time must be before end_time".to_string(),
            ));
        }

        if self.max_gap_seconds.is_zero() {
            return Err(ApiError::InvalidRequest(
                "max_gap_seconds must be greater than zero".to_string(),
            ));
        }

        Ok(())
    }
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct EnergyQueryResult {
    pub(super) device_exists: bool,
    pub(super) energy_wh: f32,
    pub(super) sample_count: i64,
    pub(super) coverage_start: Option<DateTime<Utc>>,
    pub(super) coverage_end: Option<DateTime<Utc>>,
    pub(super) largest_gap_seconds: f64,
    pub(super) has_excessive_gap: bool,
}

impl EnergyQueryResult {
    pub(super) fn validate(
        &self,
        device_id: i64,
        period: &EnergyPeriodQuery,
    ) -> Result<(), ApiError> {
        if !self.device_exists {
            return Err(ApiError::DeviceNotFound(device_id));
        }

        if self.sample_count == 0 {
            return Err(ApiError::IncompleteData {
                message: "No energy data is available for the requested timeframe".to_string(),
                largest_gap_seconds: None,
                maximum_gap_seconds: period.max_gap_seconds.as_secs_f64(),
            });
        }

        let incomplete_coverage = self
            .coverage_start
            .is_none_or(|start| start > period.start_time)
            || self.coverage_end.is_none_or(|end| end < period.end_time);

        if incomplete_coverage || self.has_excessive_gap {
            return Err(ApiError::IncompleteData {
                message: "Energy data is missing for part of the requested timeframe".to_string(),
                largest_gap_seconds: Some(self.largest_gap_seconds),
                maximum_gap_seconds: period.max_gap_seconds.as_secs_f64(),
            });
        }

        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EnergyResponse {
    pub energy_wh: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub message: String,
    pub database_connected: bool,
    pub devices_available: bool,
}

/// The extent of stored raw readings; timestamps are null for an empty device.
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct CoverageResponse {
    pub earliest_reading: Option<DateTime<Utc>>,
    pub latest_reading: Option<DateTime<Utc>>,
    pub reading_count: i64,
}

#[derive(Debug, Deserialize)]
pub struct GapsQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub minimum_gap_seconds: f64,
}

impl GapsQuery {
    pub(super) fn validate(&self) -> Result<(), ApiError> {
        if self.start_time >= self.end_time {
            return Err(ApiError::InvalidRequest(
                "start_time must be before end_time".to_string(),
            ));
        }
        if !self.minimum_gap_seconds.is_finite() || self.minimum_gap_seconds <= 0.0 {
            return Err(ApiError::InvalidRequest(
                "minimum_gap_seconds must be finite and greater than zero".to_string(),
            ));
        }
        Ok(())
    }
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

#[derive(Debug, Deserialize)]
pub struct ReadingsQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    #[serde(default = "default_readings_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_readings_limit() -> i64 {
    1000
}

impl ReadingsQuery {
    pub(super) fn validate(&self) -> Result<(), ApiError> {
        validate_period(self.start_time, self.end_time)?;
        if !(1..=10_000).contains(&self.limit) || self.offset < 0 {
            return Err(ApiError::InvalidRequest(
                "limit must be between 1 and 10000 and offset must be nonnegative".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct PowerQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

impl PowerQuery {
    pub(super) fn validate(&self) -> Result<(), ApiError> {
        validate_period(self.start_time, self.end_time)
    }
}

fn validate_period(start: DateTime<Utc>, end: DateTime<Utc>) -> Result<(), ApiError> {
    if start >= end {
        return Err(ApiError::InvalidRequest(
            "start_time must be before end_time".to_string(),
        ));
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct PowerSeriesQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub bucket_seconds: i64,
}

impl PowerSeriesQuery {
    pub(super) fn validate(&self, max_buckets: NonZeroU32) -> Result<(), ApiError> {
        validate_period(self.start_time, self.end_time)?;
        let seconds = (self.end_time - self.start_time)
            .to_std()
            .map_err(|_| ApiError::InvalidRequest("period is out of range".to_string()))?
            .as_secs_f64();
        if self.bucket_seconds <= 0
            || (seconds / self.bucket_seconds as f64).ceil() > f64::from(max_buckets.get())
        {
            return Err(ApiError::InvalidRequest(format!(
                "bucket_seconds must be positive and the period must contain at most {} buckets",
                max_buckets.get()
            )));
        }
        Ok(())
    }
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

pub use super::cost::CostResponse;
pub use super::energy::{EnergyAnalyticsResponse, EnergyCompareResponse};

#[cfg(test)]
#[path = "tests/types.rs"]
mod gaps_tests;
