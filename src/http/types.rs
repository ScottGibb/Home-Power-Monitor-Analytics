use std::time::Duration;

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

#[cfg(test)]
#[path = "tests/types.rs"]
mod gaps_tests;
