use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
pub struct VersionResponse {
    pub schema_version: u8,
    pub compile_time: &'static str,
    pub commit_hash: &'static str,
    pub is_dirty_build: bool,
    pub tag_description: &'static str,
    pub last_author: &'static str,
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

#[derive(Debug, Serialize, Deserialize)]
pub struct CostResponse {
    pub currency: String,
    pub tariff_gbp_per_kwh: Decimal,
    pub standing_charge_gbp_per_day: Decimal,
    pub chargeable_days: i64,
    pub consumption_charge_gbp: Option<String>,
    pub standing_charge_gbp: String,
    pub total_cost_gbp: Option<String>,
    pub energy: EnergyAnalyticsResponse,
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

#[derive(Debug, Serialize)]
pub(in crate::http) struct ErrorResponse {
    pub(in crate::http) error: ErrorBody,
}

#[derive(Debug, Serialize)]
pub(in crate::http) struct ErrorBody {
    pub(in crate::http) code: &'static str,
    pub(in crate::http) message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::http) details: Option<Value>,
}
