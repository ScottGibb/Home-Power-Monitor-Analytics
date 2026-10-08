//! Parameters accepted by the REST API and exposed through MCP schemas.
use super::super::error::{ApiError, ApiResult};
use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, PickFirst, serde_as};
use std::{num::NonZeroU32, time::Duration};

#[serde_as]
#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct EnergyPeriodQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    #[serde_as(
        serialize_as = "DurationSeconds<String>",
        deserialize_as = "PickFirst<(DurationSeconds<String>, DurationSeconds<u64>)>"
    )]
    #[schemars(with = "u64")]
    pub max_gap_seconds: Duration,
}

impl EnergyPeriodQuery {
    pub(in crate::http) fn validate(&self) -> Result<(), ApiError> {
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

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct GapsQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub minimum_gap_seconds: f64,
}

impl GapsQuery {
    pub(in crate::http) fn validate(&self) -> Result<(), ApiError> {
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

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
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
    pub(in crate::http) fn validate(&self) -> Result<(), ApiError> {
        validate_period(self.start_time, self.end_time)?;
        if !(1..=10_000).contains(&self.limit) || self.offset < 0 {
            return Err(ApiError::InvalidRequest(
                "limit must be between 1 and 10000 and offset must be nonnegative".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct PowerQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

impl PowerQuery {
    pub(in crate::http) fn validate(&self) -> Result<(), ApiError> {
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

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct PowerSeriesQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub bucket_seconds: i64,
}

impl PowerSeriesQuery {
    pub(in crate::http) fn validate(&self, max_buckets: NonZeroU32) -> Result<(), ApiError> {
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

fn default_max_gap() -> u64 {
    60
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct EnergySeriesQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub bucket_seconds: u32,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct DailyEnergyQuery {
    pub date: NaiveDate,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct MonthlyEnergyQuery {
    pub year: i32,
    pub month: u32,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct YearlyEnergyQuery {
    pub year: i32,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct LifetimeEnergyQuery {
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EnergyComparison {
    PreviousPeriod,
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct CompareEnergyQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub comparison: EnergyComparison,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema)]
pub struct CostQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    #[schemars(with = "String")]
    pub tariff_gbp_per_kwh: Decimal,
    #[schemars(with = "String")]
    pub standing_charge_gbp_per_day: Decimal,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

impl CostQuery {
    pub(in crate::http) fn validate(&self) -> ApiResult<()> {
        if self.start_time >= self.end_time || self.max_gap_seconds == 0 {
            return Err(ApiError::InvalidRequest(
                "start_time must be before end_time and max_gap_seconds must be positive".into(),
            ));
        }
        if self.tariff_gbp_per_kwh < Decimal::ZERO
            || self.standing_charge_gbp_per_day < Decimal::ZERO
        {
            return Err(ApiError::InvalidRequest(
                "tariff_gbp_per_kwh and standing_charge_gbp_per_day must be nonnegative".into(),
            ));
        }
        Ok(())
    }

    pub(in crate::http) fn chargeable_days(&self) -> ApiResult<i64> {
        self.validate()?;
        let last_included = self
            .end_time
            .checked_sub_signed(TimeDelta::nanoseconds(1))
            .ok_or_else(|| ApiError::InvalidRequest("period is out of range".into()))?;
        Ok((last_included.date_naive() - self.start_time.date_naive()).num_days() + 1)
    }
}

#[cfg(test)]
#[path = "../tests/requests.rs"]
mod tests;
