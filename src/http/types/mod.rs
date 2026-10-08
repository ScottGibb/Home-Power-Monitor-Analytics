//! HTTP configuration, request parameters, and response payloads.
mod config;
pub mod requests;
mod responses;

pub use config::HttpConfig;
pub use requests::{
    CompareEnergyQuery, CostQuery, DailyEnergyQuery, EnergyComparison, EnergyPeriodQuery,
    EnergySeriesQuery, GapsQuery, LifetimeEnergyQuery, MonthlyEnergyQuery, PowerQuery,
    PowerSeriesQuery, ReadingsQuery, YearlyEnergyQuery,
};
pub use responses::{
    CostResponse, EnergyAnalyticsResponse, EnergyCompareResponse, EnergyResponse, HealthResponse,
    VersionResponse,
};
pub(super) use responses::{ErrorBody, ErrorResponse};

// These rows are returned directly as JSON; keep one shared definition.
pub use crate::database::types::{
    CoverageResponse, Device, GapResponse, PowerBucketResponse, PowerSummaryResponse,
    ReadingResponse,
};

#[cfg(test)]
use chrono::DateTime;

#[cfg(test)]
#[path = "../tests/types.rs"]
mod gaps_tests;
