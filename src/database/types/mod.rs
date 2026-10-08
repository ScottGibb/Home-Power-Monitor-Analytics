//! Database configuration, connection aliases, and SQL query row models.
mod config;
mod models;

pub use config::Config;
pub use models::{
    CoverageResponse, Device, GapResponse, PowerBucketResponse, PowerSummaryResponse,
    ReadingResponse,
};
pub(crate) use models::{EnergyQueryResult, EnergyRow};

pub type DataBaseClient = sqlx::PgPool;
