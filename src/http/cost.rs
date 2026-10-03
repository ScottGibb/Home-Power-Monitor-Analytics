use axum::{
    Extension, Json,
    extract::{
        Path, Query,
        rejection::{PathRejection, QueryRejection},
    },
};
use chrono::{DateTime, TimeDelta, Utc};
use rust_decimal::{Decimal, RoundingStrategy, prelude::FromPrimitive};
use serde::{Deserialize, Serialize};

use super::{
    energy,
    error::{ApiError, ApiResult},
    get,
    types::EnergyAnalyticsResponse,
};
use crate::database::DataBaseClient;

fn default_max_gap() -> u64 {
    60
}

#[derive(Debug, Deserialize)]
pub struct CostQuery {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub tariff_gbp_per_kwh: Decimal,
    pub standing_charge_gbp_per_day: Decimal,
    #[serde(default = "default_max_gap")]
    pub max_gap_seconds: u64,
}

impl CostQuery {
    fn validate(&self) -> ApiResult<()> {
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

    fn chargeable_days(&self) -> ApiResult<i64> {
        self.validate()?;
        let last_included = self
            .end_time
            .checked_sub_signed(TimeDelta::nanoseconds(1))
            .ok_or_else(|| ApiError::InvalidRequest("period is out of range".into()))?;
        Ok((last_included.date_naive() - self.start_time.date_naive()).num_days() + 1)
    }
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

fn overflow() -> ApiError {
    ApiError::InvalidRequest("cost calculation exceeds the supported numeric range".into())
}

fn rounded(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

fn calculate(query: &CostQuery, energy: EnergyAnalyticsResponse) -> ApiResult<CostResponse> {
    let chargeable_days = query.chargeable_days()?;
    let standing = rounded(
        query
            .standing_charge_gbp_per_day
            .checked_mul(Decimal::from(chargeable_days))
            .ok_or_else(overflow)?,
    );
    let consumption = energy
        .energy_wh
        .map(|wh| {
            Decimal::from_f64(wh)
                .ok_or_else(overflow)?
                .checked_div(Decimal::from(1000))
                .ok_or_else(overflow)?
                .checked_mul(query.tariff_gbp_per_kwh)
                .map(rounded)
                .ok_or_else(overflow)
        })
        .transpose()?;
    let total = consumption
        .map(|consumption| consumption.checked_add(standing).ok_or_else(overflow))
        .transpose()?;
    Ok(CostResponse {
        currency: "GBP".into(),
        tariff_gbp_per_kwh: query.tariff_gbp_per_kwh,
        standing_charge_gbp_per_day: query.standing_charge_gbp_per_day,
        chargeable_days,
        consumption_charge_gbp: consumption.map(|value| format!("{value:.2}")),
        standing_charge_gbp: format!("{standing:.2}"),
        total_cost_gbp: total.map(|value| format!("{value:.2}")),
        energy,
    })
}

pub(super) async fn for_period(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<CostQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<CostResponse>> {
    let Path(id) = path?;
    let Query(query) = query?;
    query.validate()?;
    let _ = get::device(Ok(Path(id)), Extension(pool.clone())).await?;
    let energy = energy::summary(
        &pool,
        id,
        query.start_time,
        query.end_time,
        query.max_gap_seconds,
    )
    .await?;
    Ok(Json(calculate(&query, energy)?))
}

#[cfg(test)]
#[path = "tests/cost.rs"]
mod tests;
